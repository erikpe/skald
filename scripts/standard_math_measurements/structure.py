"""Inspect emitted source bodies and add a benchmark-only scalar C bridge."""
import re
from collections import Counter

KERNELS = ('baseline', 'cheap', 'sin_direct', 'sin_indirect', 'sin_chain', 'pair', 'mixed', 'powi')
CHEAP = ('abs', 'copysign', 'signum', 'sqrt')
CLASSIFICATION = ('is_nan', 'is_infinite', 'is_finite', 'is_normal', 'is_subnormal',
                  'is_zero', 'is_sign_negative', 'is_sign_positive')


def functions(assembly):
    """Use source annotations and .type/.size, not private symbol spelling."""
    annotations = {m.group(2): m.group(1) for m in re.finditer(
        r'^# source [^\n]+?: ([^\n]+)\n\.type (\S+),\s*@function', assembly, re.M)}
    result = {}
    pattern = r'^\.type ([^,\s]+),\s*@function\n(.*?)^\.size \1,'
    for match in re.finditer(pattern, assembly, re.M | re.S):
        symbol, body = match.groups()
        name = annotations.get(symbol, 'helper::' + symbol)
        lines = [line.strip() for line in body.splitlines()]
        instructions = [line for line in lines if line and not line.startswith(('.', '#')) and not line.endswith(':')]
        calls = [line.split(None, 1)[1] for line in instructions if line.startswith('call ')]
        result[name] = dict(symbol=symbol, instructions=len(instructions), calls=calls,
                            stack_references=sum('[rbp' in line or '[rsp' in line for line in instructions),
                            mnemonics=dict(Counter(line.split()[0] for line in instructions)))
    if not result:
        raise ValueError('no annotated Skald source bodies found')
    return result


def closure(bodies, name):
    by_symbol = {v['symbol']: k for k, v in bodies.items()}
    visited, pending = set(), [name]
    while pending:
        name = pending.pop()
        if name in visited:
            continue
        visited.add(name)
        for target in bodies[name]['calls']:
            if target in by_symbol:
                pending.append(by_symbol[target])
            elif target.startswith('.Lska'):
                raise ValueError(f'unattributed source callee: {target}')
    return sorted(visited)


def check_probes(assembly, native_names):
    bodies = functions(assembly)
    for name in CHEAP + CLASSIFICATION:
        row = bodies['probes::probe_' + name]
        if row['calls']:
            raise ValueError(f'direct {name} has a call: {row["calls"]}')
    for name in native_names:
        row = bodies['probes::probe_' + name]
        if row['calls'] != ['ska_rt_math_' + name]:
            raise ValueError(f'direct {name} is not one checked runtime path')
    paired = closure(bodies, 'probes::probe_pair')
    parts = closure(bodies, 'probes::probe_parts')
    if any('ska_rt_alloc' in bodies[name]['calls'] or 'ska_rt_free' in bodies[name]['calls'] for name in paired + parts):
        raise ValueError('paired math result uses Skald heap allocation')
    native = [c for name in paired for c in bodies[name]['calls'] if c.startswith('ska_rt_math_')]
    if sorted(native) != ['ska_rt_math_cos', 'ska_rt_math_sin']:
        raise ValueError('paired body does not use two scalar native paths')
    return dict(bodies=bodies, pair_closure=paired, parts_closure=parts, native_scalar_paths=len(native_names),
                call_free_primitives=len(CHEAP + CLASSIFICATION), paired_skald_allocation_sites=0)


def bridge(assembly):
    bodies = functions(assembly)
    lines = []
    for line in assembly.splitlines():
        if re.match(r'^\.(globl|type|size)\s+main\b', line) or line == 'main:':
            line = re.sub(r'\bmain\b', 'bench_unused_skald_entry', line)
        lines.append(line)
    for name in KERNELS:
        symbol = bodies['kernels::' + name]['symbol']
        lines += [f'.globl bench_{name}', f'.type bench_{name}, @function', f'.set bench_{name}, {symbol}']
    return '\n'.join(lines) + '\n'


def probe_source(manifest):
    entries = [e for e in manifest['entries'] if e['category'] not in ('constant', 'layout')]
    native = [e for e in entries if e['category'] == 'qualified' and e['identity'] != 'std::math::sin_cos'
              or e['identity'].split('::')[-1] in ('fma', 'rem_trunc', 'remainder_nearest', 'scale_pow2')]
    selected = [e for e in entries if e['identity'].split('::')[-1] in CHEAP + CLASSIFICATION] + native
    lines = ['import std::math as m;', 'import std::f64 as f;']
    calls = []
    for entry in selected:
        name = entry['identity'].split('::')[-1]
        params = re.findall(r'(\w+): (f64|i64)', entry['signature'])
        result = entry['signature'].split(' -> ')[1]
        arguments = ', '.join(n for n, _ in params)
        target = entry['identity'].replace('std::math::', 'm::').replace('std::f64::', 'f::')
        lines.append(f'fn probe_{name}({", ".join(n+": "+t for n,t in params)}) -> {result} {{ return {target}({arguments}); }}')
        invocation = f'probe_{name}({", ".join("1.0" if t=="f64" else "1" for _,t in params)})'
        if result == 'bool':
            calls.append(f'    if ({invocation}) {{ checksum = checksum + 1u; }}')
        else:
            calls.append(f'    checksum = checksum ^ f::to_bits({invocation});')
    lines += ['fn probe_pair(x: f64) -> m::SinCos { return m::sin_cos(x); }',
              'fn probe_parts(x: f64) -> m::ExponentParts { return m::split_exponent(x); }',
              'fn main() -> i64 {', '    var checksum: u64 = 0u;', *calls,
              '    var pair: m::SinCos = probe_pair(1.0);',
              '    var parts: m::ExponentParts = probe_parts(1.0);',
              '    checksum = checksum ^ f::to_bits(parts.significand) ^ (u64)parts.exponent;',
              '    return (i64)(checksum ^ f::to_bits(pair.sine) ^ f::to_bits(pair.cosine));', '}']
    return '\n'.join(lines) + '\n', [e['identity'].split('::')[-1] for e in native]


def c_functions(assembly):
    """The C reference uses ordinary GNU .type/.size annotations, no Skald IDs."""
    result = {}
    pattern = r'^\s*\.type\s+([^,\s]+),\s*@function\n(.*?)^\s*\.size\s+\1,'
    for match in re.finditer(pattern, assembly, re.M | re.S):
        name, body = match.groups()
        lines = [line.strip() for line in body.splitlines()]
        instructions = [line for line in lines if line and not line.startswith(('.', '#')) and not line.endswith(':')]
        result[name] = dict(instructions=len(instructions),
                            calls=[line.split(None, 1)[1] for line in instructions if line.startswith('call')],
                            stack_references=sum(bool(re.search(r'\([^)]*%(?:rbp|rsp)', line)) for line in instructions),
                            mnemonics=dict(Counter(line.split()[0] for line in instructions)))
    if not result:
        raise ValueError('no C reference bodies found')
    return result

"""Frozen API reconciliation and a fully typed complete-corpus source consumer."""
import re
from collections import Counter
from reference import ROOT, load, value_type

REPO = ROOT.parents[3]
COMPOSITIONS = {'clamp', 'powi', 'sin_cos', 'to_radians', 'to_degrees', 'split_exponent'}
EXACT_RUNTIME = {'fma', 'rem_trunc', 'remainder_nearest', 'scale_pow2'}
PROFILES = {'default': [], 'optimization-none': ['--mir-optimization', 'none'],
            'reachability-disabled': ['--disable-mir-pass', 'whole-world-reachability']}


def parameters(signature):
    return re.findall(r'(\w+): (f64|i64|u64|bool)', signature)


def normalized(signature):
    return re.sub(r'\s+', '', signature)


def reconcile(manifest, corpus, repo=REPO):
    entries = manifest['entries']
    expected = {e['identity']: e for e in entries}
    found = {}
    leaves = {}
    for module in ('math', 'f64'):
        source = (repo / f'std/std/{module}.ska').read_text()
        for name, args, result in re.findall(r'^public fn (\w+)\(([^)]*)\) -> (\w+)', source, re.M):
            if module == 'f64' and name in ('to_bits', 'from_bits'):
                continue  # Existing APIs outside the frozen additions.
            found[f'std::{module}::{name}'] = f'({args}) -> {result}'
        leaves[module] = {n: (a, t) for n, a, t in re.findall(r'^intrinsic fn _(\w+)\(([^)]*)\) -> (\w+);', source, re.M)}
        for name, body in re.findall(r'^public class (\w+) \{(.*?)^\}', source, re.M | re.S):
            prefix = f'std::{module}::{name}'
            if name in ('Constants', 'Limits'):
                if 'private init()' not in body:
                    raise ValueError('math constant namespace must keep private construction')
                for field, typ in re.findall(r'final static (\w+): (\w+)', body):
                    found[prefix + '.' + field] = typ
            elif name in ('SinCos', 'ExponentParts'):
                args = re.search(r'init\(([^)]*)\)', body).group(1)
                found[prefix] = f'init({args})'
                for field, typ in re.findall(r'final (\w+): (\w+);', body):
                    found[prefix + '.' + field] = typ
    if set(found) != set(expected):
        raise ValueError(f'math API inventory mismatch: {set(found) ^ set(expected)}')
    for identity, signature in found.items():
        if normalized(signature) != normalized(expected[identity]['signature']):
            raise ValueError(f'math signature mismatch: {identity}')
    for module in leaves:
        names = {e['identity'].split('::')[-1] for e in entries
                 if e['category'] not in ('constant', 'layout') and e['identity'].startswith(f'std::{module}::')}
        required = names - COMPOSITIONS if module == 'math' else names | {'to_bits', 'from_bits'}
        if set(leaves[module]) != required:
            raise ValueError('math intrinsic leaf inventory mismatch')
        for name in names & required:
            args, result = leaves[module][name]
            entry = expected[f'std::{module}::{name}']
            if (normalized(args) != ','.join(f'{n}:{t}' for n, t in parameters(f'({args})'))
                    or [t for _, t in parameters(f'({args})')] != [t for _, t in parameters(entry['signature'])]
                    or result != value_type(entry['signature'])):
                raise ValueError('math intrinsic signature mismatch')
    required_runtime = {e['identity'].split('::')[-1] for e in entries
                        if e['category'] == 'qualified' and value_type(e['signature']) == 'f64'} | EXACT_RUNTIME
    header = (repo / 'runtime/include/skald_math.h').read_text()
    runtime = dict(re.findall(r'double ska_rt_math_(\w+)\(([^)]*)\);', header))
    definitions = dict(re.findall(r'^double ska_rt_math_(\w+)\(([^)]*)\)', (repo / 'runtime/src/math.c').read_text(), re.M))
    symbols = set(re.findall(r'^ska_rt_math_(\w+)$', (repo / 'tests/runtime/check_runtime_symbols.sh').read_text(), re.M))
    if set(runtime) != required_runtime or set(definitions) != required_runtime or symbols != required_runtime:
        raise ValueError('math runtime export inventory mismatch')
    for name, args in runtime.items():
        actual = re.findall(r'(double|int64_t) \w+', args)
        wanted = ['double' if t == 'f64' else 'int64_t' for _, t in parameters(expected[f'std::math::{name}']['signature'])]
        defined = re.findall(r'(double|int64_t) \w+', definitions[name])
        if actual != wanted or defined != wanted:
            raise ValueError('math runtime signature mismatch')
    counts = Counter(r['identity'] for r in corpus['records'])
    missing = {e['identity'] for e in entries if e['category'] != 'layout' and not counts[e['identity']]}
    if missing:
        raise ValueError(f'missing numerical evidence: {missing}')
    return dict(entries=len(entries), functions=sum(e['category'] not in ('constant', 'layout') for e in entries),
                constants=sum(e['category'] == 'constant' for e in entries),
                layouts=sum(e['category'] == 'layout' and '(' in e['signature'] for e in entries),
                fields=sum(e['category'] == 'layout' and '(' not in e['signature'] for e in entries),
                private_leaves=sum(len(v) for v in leaves.values()), runtime_exports=len(runtime))


def observed_entries(manifest):
    return [e for e in manifest['entries'] if e['category'] != 'layout']


def text_value(value, typ, policy):
    if typ == 'f64':
        numerical_nan = int(value, 16) & 0x7fffffffffffffff > 0x7ff0000000000000
        return 'nan' if numerical_nan and policy != 'bits' else str(int(value, 16))
    return str(value).lower()


def consumer_text(manifest, corpus):
    indices = {e['identity']: i for i, e in enumerate(observed_entries(manifest))}
    entries = {e['identity']: e for e in observed_entries(manifest)}
    types = {identity: value_type(e['signature']) for identity, e in entries.items()}
    rows = [f'complete-math-reference-v1|{len(corpus["records"])}|check']
    for case in corpus['records']:
        typ = types[case['identity']]
        entry = entries[case['identity']]
        args = [text_value(v, t, 'bits') for v, (_, t) in zip(case['inputs'], parameters(entry['signature']))]
        args += ['0'] * (3 - len(args))
        if typ == 'SinCos':
            expected = [text_value(case['expected'][f], 'f64', case['policy']) for f in ('sine', 'cosine')]
        elif typ == 'ExponentParts':
            expected = [text_value(case['expected']['significand'], 'f64', case['policy']), str(case['expected']['exponent'])]
        else:
            expected = [text_value(case['expected'], typ, case['policy']), '0']
        rows.append('|'.join([str(indices[case['identity']]), *args, *expected, str(case['budget'])]))
    return '\n'.join(rows) + '\n'


def source_text(manifest):
    lines = ['// Generated from the frozen inventory; see the math oracle README.',
             'import std::math as m;', 'import std::f64 as f;',
             'from std::io import read_stdin, write_stdout;', 'from std::str import Str;',
             'from std::vec import Vec;', 'from std::test import assert_true, assert_eq_i64;',
             'from qualified_checks import check_number;', '',
             'fn observe(index: i64, ref fields: Vec<Str>, indirect: bool) -> Str {']
    helpers = []
    for index, entry in enumerate(observed_entries(manifest)):
        name = entry['identity'].replace('std::math::', 'm::').replace('std::f64::', 'f::')
        typ = value_type(entry['signature'])
        ska_type = 'm::' + typ if typ in ('SinCos', 'ExponentParts') else typ
        lines.append(f'    if (index == {index}) {{')
        args = []
        params = parameters(entry['signature'])
        for i, (_, t) in enumerate(params):
            expression = f'f::from_bits(fields[{i+1}].to_u64()!)' if t == 'f64' else f'fields[{i+1}].to_i64()!'
            lines.append(f'        var a{i}: {t} = {expression};')
            args.append(f'a{i}')
        if entry['category'] == 'constant':
            lines.append(f'        var result: {ska_type} = {name};')
        else:
            # Keep argument/result typing explicit and check both ordinary call forms.
            signature = ', '.join(t for _, t in params)
            declarations = ', '.join(f'a{i}: {t}' for i, (_, t) in enumerate(params))
            helpers += [f'fn call_{index}({declarations}, indirect: bool) -> {ska_type} {{',
                        '    if (indirect) {',
                        f'        var operation: fn({signature}) -> {ska_type} = {name};',
                        f'        return operation({", ".join(args)});', '    }',
                        f'    return {name}({", ".join(args)});', '}', '']
            lines.append(f'        var result: {ska_type} = call_{index}({", ".join(args)}, indirect);')
        budget = 'fields[6].to_u64()!'
        if typ == 'f64':
            lines += [f'        check_number(result, fields[4], {budget});', '        return Str.from_u64(f::to_bits(result));']
        elif typ == 'SinCos':
            lines += [f'        check_number(result.sine, fields[4], {budget});',
                      f'        check_number(result.cosine, fields[5], {budget});',
                      '        return Str.from_u64(f::to_bits(result.sine)).concat(",").concat(Str.from_u64(f::to_bits(result.cosine)));']
        elif typ == 'ExponentParts':
            lines += [f'        check_number(result.significand, fields[4], {budget});',
                      '        assert_eq_i64(result.exponent, fields[5].to_i64()!);',
                      '        return Str.from_u64(f::to_bits(result.significand)).concat(",").concat(Str.from_i64(result.exponent));']
        else:
            conversion = {'bool': 'from_bool', 'i64': 'from_i64', 'u64': 'from_u64'}[typ]
            lines += [f'        var text: Str = Str.{conversion}(result);', '        assert_true(text == fields[4]);', '        return text;']
        lines.append('    }')
    lines += ['    assert_true(false);', '    return "";', '}', '',
              'fn main() -> i64 {', '    var rows: Vec<Str> = read_stdin().splitlines();',
              '    var header: Vec<Str> = rows[0].split("|");',
              '    assert_true(header[0] == "complete-math-reference-v1");',
              '    assert_eq_i64((i64)rows.len() - 1, header[1].to_i64()!);',
              '    for (row in 1 .. (i64)rows.len()) {',
              '        var fields: Vec<Str> = rows[row].split("|");',
              '        var direct: Str = observe(fields[0].to_i64()!, fields, false);',
              '        var indirect: Str = observe(fields[0].to_i64()!, fields, true);',
              '        if (header[2] == "observe") { write_stdout(Str.from_i64(row - 1).concat("|").concat(direct).concat("|").concat(indirect).concat("\\n")); }',
              '    }', '    return 0;', '}']
    return '\n'.join(lines + helpers) + '\n'


def write_consumers(manifest, corpus):
    reconcile(manifest, corpus)
    directory = ROOT.parents[1] / 'standard_math'
    (directory / 'complete_corpus.ska').write_text(source_text(manifest))
    (directory / 'complete_corpus_input.txt').write_text(consumer_text(manifest, corpus))

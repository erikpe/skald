#!/usr/bin/env python3
"""Measure matched dynamic math kernels; timing ratios are observations, not gates."""
import argparse
import gzip
import json
import platform
import shlex
from datetime import date
from pathlib import Path
from measurement_support import (REPOSITORY as ROOT, run_checked, runtime_artifact_identity,
    repository_identity, unique_run_directory, timing_summary, sha256_bytes, alternating_order)
from standard_math_measurements.structure import KERNELS, functions, bridge, probe_source, check_probes, c_functions

SOURCE = ROOT / 'tests/benchmarks/standard_math'
CFLAGS = ['-O2', '-std=c11', '-Wall', '-Wextra', '-Werror', '-fno-fast-math',
          '-ffp-contract=off', '-fno-math-errno', '-fno-tree-vectorize', '-march=x86-64', '-mtune=generic',
          '-fno-builtin-sin', '-fno-builtin-cos', '-fno-builtin-hypot', '-fno-builtin-fma']
PROFILES = {'default': [], 'optimization-none': ['--mir-optimization', 'none']}


def command(args, **kw):
    return run_checked(args, timeout_seconds=60, **kw)


def sizes(path):
    rows = command(['nm', '-S', '--defined-only', path]).stdout.decode().splitlines()
    return {f[3]: int(f[1], 16) for line in rows if len(f := line.split()) == 4}


def execute(executable, kernel, count, seed):
    result = command([executable, kernel, str(count), seed]).stdout.decode().strip().split('|')
    if len(result) != 3:
        raise ValueError('invalid benchmark result')
    checksum, ns, allocations = map(int, result)
    if allocations:
        raise ValueError(f'{kernel} made {allocations} Skald allocations')
    return dict(checksum=str(checksum), nanoseconds=ns, skald_allocations=allocations)


def collect(compiler, directory, inputs, repeats, iterations, captured_on):
    runtime = runtime_artifact_identity()
    archive = ROOT / runtime['archive']
    cc = shlex.split(runtime['configuration']['cc'])
    source_identity = {str(p.relative_to(ROOT)): sha256_bytes(p.read_bytes())
                       for p in (SOURCE / 'kernels.ska', SOURCE / 'reference.c', SOURCE / 'driver.c', SOURCE / 'inputs.json')}
    base = [*cc, *CFLAGS, '-I', ROOT / 'runtime/include']
    command([*base, '-c', SOURCE / 'driver.c', '-o', directory / 'driver.o'])
    command([*base, '-DSKALD_KERNELS', '-c', SOURCE / 'driver.c', '-o', directory / 'skald-driver.o'])
    command([*base, '-c', SOURCE / 'reference.c', '-o', directory / 'reference.o'])
    command([*base, '-S', SOURCE / 'reference.c', '-o', directory / 'reference.s'])
    command([*cc, directory / 'driver.o', directory / 'reference.o', archive, '-Wl,--wrap=ska_rt_alloc', '-lm', '-o', directory / 'c'])
    manifest = json.loads((ROOT / 'tests/golden/oracles/standard_math/manifest.json').read_text())
    probes, natives = probe_source(manifest)
    (directory / 'probes.ska').write_text(probes)
    products = {'c': dict(executable_bytes=(directory / 'c').stat().st_size,
                          function_bytes=sizes(directory / 'c'), c_bodies=c_functions((directory/'reference.s').read_text()))}
    for profile, flags in PROFILES.items():
        common = [compiler, SOURCE / 'kernels.ska', '--omit-runtime-trace', *flags, '--emit', 'asm']
        original = directory / (profile + '.s')
        command([*common, '-o', original])
        text = original.read_text()
        bridged = directory / (profile + '-bridge.s')
        bridged.write_text(bridge(text))
        command([*base, '-c', bridged, '-o', directory / (profile + '.o')])
        command([*cc, directory / 'skald-driver.o', directory / (profile + '.o'), archive,
                 '-Wl,--wrap=ska_rt_alloc', '-lm', '-o', directory / profile])
        probe_asm = directory / (profile + '-probes.s')
        command([compiler, directory / 'probes.ska', '--omit-runtime-trace', *flags, '--emit', 'asm', '-o', probe_asm])
        traced = directory / (profile + '-probes-traced.s')
        command([compiler, directory/'probes.ska', *flags, '--emit', 'asm', '-o', traced])
        products[profile] = dict(structure_traced=check_probes(traced.read_text(), natives), executable_bytes=(directory / profile).stat().st_size,
            function_bytes=sizes(directory / profile), kernels=functions(text),
            structure=check_probes(probe_asm.read_text(), natives), compiler_args=['--omit-runtime-trace', *flags])
    for name in ('c', *PROFILES):
        control = command([directory/name, 'allocation-control', '0', '0']).stdout
        if control != b'1\n':
            raise ValueError('Skald allocation counter failed its positive control')
        products[name]['allocation_control'] = 1
    observations, validation = [], []
    for kernel in KERNELS:
        for seed in inputs['seeds']:
            expected = {}
            for count in (0, iterations):
                warmup = execute(directory / 'c', kernel, count, seed)
                expected[count] = warmup['checksum']
                validation.append(dict(kernel=kernel, seed=seed, iterations=count, product='c', **warmup))
                for name in PROFILES:
                    actual = execute(directory / name, kernel, count, seed)
                    validation.append(dict(kernel=kernel, seed=seed, iterations=count, product=name, **actual))
                    if actual['checksum'] != warmup['checksum']:
                        raise ValueError(f'{kernel}/{name} checksum differs from strict C')
            for repeat in range(repeats):
                for count in (0, iterations):
                    for name in alternating_order(('c', *PROFILES), repeat):
                        result = execute(directory / name, kernel, count, seed)
                        if result['checksum'] != expected[count]:
                            raise ValueError('unstable consumed benchmark result')
                        observations.append(dict(kernel=kernel, seed=seed, iterations=count,
                                                 repeat=repeat, product=name, **result))
        print('Measured', kernel, flush=True)
    summaries = []
    for kernel in KERNELS:
        for seed in inputs['seeds']:
            for name in ('c', *PROFILES):
                for count in (0, iterations):
                    selected = [r for r in observations if (r['kernel'],r['seed'],r['product'],r['iterations']) == (kernel,seed,name,count)]
                    summary = timing_summary([r['nanoseconds'] / 1e6 for r in selected])
                    summaries.append(dict(kernel=kernel, seed=seed, product=name, iterations=count,
                                          checksum=selected[0]['checksum'], timing=summary))
    cpu = next((line.split(':',1)[1].strip() for line in Path('/proc/cpuinfo').read_text().splitlines() if line.startswith('model name')), 'unknown')
    report = dict(schema=1, captured_on=captured_on, repository=repository_identity(), target='x86_64-sysv',
                  host=platform.platform(), cpu=cpu, libc=list(platform.libc_ver()),
                  c_compiler=command([*cc,'--version']).stdout.decode().splitlines()[0], c_flags=CFLAGS,
                  compiler_sha256=sha256_bytes(compiler.read_bytes()), runtime=runtime,
                  harness_sha256={str(path.relative_to(ROOT)): sha256_bytes(path.read_bytes()) for path in
                      (Path(__file__).resolve(), ROOT/'scripts/standard_math_measurements/structure.py', ROOT/'scripts/standard_math_measurements/verify.py', ROOT/'scripts/measurement_support.py')},
                  inputs=inputs, repeats=repeats, iterations=iterations, source_sha256=source_identity,
                  products=products, validation=validation, observations=observations, summaries=summaries)
    artifacts = {}
    for path in [SOURCE/'kernels.ska', SOURCE/'reference.c', SOURCE/'driver.c', SOURCE/'inputs.json', directory/'probes.ska',
                 *sorted(directory.glob('*.s'))]:
        name = path.name + ('.gz' if path.suffix=='.s' else '')
        data = path.read_bytes()
        destination = directory / name
        if path.suffix=='.s':
            destination.write_bytes(gzip.compress(data, mtime=0))
        elif destination != path:
            destination.write_bytes(data)
        artifacts[name] = sha256_bytes(destination.read_bytes())
    report['artifacts_sha256'] = artifacts
    (directory/'report.json').write_text(json.dumps(report,indent=2)+'\n')
    from standard_math_measurements.verify import verify_record
    verify_record(directory)
    return report


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--compiler', type=Path, default=ROOT/'target/golden/skac')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--iterations', type=int)
    parser.add_argument('--repeats', type=int)
    parser.add_argument('--captured-on', type=date.fromisoformat, default=date.today())
    args = parser.parse_args()
    inputs = json.loads((SOURCE/'inputs.json').read_text())
    iterations = inputs['iterations'] if args.iterations is None else args.iterations
    repeats = inputs['repeats'] if args.repeats is None else args.repeats
    if iterations < 1 or repeats < 1 or platform.machine() != 'x86_64':
        parser.error('requires positive iterations/repeats and the supported x86-64 host')
    directory = unique_run_directory(ROOT/'build/measurements/standard-math') if args.output is None else args.output.resolve()
    directory.mkdir(parents=True, exist_ok=True)
    collect(args.compiler.resolve(), directory, inputs, repeats, iterations, args.captured_on.isoformat())
    print('Report:', directory/'report.json')

"""Replay retained benchmark integrity and structural rules without timing work."""
import gzip
import json
from pathlib import Path
from measurement_support import sha256_bytes, timing_summary, alternating_order
from .structure import KERNELS, check_probes, functions, c_functions, bridge


def verify_record(directory):
    report = json.loads((directory / 'report.json').read_text())
    if report['schema'] != 1 or report['target'] != 'x86_64-sysv':
        raise ValueError('unsupported standard-math benchmark record')
    for name, digest in report['artifacts_sha256'].items():
        if Path(name).name != name or sha256_bytes((directory / name).read_bytes()) != digest:
            raise ValueError('benchmark artifact hash mismatch')
    if any(p['allocation_control'] != 1 for p in report['products'].values()):
        raise ValueError('allocation counter positive control missing')
    reference = gzip.decompress((directory / 'reference.s.gz').read_bytes()).decode()
    if c_functions(reference) != report['products']['c']['c_bodies']:
        raise ValueError('retained C structure mismatch')
    for profile in ('default', 'optimization-none'):
        assembly = gzip.decompress((directory / (profile + '-probes.s.gz')).read_bytes()).decode()
        names = [name.split('::probe_')[1] for name, row in functions(assembly).items()
                 if name.startswith('probes::probe_') and len(row['calls']) == 1
                 and row['calls'][0].startswith('ska_rt_math_')]
        if len(names) != 29 or check_probes(assembly, names) != report['products'][profile]['structure']:
            raise ValueError('retained structural profile mismatch')
        traced = gzip.decompress((directory / (profile + '-probes-traced.s.gz')).read_bytes()).decode()
        if check_probes(traced, names) != report['products'][profile]['structure_traced']:
            raise ValueError('retained trace-enabled structural profile mismatch')
        kernel_asm = gzip.decompress((directory / (profile + '.s.gz')).read_bytes()).decode()
        bridged = gzip.decompress((directory / (profile + '-bridge.s.gz')).read_bytes()).decode()
        if bridge(kernel_asm) != bridged:
            raise ValueError('benchmark bridge changed kernel instructions')
        if functions(kernel_asm) != report['products'][profile]['kernels']:
            raise ValueError('retained kernel structure mismatch')
        indirect = report['products'][profile]['kernels']['kernels::sin_indirect']['calls']
        if not any(call.startswith('r') for call in indirect):
            raise ValueError('function-value kernel lost its indirect call')
    if report['iterations'] < 1 or report['repeats'] < 1 or not report['inputs']['seeds']:
        raise ValueError('invalid benchmark dimensions')
    if report['inputs'] != json.loads((directory/'inputs.json').read_text()):
        raise ValueError('retained input set mismatch')
    order = [(k, seed, product, count, repeat) for k in KERNELS for seed in report['inputs']['seeds']
             for repeat in range(report['repeats']) for count in (0, report['iterations'])
             for product in alternating_order(('c', 'default', 'optimization-none'),repeat)]
    expected = set(order)
    seen, groups, checksums = set(), {}, {}
    for position, row in enumerate(report['observations']):
        key = (row['kernel'],row['seed'],row['product'],row['iterations'],row['repeat'])
        if position >= len(order) or key != order[position] or key in seen or key not in expected or row['skald_allocations'] != 0 or row['nanoseconds'] < 0:
            raise ValueError('invalid native benchmark observation')
        seen.add(key)
        group = key[:4]
        groups.setdefault(group, []).append(row['nanoseconds'] / 1e6)
        numerical_key = (row['kernel'],row['seed'],row['iterations'])
        checksums.setdefault(numerical_key,set()).add(row['checksum'])
        if row['iterations'] == 0 and int(row['checksum']) != int(row['seed'],16):
            raise ValueError('zero-iteration control mismatch')
    if seen != expected or any(len(values) != 1 for values in checksums.values()):
        raise ValueError('missing runs or mismatched consumed results')
    if len(report['summaries']) != len(groups):
        raise ValueError('incomplete timing summaries')
    for row in report['summaries']:
        key = (row['kernel'],row['seed'],row['product'],row['iterations'])
        numerical_key=(row['kernel'],row['seed'],row['iterations'])
        if row['checksum'] not in checksums[numerical_key] or row['timing'] != timing_summary(groups.pop(key)):
            raise ValueError('timing summary mismatch')
    validation_seen=set()
    for row in report['validation']:
        identity=(row['kernel'],row['seed'],row['product'],row['iterations'])
        if identity in validation_seen or identity not in {k[:4] for k in expected}:
            raise ValueError('duplicate or unexpected validation run')
        validation_seen.add(identity)
        key=(row['kernel'],row['seed'],row['iterations'])
        if row['skald_allocations'] or row['checksum'] not in checksums[key]:
            raise ValueError('untimed validation mismatch')
    if len(report['validation']) != len(KERNELS)*len(report['inputs']['seeds'])*3*2:
        raise ValueError('incomplete untimed validation')
    return report

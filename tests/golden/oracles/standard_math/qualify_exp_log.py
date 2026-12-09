"""Capture/replay exponential/logarithmic accuracy against retained MPFR data.

Run after make runtime-test. Regeneration is explicit; ordinary tests replay the
retained observation with no MPFR, native compiler or host-libm Python oracle.
"""
import argparse
import hashlib
import json
from pathlib import Path
import platform
import shlex
import subprocess

from exp_log import OPERATIONS, records
from reference import ROOT, category, load, matches, ordered


def corpus_digest(cases):
    payload = json.dumps(cases, sort_keys=True, separators=(',', ':')).encode()
    return hashlib.sha256(payload).hexdigest()


def summarize(cases, observations):
    if len(cases) != len(observations):
        raise ValueError('incomplete native observations')
    summary = {name: dict(cases=0, finite_cases=0, worst_steps=0, worst_case=None,
                         classification_or_sign_failures=0, accuracy_failures=0)
               for name, _ in OPERATIONS}
    for case, actual in zip(cases, observations):
        row = summary[case['identity'].split('::')[-1]]
        row['cases'] += 1
        expected, policy = case['expected'], case['policy']
        if not matches(actual, expected, policy, case['budget']):
            same_class_and_sign = (category(int(actual, 16)) == category(int(expected, 16))
                                   and ((int(actual, 16) ^ int(expected, 16)) >> 63) == 0)
            row['accuracy_failures' if same_class_and_sign else 'classification_or_sign_failures'] += 1
        if category(int(expected, 16)) == 'finite' and category(int(actual, 16)) == 'finite':
            row['finite_cases'] += 1
            steps = abs(ordered(int(actual, 16)) - ordered(int(expected, 16)))
            if row['worst_case'] is None or steps > row['worst_steps']:
                row['worst_steps'], row['worst_case'] = steps, case['id']
    return summary


def validate_report(report, cases):
    if (report['schema'] != 1 or report['target'] != 'x86_64-sysv'
            or report['machine'] != 'x86_64' or report['family_corpus_sha256'] != corpus_digest(cases)):
        raise ValueError('stale exponential/logarithmic qualification')
    summary = summarize(cases, report['observations'])
    if summary != report['summary']:
        raise ValueError('qualification summary does not match observations')
    if any(row['accuracy_failures'] or row['classification_or_sign_failures'] or row['worst_steps'] > 4
           for row in summary.values()):
        raise ValueError('exponential/logarithmic qualification failed')
    return summary


def capture(harness):
    if platform.machine() != 'x86_64':
        raise ValueError('qualification capture requires the supported x86-64 host')
    cases = records(load('corpus.json'))
    output = subprocess.run([str(harness.resolve()), '--observe-exp-log'],
                            check=True, capture_output=True, text=True).stdout.splitlines()
    observations = []
    for index, line in enumerate(output):
        identifier, actual = line.split('|')
        if int(identifier) != index:
            raise ValueError('unordered native observations')
        observations.append(actual)
    config = dict(line.split('=', 1) for line in (harness.parent / 'build-config.txt').read_text().splitlines())
    compiler = subprocess.run(shlex.split(config['cc']) + ['--version'], check=True,
                              capture_output=True, text=True).stdout.splitlines()[0]
    report = dict(schema=1, target='x86_64-sysv', machine=platform.machine(),
                  host=platform.platform(), libc=list(platform.libc_ver()), compiler=compiler,
                  runtime_build=config, oracle=load('corpus.json')['oracle'],
                  family_corpus_sha256=corpus_digest(cases), observations=observations,
                  summary=summarize(cases, observations))
    validate_report(report, cases)
    return report


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--harness', type=Path, default=ROOT.parents[3] / 'build/runtime/test_runtime_math')
    parser.add_argument('--output', type=Path, default=ROOT / 'exp_log_qualification.json')
    args = parser.parse_args()
    report = capture(args.harness)
    args.output.write_text(json.dumps(report, indent=2) + '\n')
    for name, row in report['summary'].items():
        print(f'{name}: {row["cases"]} cases, worst {row["worst_steps"]} adjacent-value steps')

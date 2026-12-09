"""Capture/replay inverse-angle qualification after runtime-test."""
import argparse
import json
from pathlib import Path
from inverse_angles import BUDGETS, records, range_failures
from reference import ROOT, load
from qualification import capture as _capture, validate_report as _validate_report


def validate_report(report, cases):
    summary = _validate_report(report, cases, BUDGETS)
    failures = range_failures(cases, report['observations'])
    if failures != report['principal_range_failures'] or any(failures.values()):
        raise ValueError('principal range qualification failed')
    return summary


def capture(harness):
    cases = records(load('corpus.json'))
    report = _capture(harness, cases, '--observe-inverse-angles', BUDGETS)
    report['principal_range_failures'] = range_failures(cases, report['observations'])
    validate_report(report, cases)
    return report


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--harness', type=Path, default=ROOT.parents[3] / 'build/runtime/test_runtime_math')
    parser.add_argument('--output', type=Path, default=ROOT / 'inverse_angles_qualification.json')
    args = parser.parse_args()
    report = capture(args.harness)
    args.output.write_text(json.dumps(report, indent=2) + '\n')
    for name, row in report['summary'].items():
        print(f'{name}: {row["cases"]} cases, worst {row["worst_steps"]} adjacent-value steps')

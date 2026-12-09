"""Capture/replay exponential/logarithmic accuracy against retained MPFR data.

Run after make runtime-test. Regeneration is explicit; ordinary tests replay the
retained observation with no MPFR, native compiler or host-libm Python oracle.
"""
import argparse
import json
from pathlib import Path

from exp_log import OPERATIONS, records
from reference import ROOT, load
from qualification import validate_report as _validate_report, capture as _capture

BUDGETS = {name: 4 for name, _ in OPERATIONS}


def validate_report(report, cases):
    return _validate_report(report, cases, BUDGETS)


def capture(harness):
    return _capture(harness, records(load('corpus.json')), '--observe-exp-log', BUDGETS)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--harness', type=Path, default=ROOT.parents[3] / 'build/runtime/test_runtime_math')
    parser.add_argument('--output', type=Path, default=ROOT / 'exp_log_qualification.json')
    args = parser.parse_args()
    report = capture(args.harness)
    args.output.write_text(json.dumps(report, indent=2) + '\n')
    for name, row in report['summary'].items():
        print(f'{name}: {row["cases"]} cases, worst {row["worst_steps"]} adjacent-value steps')

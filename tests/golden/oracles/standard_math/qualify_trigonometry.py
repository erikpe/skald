"""Capture/replay forward-angle qualification after building the runtime harness."""
import argparse
import json
from pathlib import Path
from trigonometry import BUDGETS, scalar_records
from reference import ROOT, load
from qualification import capture as _capture, validate_report as _validate_report


def validate_report(report, cases):
    return _validate_report(report, cases, BUDGETS)


def capture(harness):
    return _capture(harness, scalar_records(load('corpus.json')), '--observe-trigonometry', BUDGETS)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--harness', type=Path, default=ROOT.parents[3] / 'build/runtime/test_runtime_math')
    parser.add_argument('--output', type=Path, default=ROOT / 'trigonometry_qualification.json')
    args = parser.parse_args()
    report = capture(args.harness)
    args.output.write_text(json.dumps(report, indent=2) + '\n')
    for name, row in report['summary'].items():
        print(f'{name}: {row["cases"]} cases, worst {row["worst_steps"]} adjacent-value steps')

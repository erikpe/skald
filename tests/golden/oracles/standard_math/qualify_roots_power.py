"""Capture/replay real-root, magnitude and power qualification after runtime-test."""
import argparse
import json
from pathlib import Path
from roots_power import BUDGETS, records
from reference import ROOT, load
from qualification import capture as _capture, validate_report as _validate_report


def validate_report(report, cases):
    return _validate_report(report, cases, BUDGETS)


def capture(harness):
    return _capture(harness, records(load('corpus.json')), '--observe-roots-power', BUDGETS)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--harness', type=Path, default=ROOT.parents[3] / 'build/runtime/test_runtime_math')
    parser.add_argument('--output', type=Path, default=ROOT / 'roots_power_qualification.json')
    args = parser.parse_args()
    report = capture(args.harness)
    args.output.write_text(json.dumps(report, indent=2) + '\n')
    for name, row in report['summary'].items():
        print(f'{name}: {row["cases"]} cases, worst {row["worst_steps"]} adjacent-value steps')

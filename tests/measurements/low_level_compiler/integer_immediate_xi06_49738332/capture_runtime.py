"""Capture alternating paired native runs of the frozen eight-case corpus."""
import argparse
import csv
import hashlib
import subprocess
import time
from pathlib import Path

CASES = ("u64_while", "u8_range", "scalar_omitted", "scalar_enabled",
         "allocation_pilot", "vec_growth", "primitive_profile", "vm_modules")


def run(path):
    start = time.perf_counter_ns()
    result = subprocess.run([str(path)], capture_output=True, timeout=15, check=False)
    elapsed_ms = (time.perf_counter_ns() - start) / 1_000_000
    return (f"{elapsed_ms:.3f}", result.returncode,
            hashlib.sha256(result.stdout).hexdigest(),
            hashlib.sha256(result.stderr).hexdigest())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--pairs", type=int, default=21)
    args = parser.parse_args()
    paths = {"baseline": args.baseline, "candidate": args.candidate}
    with args.output.open("w", newline="") as output:
        writer = csv.writer(output, delimiter="\t", lineterminator="\n")
        writer.writerow(("case", "pair", "side", "elapsed_ms", "exit_status",
                         "stdout_sha256", "stderr_sha256"))
        for case in CASES:
            for directory in paths.values():
                run(directory / case)  # warm both binaries once
            for pair in range(args.pairs):
                order = ("baseline", "candidate") if pair % 2 == 0 else ("candidate", "baseline")
                for side in order:
                    writer.writerow((case, pair, side, *run(paths[side] / case)))


if __name__ == "__main__":
    main()

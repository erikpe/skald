#!/usr/bin/env python3
"""Measure bigint batches with matched zero-iteration baselines; no timing gates."""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import platform
import re
import shlex
import sys

from measurement_support import (
    REPOSITORY, MeasurementFailure, repository_identity, resolve_repository_path,
    runtime_artifact_identity, run_checked, timed_process, timing_summary, unique_run_directory,
)


SOURCE = REPOSITORY / "tests/benchmarks/bigint/operations.ska"
SOURCE_PATHS = [SOURCE, REPOSITORY / "std/std/bigint.ska", Path(__file__).resolve()]
COMPILER_FLAGS = ["--mir-optimization", "default", "--omit-runtime-trace"]


@dataclass(frozen=True)
class Workload:
    name: str
    mode: str
    left: str
    right: str
    iterations: int
    setup_checksum: int
    metric: int

    def expected(self, iterations: int) -> bytes:
        checksum = (self.setup_checksum + iterations * self.metric
                    + iterations * (iterations - 1) // 2) % (1 << 64)
        return f"{checksum}\n".encode("ascii")


def workloads() -> list[Workload]:
    previous_limit = sys.get_int_max_str_digits() if hasattr(sys, "get_int_max_str_digits") else None
    try:
        if previous_limit is not None:
            sys.set_int_max_str_digits(0)  # Only our trusted generated integers.
        result = []

        def add(name: str, mode: str, a: int, b: int, count: int) -> None:
            metric = {"parse": a.bit_length, "format": lambda: len(str(a)),
                      "copy": a.bit_length, "negate": a.bit_length,
                      "multiply": lambda: (a * b).bit_length(),
                      "divide": lambda: (a // b).bit_length()}[mode]()
            result.append(Workload(name, mode, str(a), str(b), count,
                                   a.bit_length() + b.bit_length(), metric))

        for digits in [100, 1000, 10000]:
            a = 9 * 10**(digits - 1) + 1
            count = max(10, 5_000_000 // (digits * digits // 10 + digits))
            for mode in ["parse", "format"]:
                add(f"{mode}-{digits}-digits", mode, a, 17, count)
        for limbs in [32, 128, 512]:
            a = (1 << (32 * limbs)) - 19
            b = (1 << (32 * limbs - 1)) + 17
            add(f"multiply-{limbs}x{limbs}-limbs", "multiply", a, b,
                max(5, 1_000_000 // (limbs * limbs)))
            add(f"multiply-{limbs}x2-limbs", "multiply", a, (1 << 63) + 17,
                max(5, 1_000_000 // (limbs * 2)))
            add(f"divide-{limbs * 2}by{limbs}-limbs", "divide", a * b + 7, b,
                max(5, 1_000_000 // (limbs * limbs)))
            for divisor_limbs, divisor in [(2, (1 << 63) + 17), (1, 1_000_000_000)]:
                add(f"divide-{limbs}by{divisor_limbs}-limbs", "divide", a, divisor,
                    max(5, 1_000_000 // (limbs * divisor_limbs)))
        for limbs in [1, 32, 512]:
            a = (1 << (32 * limbs)) - 19
            for mode in ["copy", "negate"]:
                add(f"{mode}-{limbs}-limbs", mode, a, 17, 100_000)
        return result
    finally:
        if previous_limit is not None:
            sys.set_int_max_str_digits(previous_limit)


INSPECTED_SOURCES = {"operations::copy_value"}
INSPECTED_SOURCES.update("std::bigint::BigInt." + name for name in [
    "op_neg", "op_mul", "_add_magnitude", "_subtract_magnitude",
    "_divide_normalized", "_divide_small_in_place", "_subtract_product",
    "_add_back", "parse", "to_string", "_grow_parse_buffer", "_copy_limbs",
])


def allocation_profile(assembly: str) -> dict[str, list[str]]:
    """Report direct allocation-related calls inside exact source bodies."""
    pattern = re.compile(
        r"^# source [^\n]*: (?P<name>[^\n]+)\n"
        r"\.type (?P<symbol>[^,]+), @function\n"
        r"(?P<body>.*?)^\.size (?P=symbol),", re.MULTILINE | re.DOTALL)
    selected = INSPECTED_SOURCES
    result = {}
    for match in pattern.finditer(assembly):
        name = match["name"]
        if name in selected:
            calls = re.findall(r"^\s+call ([^\s]+)", match["body"], re.MULTILINE)
            result[name] = [target for target in calls if any(marker in target for marker in
                ["_alloc", "_copy_limbs", "_normalized_limbs", "_grow_parse_buffer", "Str_from_bytes"])]
    if set(result) != selected:
        raise MeasurementFailure(f"missing source bodies for inspection: {sorted(selected - set(result))}")
    return result


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compiler", default="target/golden/skac")
    parser.add_argument("--compiler-profile", default="golden")
    parser.add_argument("--warmups", type=int, default=1)
    parser.add_argument("--repeats", type=int, default=5)
    parser.add_argument("--timeout", type=float, default=60.0)
    parser.add_argument("--output", type=Path, help="also retain the JSON report here")
    args = parser.parse_args()
    if args.warmups < 0 or args.repeats < 1 or args.timeout <= 0:
        parser.error("warmups must be nonnegative; repeats and timeout must be positive")
    compiler = resolve_repository_path(args.compiler)
    directory = unique_run_directory(REPOSITORY / "build/measurements/bigint", "run")
    executable = directory / "operations"
    assembly = directory / "operations.s"
    _, compile_ms = timed_process([compiler, SOURCE, *COMPILER_FLAGS, "-o", executable],
                                  operation="bigint benchmark compilation", timeout_seconds=args.timeout)
    _, assembly_ms = timed_process([compiler, SOURCE, *COMPILER_FLAGS, "--emit", "asm", "-o", assembly],
                                   operation="bigint assembly emission", timeout_seconds=args.timeout)
    report = {
        "format": 1,
        "repository": repository_identity(args.timeout),
        "host": {"machine": platform.machine(), "platform": platform.platform(),
                 "python": sys.version.splitlines()[0]},
        "compiler": {"path": str(compiler), "profile": args.compiler_profile,
                     "sha256": sha256(compiler), "flags": COMPILER_FLAGS},
        "runtime": runtime_artifact_identity(),
        "sources": {str(p.relative_to(REPOSITORY)): sha256(p) for p in SOURCE_PATHS},
        "warmups": args.warmups, "repeats": args.repeats,
        "timeout_seconds": args.timeout, "target": "x86_64-sysv",
        "run_directory": str(directory.relative_to(REPOSITORY)),
        "compile_ms": compile_ms, "assembly_ms": assembly_ms,
        "assembly_sha256": sha256(assembly), "executable_sha256": sha256(executable),
        "allocation_calls": allocation_profile(assembly.read_text()),
        "workloads": [],
    }
    report["toolchain"] = {
        "rustc": run_checked(["rustc", "--version"], timeout_seconds=args.timeout).stdout.decode().strip(),
        "skac": run_checked([compiler, "--version"], timeout_seconds=args.timeout).stdout.decode().strip(),
        "cc": run_checked([*shlex.split(report["runtime"]["configuration"]["cc"]), "--version"],
                          timeout_seconds=args.timeout).stdout.decode().splitlines()[0],
    }
    cpuinfo = Path("/proc/cpuinfo")
    if cpuinfo.is_file():
        report["host"]["cpu"] = next((line.split(":", 1)[1].strip()
            for line in cpuinfo.read_text().splitlines() if line.startswith("model name")), "unknown")
    for workload in workloads():
        input_path = directory / f"{workload.name}.txt"
        input_path.write_text(workload.left + "\n" + workload.right + "\n", encoding="ascii")
        samples = {0: [], workload.iterations: []}
        for iteration in range(args.warmups + args.repeats):
            order = [0, workload.iterations] if iteration % 2 == 0 else [workload.iterations, 0]
            for count in order:
                completed, elapsed = timed_process(
                    [executable, workload.mode, str(count), input_path],
                    operation=workload.name, timeout_seconds=args.timeout)
                if completed.stdout != workload.expected(count) or completed.stderr:
                    raise MeasurementFailure(f"incorrect benchmark observation for {workload.name}: {completed!r}")
                if iteration >= args.warmups:
                    samples[count].append(elapsed)
        baseline = timing_summary(samples[0])
        batch = timing_summary(samples[workload.iterations])
        excess_us = (batch["median_ms"] - baseline["median_ms"]) * 1000 / workload.iterations
        report["workloads"].append({
            "name": workload.name, "mode": workload.mode, "iterations": workload.iterations,
            "input_bytes": input_path.stat().st_size, "input_sha256": sha256(input_path),
            "expected_checksum": workload.expected(workload.iterations).decode().strip(),
            "baseline_samples_ms": samples[0], "batch_samples_ms": samples[workload.iterations],
            "baseline": baseline, "batch": batch, "estimated_operation_us": excess_us,
        })
        print(f"{workload.name}: {excess_us:.3f} us/op (batch {batch['median_ms']:.3f} ms, baseline {baseline['median_ms']:.3f} ms)", flush=True)
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    (directory / "report.json").write_text(encoded)
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(f"report: {directory / 'report.json'}")


if __name__ == "__main__":
    main()

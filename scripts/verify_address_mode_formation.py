#!/usr/bin/env python3
"""Verify retained AM07 address-mode evidence and replay its comparison."""

from __future__ import annotations

import argparse
from pathlib import Path

from cleanup_measurements.comparison import compare_runs
from cleanup_measurements.observations import (
    parse_analysis_usage,
    parse_pass_occurrences,
    parse_phase_metrics,
)
from measurement_support import MeasurementFailure, sha256_bytes
from verify_low_level_baseline import read_json, verify_events

EVIDENCE_FILES = {
    "README.md",
    "build-record.json",
    "checkpoint.json",
    "comparison.json",
    "manifest.json",
    "observations.json.gz",
    "pair-1.json.gz",
    "pair-2.json.gz",
}
WORKLOADS = ("native/range-u64-while", "native/scalar-calls-omitted")


def require(condition: bool, message: str) -> None:
    if not condition:
        raise MeasurementFailure(message)


def metric_total(entry: dict, phase: str, metric: str) -> int:
    return sum(
        item["value"]
        for observation in entry["backend_observations"]
        if observation["phase"] == phase
        for item in observation["metrics"]
        if item["name"] == metric
    )


def verify_bundle(directory: Path) -> dict:
    index = read_json(directory / "index.json")
    require(
        index.get("schema") == 1
        and index.get("kind") == "x86-address-mode-formation-am07-evidence",
        "unsupported evidence index",
    )
    require(
        set(index["files"]) == EVIDENCE_FILES,
        "evidence files are missing or unexpected",
    )
    for name, digest in index["files"].items():
        require(
            sha256_bytes((directory / name).read_bytes()) == digest,
            f"hash mismatch: {name}",
        )

    manifest = read_json(directory / "manifest.json")
    expected_semantics = {
        workload["id"]: {
            "status": workload["expected"]["status"],
            "stdout_sha256": sha256_bytes(workload["expected"]["stdout"].encode()),
            "stderr_sha256": sha256_bytes(workload["expected"]["stderr"].encode()),
        }
        for workload in manifest["workloads"]
        if workload["id"] in WORKLOADS
    }
    require(
        set(expected_semantics) == set(WORKLOADS),
        "manifest does not contain both AM07 witnesses",
    )
    first, second = (
        read_json(directory / name)
        for name in ("pair-1.json.gz", "pair-2.json.gz")
    )
    stored = read_json(directory / "comparison.json")
    replayed = compare_runs(first, second)
    require(
        replayed == {key: value for key, value in stored.items() if key != "captures"},
        "stored comparison does not reproduce from raw samples",
    )
    require(
        {first["provenance"]["order_start"], second["provenance"]["order_start"]}
        == {0, 1},
        "captures do not reverse their starting order",
    )
    for report in (first, second):
        require(
            report["qualification"] == "subset",
            "AM07 must remain the exact two-witness subset",
        )
        require(
            tuple(w["id"] for w in report["compatibility"]["workloads"]) == WORKLOADS,
            "AM07 workload inventory changed",
        )
        verify_events(report)
    for role in ("baseline", "candidate"):
        first_entries = {
            entry["id"]: entry for entry in first["variants"][role]["workloads"]
        }
        second_entries = {
            entry["id"]: entry for entry in second["variants"][role]["workloads"]
        }
        for identity in WORKLOADS:
            require(
                all(
                    first_entries[identity][field] == second_entries[identity][field]
                    for field in (
                        "assembly_sha256",
                        "executable_sha256",
                        "backend_observations",
                        "native_semantics",
                    )
                ),
                f"{identity}/{role} deterministic artifacts or observations changed",
            )

    observations = read_json(directory / "observations.json.gz")
    observation_index = {
        (row["capture"], row["workload"], row["role"]): row
        for row in observations
    }
    require(
        len(observation_index) == len(observations) == 8,
        "missing or duplicate retained raw observations",
    )
    reports = {"first": first, "second": second}
    for capture, report in reports.items():
        for role, variant in report["variants"].items():
            for entry in variant["workloads"]:
                raw = observation_index[(capture, entry["id"], role)]
                stderr = raw["trace_stderr"].encode()
                require(entry["backend_observations"] == parse_phase_metrics(stderr),
                        "backend observations differ from retained stderr")
                require(entry["observations"] == {
                    "passes": parse_pass_occurrences(stderr),
                    "analysis": parse_analysis_usage(stderr),
                }, "MIR observations differ from retained stderr")
                require(
                    entry["native_semantics"] == expected_semantics[entry["id"]],
                    "native semantics differ from the frozen manifest",
                )
                require(all(sha256_bytes(raw[f"native_{stream}"].encode())
                            == entry["native_semantics"][f"{stream}_sha256"]
                            for stream in ("stdout", "stderr")),
                        "native output differs from semantic digest")

    checkpoint = read_json(directory / "checkpoint.json")
    require(checkpoint["decision"] == "proceed-to-la06", "AM07 decision changed")
    expectations = {
        "native/range-u64-while": {"previous_exact_candidates": 13, "formed": 13},
        "native/scalar-calls-omitted": {"previous_exact_candidates": 841, "formed": 1072},
    }
    for report in (first, second):
        entries = {
            entry["id"]: entry
            for entry in report["variants"]["candidate"]["workloads"]
        }
        for identity, expectation in expectations.items():
            entry = entries[identity]
            formed = metric_total(
                entry, "instruction selection and closure", "formed object accesses"
            )
            eligible = metric_total(
                entry, "instruction selection and closure", "eligible object accesses"
            )
            object_modes = metric_total(
                entry, "instruction selection and closure", "object address modes"
            )
            require(
                formed == eligible == object_modes == expectation["formed"],
                f"{identity} formation totals changed",
            )
            require(
                formed >= expectation["previous_exact_candidates"],
                f"{identity} did not account for every previous exact candidate",
            )
    return replayed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    try:
        comparison = verify_bundle(args.directory)
    except (OSError, ValueError, KeyError, TypeError, MeasurementFailure) as error:
        parser.exit(1, f"address-mode evidence verification failed: {error}\n")
    print(f"address-mode evidence verified; comparison: {comparison['outcome']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

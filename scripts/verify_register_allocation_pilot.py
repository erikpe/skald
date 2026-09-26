#!/usr/bin/env python3
"""Verify retained RA09 register-allocation pilot evidence and thresholds."""

from __future__ import annotations

import argparse
import hashlib
import json
import statistics
from pathlib import Path

from cleanup_measurements.comparison import compare_runs
from measurement_support import MeasurementFailure, REPOSITORY, sha256_bytes
from verify_low_level_baseline import read_json

FILES = {
    "README.md", "build-record.json", "candidate.patch", "checkpoint.json",
    "comparison.json", "manifest.json", "pair-1.json.gz", "pair-2.json.gz",
    "thresholds.json",
}
WORKLOADS = (
    "native/range-u64-while",
    "native/scalar-calls-omitted",
    "native/register-allocation-pilot",
)
COVERAGE = {
    "straight-line", "branches", "loops", "joins", "calls", "integer-pressure",
    "floating-pressure", "spills", "preservation", "transfer-cycles",
}
STATIC_FIELDS = {
    "instructions_max": "instructions",
    "moves_max": "moves",
    "frame_traffic_max": "frame_traffic",
    "maximum_frame_bytes_max": "maximum_frame_bytes",
    "native_text_bytes_max": "native_text_bytes",
}


def require(condition: bool, message: str) -> None:
    if not condition:
        raise MeasurementFailure(message)


def metric_total(entry: dict, phase: str, name: str) -> int:
    return sum(
        metric["value"]
        for observation in entry["backend_observations"]
        if observation["phase"] == phase
        for metric in observation["metrics"]
        if metric["name"] == name
    )


def stable_frontend_and_selection(entry: dict) -> list[dict]:
    phases = {
        "low-level planning",
        "LIR lowering and publication",
        "instruction selection and closure",
    }
    return [
        observation
        for observation in entry["backend_observations"]
        if observation["phase"] in phases
    ]


def summarize_entry(entry: dict) -> dict:
    frames = entry["frames"]
    require(frames.get("status") == "supported", "unsupported frame evidence")
    functions = frames["functions"]
    require(functions, "empty frame inventory")
    allocation = {}
    for observation in entry["backend_observations"]:
        if observation["phase"] == "register allocation":
            for metric in observation["metrics"]:
                allocation[metric["name"]] = allocation.get(metric["name"], 0) + metric["value"]
    return {
        "assembly_sha256": entry["assembly_sha256"],
        "executable_sha256": entry["executable_sha256"],
        "native_semantics": entry["native_semantics"],
        "instructions": entry["emission"]["instructions"],
        "moves": entry["emission"]["moves"],
        "frame_traffic": sum(item["static_frame_accesses"] for item in functions.values()),
        "maximum_frame_bytes": max(item["max_stack_bytes"] for item in functions.values()),
        "native_text_bytes": entry["native_text"]["bytes"],
        "compile_wall_ms_median": statistics.median(
            sample["wall_ms"] for sample in entry["compile_samples"]
        ),
        "compile_peak_rss_kib_median": statistics.median(
            sample["peak_rss_kib"] for sample in entry["compile_samples"]
        ),
        "native_wall_ms_median": statistics.median(entry["native_samples_ms"]),
        "allocation": allocation,
    }


def summarize_capture(report: dict) -> dict:
    index = {
        role: {entry["id"]: entry for entry in variant["workloads"]}
        for role, variant in report["variants"].items()
    }
    return {
        "run_id": report["run_id"],
        "order_start": report["provenance"]["order_start"],
        "workloads": {
            identity: {
                role: summarize_entry(index[role][identity])
                for role in ("baseline", "candidate")
            }
            for identity in WORKLOADS
        },
    }


def verify_thresholds(report: dict, thresholds: dict) -> None:
    entries = {
        role: {entry["id"]: entry for entry in variant["workloads"]}
        for role, variant in report["variants"].items()
    }
    common = thresholds["requirements"]["all"]
    for identity in WORKLOADS:
        baseline = summarize_entry(entries["baseline"][identity])
        candidate = summarize_entry(entries["candidate"][identity])
        limits = {**common, **thresholds["requirements"][identity]}
        for limit_name, metric_name in STATIC_FIELDS.items():
            require(
                candidate[metric_name] <= limits[limit_name],
                f"{identity} exceeds {limit_name}",
            )
        for limit_name, metric_name in (
            ("native_wall_ratio_max", "native_wall_ms_median"),
            ("compile_wall_ratio_max", "compile_wall_ms_median"),
            ("compile_peak_rss_ratio_max", "compile_peak_rss_kib_median"),
        ):
            require(
                candidate[metric_name] / baseline[metric_name] <= limits[limit_name],
                f"{identity} exceeds {limit_name}",
            )
        allocation = candidate["allocation"]
        require(allocation, f"{identity} lacks allocation accounting")
        require(
            allocation["register-resident values"] == allocation["selected values"],
            f"{identity} lost register residency",
        )
        require(
            metric_total(
                entries["candidate"][identity],
                "placement and checking",
                "object address homes",
            )
            == limits["general_home_storage_max"],
            f"{identity} retained general home storage",
        )
        require(
            not any(
                observation["phase"] == "register allocation"
                for observation in entries["baseline"][identity]["backend_observations"]
            ),
            f"{identity} baseline unexpectedly used allocation",
        )


def verify_bundle(directory: Path) -> dict:
    index = read_json(directory / "index.json")
    require(
        index.get("schema") == 1
        and index.get("kind") == "register-allocation-ra09-evidence",
        "unsupported evidence index",
    )
    require(set(index["files"]) == FILES, "evidence files are missing or unexpected")
    for name, digest in index["files"].items():
        require(
            sha256_bytes((directory / name).read_bytes()) == digest,
            f"hash mismatch: {name}",
        )

    manifest = read_json(directory / "manifest.json")
    require(
        tuple(workload["id"] for workload in manifest["workloads"]) == WORKLOADS,
        "pilot workload inventory changed",
    )
    require(set(manifest.get("coverage", {})) == COVERAGE, "pilot coverage changed")
    covered = {
        witness
        for witnesses in manifest["coverage"].values()
        for witness in witnesses
        if witness in WORKLOADS
    }
    require(covered == set(WORKLOADS), "a measured pilot workload is not in coverage")

    first = read_json(directory / "pair-1.json.gz")
    second = read_json(directory / "pair-2.json.gz")
    require(
        first["qualification"] == second["qualification"] == "full",
        "captures are not qualifying",
    )
    require(
        {first["provenance"]["order_start"], second["provenance"]["order_start"]}
        == {0, 1},
        "captures do not reverse starting order",
    )
    comparison = compare_runs(first, second)
    stored_comparison = read_json(directory / "comparison.json")
    replayed_comparison = {
        key: value for key, value in stored_comparison.items() if key != "captures"
    }
    require(comparison == replayed_comparison, "stored comparison does not replay")
    require(comparison["issues"] == [], "comparison contains compatibility issues")

    expected = {
        workload["id"]: {
            "status": workload["expected"]["status"],
            "stdout_sha256": hashlib.sha256(
                workload["expected"]["stdout"].encode()
            ).hexdigest(),
            "stderr_sha256": hashlib.sha256(
                workload["expected"]["stderr"].encode()
            ).hexdigest(),
        }
        for workload in manifest["workloads"]
    }
    indexes = []
    for report in (first, second):
        entries = {
            role: {entry["id"]: entry for entry in variant["workloads"]}
            for role, variant in report["variants"].items()
        }
        require(
            all(set(role_entries) == set(WORKLOADS) for role_entries in entries.values()),
            "capture workload inventory changed",
        )
        for identity in WORKLOADS:
            baseline, candidate = (
                entries[role][identity] for role in ("baseline", "candidate")
            )
            require(
                baseline["native_semantics"]
                == candidate["native_semantics"]
                == expected[identity],
                f"{identity} semantic result changed",
            )
            require(
                stable_frontend_and_selection(baseline)
                == stable_frontend_and_selection(candidate),
                f"{identity} final low-level inputs differ between policies",
            )
        verify_thresholds(report, read_json(directory / "thresholds.json"))
        indexes.append(entries)

    for role in ("baseline", "candidate"):
        for identity in WORKLOADS:
            left, right = indexes[0][role][identity], indexes[1][role][identity]
            for field in (
                "assembly_sha256",
                "executable_sha256",
                "backend_observations",
                "native_semantics",
            ):
                require(
                    left[field] == right[field],
                    f"{identity}/{role} nondeterministic {field}",
                )

    checkpoint = read_json(directory / "checkpoint.json")
    require(
        checkpoint["decision"] == "proceed-to-ra10"
        and not checkpoint["tuning"]["justified_before_ra10"],
        "checkpoint decision changed",
    )
    require(
        checkpoint["captures"] == [summarize_capture(first), summarize_capture(second)],
        "checkpoint summary does not reproduce",
    )

    thresholds = read_json(directory / "thresholds.json")
    require(
        thresholds["decision"] == "proceed-to-ra10"
        and thresholds["applies_to"] == "RA11",
        "threshold decision or owner changed",
    )
    scalar = thresholds["am07_floor_proof"]["native/scalar-calls-omitted"]
    limits = thresholds["requirements"]["native/scalar-calls-omitted"]
    for limit_name, metric_name in STATIC_FIELDS.items():
        require(
            limits[limit_name] < scalar["half_gap_ceilings"][metric_name],
            f"scalar {limit_name} does not strengthen the half-gap floor",
        )
    u64 = thresholds["am07_floor_proof"]["native/range-u64-while"]["legacy"]
    u64_limits = thresholds["requirements"]["native/range-u64-while"]
    for limit_name, metric_name in STATIC_FIELDS.items():
        require(
            u64_limits[limit_name] <= u64[metric_name],
            f"u64 {limit_name} weakens legacy non-regression",
        )

    build = read_json(directory / "build-record.json")
    require(
        build["source_identity"]["candidate_patch_sha256"]
        == sha256_bytes((directory / "candidate.patch").read_bytes()),
        "candidate patch attestation changed",
    )
    require(
        build["manifest_sha256"] == sha256_bytes((directory / "manifest.json").read_bytes()),
        "manifest attestation changed",
    )
    source = REPOSITORY / "tests/benchmarks/register_allocation/representative_pilot.ska"
    require(
        build["representative_source_sha256"] == sha256_bytes(source.read_bytes()),
        "representative source changed",
    )
    for role in ("baseline", "candidate"):
        retained = first["variants"][role]["compiler"]
        require(
            retained["executable_sha256"] == build[role]["sha256"],
            f"{role} binary attestation changed",
        )
    return checkpoint


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    try:
        checkpoint = verify_bundle(args.directory)
    except (OSError, ValueError, KeyError, TypeError, MeasurementFailure) as error:
        parser.exit(1, f"register-allocation evidence verification failed: {error}\n")
    print(f"register-allocation evidence verified; decision: {checkpoint['decision']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

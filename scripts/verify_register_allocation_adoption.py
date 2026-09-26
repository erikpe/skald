#!/usr/bin/env python3
"""Verify retained RA11 register-allocation adoption evidence and decision."""

from __future__ import annotations

import argparse
import hashlib
import statistics
from pathlib import Path

from cleanup_measurements.comparison import compare_runs
from measurement_support import MeasurementFailure, REPOSITORY, sha256_bytes
from verify_low_level_baseline import read_json, verify_events
from verify_register_allocation_pilot import (
    metric_total,
    stable_frontend_and_selection,
    verify_thresholds,
)

FILES = {
    "README.md",
    "build-record.json",
    "comparison.json",
    "decision.json",
    "manifest.json",
    "measurement-harness.patch",
    "pair-1.json.gz",
    "pair-2.json.gz",
    "thresholds.json",
}
WORKLOADS = (
    "compile/small-source",
    "compile/many-modules-large-cfg",
    "compile/many-generic-applications",
    "compile/nested-ownership",
    "native/generic-vector-growth",
    "native/range-u8-range",
    "native/range-u8-while",
    "native/range-u64-range",
    "native/range-u64-while",
    "native/range-i64-range",
    "native/range-i64-while",
    "native/runtime-trace-call-recursion-enabled",
    "native/runtime-trace-call-recursion-omitted",
    "native/runtime-trace-tight-loop-enabled",
    "native/runtime-trace-tight-loop-omitted",
    "native/runtime-trace-allocation-enabled",
    "native/runtime-trace-allocation-omitted",
    "native/runtime-trace-representative-golden-enabled",
    "native/runtime-trace-representative-golden-omitted",
    "native/scalar-calls-enabled",
    "native/scalar-calls-omitted",
    "native/register-allocation-pilot",
)
STRUCTURAL_FIELDS = ("instructions", "moves", "frame_traffic", "maximum_frame_bytes")


def require(condition: bool, message: str) -> None:
    if not condition:
        raise MeasurementFailure(message)


def allocation_metrics(entry: dict) -> dict[str, int]:
    metrics: dict[str, int] = {}
    for observation in entry["backend_observations"]:
        if observation["phase"] != "register allocation":
            continue
        for metric in observation["metrics"]:
            metrics[metric["name"]] = metrics.get(metric["name"], 0) + metric["value"]
    return metrics


def summarize_entry(entry: dict) -> dict:
    frames = entry["frames"]
    require(frames.get("status") == "supported", "unsupported frame evidence")
    functions = frames["functions"]
    require(
        functions and all(item["status"] == "supported" for item in functions.values()),
        "unsupported callable frame evidence",
    )
    native_samples = entry["native_samples_ms"]
    return {
        "assembly_sha256": entry["assembly_sha256"],
        "executable_sha256": entry.get("executable_sha256"),
        "native_semantics": entry["native_semantics"],
        "instructions": entry["emission"]["instructions"],
        "moves": entry["emission"]["moves"],
        "frame_traffic": sum(item["static_frame_accesses"] for item in functions.values()),
        "maximum_frame_bytes": max(item["max_stack_bytes"] for item in functions.values()),
        "native_text_bytes": (
            entry["native_text"]["bytes"] if entry["native_text"] is not None else None
        ),
        "compile_wall_ms_median": statistics.median(
            sample["wall_ms"] for sample in entry["compile_samples"]
        ),
        "compile_peak_rss_kib_median": statistics.median(
            sample["peak_rss_kib"] for sample in entry["compile_samples"]
        ),
        "native_wall_ms_median": (
            statistics.median(native_samples) if native_samples else None
        ),
        "allocation": allocation_metrics(entry),
    }


def stack_classification(entry: dict) -> dict[str, int]:
    allocation = allocation_metrics(entry)
    storage = metric_total(entry, "placement and checking", "storage locations")
    homes = metric_total(entry, "placement and checking", "object address homes")
    preserved = allocation["preserved resources"]
    return {
        "general_homes": homes,
        "physical_spill_slots": allocation["spill slots"],
        "physical_spill_bytes": allocation["spill bytes"],
        "callee_preservation_slots": preserved,
        "transfer_scratch_slots": storage - homes - preserved,
    }


def summarize_capture(report: dict) -> dict:
    indexes = {
        role: {entry["id"]: entry for entry in variant["workloads"]}
        for role, variant in report["variants"].items()
    }
    return {
        "run_id": report["run_id"],
        "order_start": report["provenance"]["order_start"],
        "workloads": {
            identity: {
                "baseline": summarize_entry(indexes["baseline"][identity]),
                "candidate": summarize_entry(indexes["candidate"][identity]),
                "stack": stack_classification(indexes["candidate"][identity]),
            }
            for identity in WORKLOADS
        },
    }


def summarize_thresholds(captures: list[dict], thresholds_digest: str) -> dict:
    compile_ratios = []
    rss_ratios = []
    native_ratios = []
    structural_regressions = []
    for capture in captures:
        for identity, workload in capture["workloads"].items():
            baseline = workload["baseline"]
            candidate = workload["candidate"]
            compile_ratios.append(
                candidate["compile_wall_ms_median"] / baseline["compile_wall_ms_median"]
            )
            rss_ratios.append(
                candidate["compile_peak_rss_kib_median"]
                / baseline["compile_peak_rss_kib_median"]
            )
            if baseline["native_wall_ms_median"] is not None:
                native_ratios.append(
                    candidate["native_wall_ms_median"]
                    / baseline["native_wall_ms_median"]
                )
            for field in STRUCTURAL_FIELDS:
                if candidate[field] > baseline[field]:
                    structural_regressions.append(
                        {"workload": identity, "metric": field}
                    )
            if (
                baseline["native_text_bytes"] is not None
                and candidate["native_text_bytes"] > baseline["native_text_bytes"]
            ):
                structural_regressions.append(
                    {"workload": identity, "metric": "native_text_bytes"}
                )
    return {
        "source": "../register_allocation_ra09_192d768d/thresholds.json",
        "immutable_copy_sha256": thresholds_digest,
        "all_pass": not structural_regressions,
        "maximum_compile_wall_ratio": max(compile_ratios),
        "maximum_compile_peak_rss_ratio": max(rss_ratios),
        "maximum_native_wall_ratio": max(native_ratios),
        "structural_regressions": structural_regressions,
    }


def summarize_stack(capture: dict) -> dict[str, int]:
    fields = next(iter(capture["workloads"].values()))["stack"].keys()
    return {
        field: sum(workload["stack"][field] for workload in capture["workloads"].values())
        for field in fields
    }


def expected_semantics(manifest: dict) -> dict[str, dict]:
    expected = {}
    for workload in manifest["workloads"]:
        observation = workload["expected"]
        if "stdout_file" in observation:
            stdout = (REPOSITORY / observation["stdout_file"]).read_bytes()
        else:
            stdout = observation["stdout"].encode()
        expected[workload["id"]] = {
            "status": observation["status"],
            "stdout_sha256": hashlib.sha256(stdout).hexdigest(),
            "stderr_sha256": hashlib.sha256(observation["stderr"].encode()).hexdigest(),
        }
    return expected


def verify_report(
    report: dict,
    manifest: dict,
    thresholds: dict,
    build: dict,
) -> None:
    require(report["qualification"] == "full", "capture is not qualifying")
    verify_events(report)
    require(tuple(report["variants"]) == ("baseline", "candidate"), "capture roles changed")
    indexes = {
        role: {entry["id"]: entry for entry in variant["workloads"]}
        for role, variant in report["variants"].items()
    }
    require(
        all(tuple(entries) == WORKLOADS for entries in indexes.values()),
        "capture workload inventory changed",
    )
    expected = expected_semantics(manifest)
    common = thresholds["requirements"]["all"]

    for role, record in build["compilers"].items():
        identity = report["variants"][role]["compiler"]
        require(identity["revision"] == build["revision"], f"{role} revision changed")
        require(identity["dirty"] is False, f"{role} binary is not from a committed endpoint")
        require(
            identity["executable_sha256"] == record["sha256"],
            f"{role} compiler hash changed",
        )
        require(identity["build_flags"] == record["build_flags"], f"{role} flags changed")

    for identity in WORKLOADS:
        baseline = indexes["baseline"][identity]
        candidate = indexes["candidate"][identity]
        baseline_summary = summarize_entry(baseline)
        candidate_summary = summarize_entry(candidate)

        require(
            stable_frontend_and_selection(baseline)
            == stable_frontend_and_selection(candidate),
            f"{identity} low-level inputs differ between placement policies",
        )
        require(
            not allocation_metrics(baseline),
            f"{identity} baseline unexpectedly reports allocation",
        )
        allocation = allocation_metrics(candidate)
        require(allocation, f"{identity} candidate lacks allocation evidence")
        require(
            allocation["register-resident values"] == allocation["selected values"],
            f"{identity} lost selected-value register residency",
        )
        stack = stack_classification(candidate)
        require(stack["general_homes"] == 0, f"{identity} retained general homes")
        require(
            stack["transfer_scratch_slots"] == 0,
            f"{identity} retained unclassified placement storage",
        )

        compile_ratio = (
            candidate_summary["compile_wall_ms_median"]
            / baseline_summary["compile_wall_ms_median"]
        )
        rss_ratio = (
            candidate_summary["compile_peak_rss_kib_median"]
            / baseline_summary["compile_peak_rss_kib_median"]
        )
        require(
            compile_ratio <= common["compile_wall_ratio_max"],
            f"{identity} exceeds the frozen compile-time ratio",
        )
        require(
            rss_ratio <= common["compile_peak_rss_ratio_max"],
            f"{identity} exceeds the frozen RSS ratio",
        )
        for field in STRUCTURAL_FIELDS:
            require(
                candidate_summary[field] <= baseline_summary[field],
                f"{identity} regressed {field}",
            )
        if baseline_summary["native_text_bytes"] is not None:
            require(
                candidate_summary["native_text_bytes"]
                <= baseline_summary["native_text_bytes"],
                f"{identity} regressed native text",
            )
            require(
                candidate["native_semantics"]
                == baseline["native_semantics"]
                == expected[identity],
                f"{identity} native semantics changed",
            )

    verify_thresholds(report, thresholds)


def verify_bundle(directory: Path) -> dict:
    index = read_json(directory / "index.json")
    require(
        index.get("schema") == 1
        and index.get("kind") == "register-allocation-ra11-evidence",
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
        "adoption workload inventory changed",
    )
    thresholds = read_json(directory / "thresholds.json")
    frozen_thresholds = (
        REPOSITORY
        / "tests/measurements/low_level_compiler/register_allocation_ra09_192d768d"
        / "thresholds.json"
    )
    require(
        sha256_bytes((directory / "thresholds.json").read_bytes())
        == sha256_bytes(frozen_thresholds.read_bytes()),
        "RA11 thresholds differ from the frozen RA09 thresholds",
    )
    build = read_json(directory / "build-record.json")
    require(
        build["manifest_sha256"] == sha256_bytes((directory / "manifest.json").read_bytes()),
        "manifest attestation changed",
    )
    require(
        build["thresholds_sha256"]
        == sha256_bytes((directory / "thresholds.json").read_bytes()),
        "threshold attestation changed",
    )
    require(
        build["measurement_harness_patch_sha256"]
        == sha256_bytes((directory / "measurement-harness.patch").read_bytes()),
        "measurement harness patch attestation changed",
    )

    first = read_json(directory / "pair-1.json.gz")
    second = read_json(directory / "pair-2.json.gz")
    require(
        {first["provenance"]["order_start"], second["provenance"]["order_start"]}
        == {0, 1},
        "captures do not reverse starting order",
    )
    comparison = compare_runs(first, second)
    stored = read_json(directory / "comparison.json")
    require(
        comparison == {key: value for key, value in stored.items() if key != "captures"},
        "stored comparison does not replay",
    )
    require(comparison["issues"] == [], "comparison contains compatibility issues")

    for report in (first, second):
        verify_report(report, manifest, thresholds, build)

    first_indexes = {
        role: {entry["id"]: entry for entry in variant["workloads"]}
        for role, variant in first["variants"].items()
    }
    second_indexes = {
        role: {entry["id"]: entry for entry in variant["workloads"]}
        for role, variant in second["variants"].items()
    }
    for role in ("baseline", "candidate"):
        require(
            first["variants"][role]["schedule"] == second["variants"][role]["schedule"],
            f"{role} schedule changed between captures",
        )
        for identity in WORKLOADS:
            left = first_indexes[role][identity]
            right = second_indexes[role][identity]
            for field in (
                "assembly_sha256",
                "executable_sha256",
                "backend_observations",
                "observations",
                "native_semantics",
                "emission",
                "frames",
            ):
                require(
                    left.get(field) == right.get(field),
                    f"{identity}/{role} nondeterministic {field}",
                )

    decision = read_json(directory / "decision.json")
    require(
        decision.get("schema") == 1
        and decision.get("kind") == "register-allocation-ra11-decision",
        "unsupported RA11 decision",
    )
    require(decision["decision"] == "go", "RA11 decision is not go")
    require(
        decision["compiler_revision"] == build["revision"],
        "decision compiler revision changed",
    )
    captures = [summarize_capture(first), summarize_capture(second)]
    require(
        decision["captures"] == captures,
        "decision capture summary does not reproduce",
    )
    require(
        decision["comparison"]["issues"] == []
        and decision["comparison"]["generic_outcome"] == comparison["outcome"],
        "decision comparison classification changed",
    )
    require(
        decision["thresholds"]
        == summarize_thresholds(
            captures,
            sha256_bytes((directory / "thresholds.json").read_bytes()),
        ),
        "decision threshold summary does not reproduce",
    )
    require(
        decision["stack_totals"] == [summarize_stack(capture) for capture in captures],
        "decision stack totals do not reproduce",
    )
    require(
        decision["stack_classification"]
        == {
            "general_value_homes": 0,
            "physical_spills": "typed allocator spill slots",
            "other_storage": "callee-save and fixed-copy preservation only",
        },
        "stack classification changed",
    )
    require(
        set(decision["attribution"])
        == {
            "structural_results",
            "native_time",
            "compile_time",
            "peak_rss",
            "remaining_stack",
            "allocator_edits",
        },
        "material-cost attribution is incomplete",
    )
    require(
        decision["authorization"]
        == "RA12 may apply the go branch and make checked allocation production.",
        "decision authorization changed",
    )
    return decision


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    try:
        decision = verify_bundle(args.directory)
    except (OSError, ValueError, KeyError, TypeError, MeasurementFailure) as error:
        parser.exit(1, f"register-allocation adoption verification failed: {error}\n")
    print(f"register-allocation adoption evidence verified; decision: {decision['decision']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

from __future__ import annotations

import gzip
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from cleanup_measurements.comparison import compare_runs
from measurement_support import MeasurementFailure, sha256_bytes
from verify_low_level_baseline import read_json, verify_bundle
from verify_address_mode_formation import verify_bundle as verify_address_mode_bundle
from verify_register_allocation_pilot import verify_bundle as verify_allocation_bundle
from verify_register_allocation_adoption import verify_bundle as verify_adoption_bundle


EVIDENCE = Path(__file__).resolve().parents[2] / "tests/measurements/low_level_compiler/pre_migration_9e3cebb1"
ADOPTION_NO_GO = Path(__file__).resolve().parents[2] / "tests/measurements/low_level_compiler/adoption_ad06_no_go_ab1b6f41"
ADOPTION_GO = Path(__file__).resolve().parents[2] / "tests/measurements/low_level_compiler/adoption_ad06r_go_7c837d6e"
ADDRESS_MODE = Path(__file__).resolve().parents[2] / "tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6"
REGISTER_ALLOCATION = Path(__file__).resolve().parents[2] / "tests/measurements/low_level_compiler/register_allocation_ra09_192d768d"
REGISTER_ALLOCATION_ADOPTION = Path(__file__).resolve().parents[2] / "tests/measurements/low_level_compiler/register_allocation_ra11_87351860"


class RetainedBaselineTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.bundle = Path(self.temporary.name) / "evidence"
        shutil.copytree(EVIDENCE, self.bundle)

    def edit(self, name, change, *, restamp=True):
        path = self.bundle / name
        value = read_json(path)
        change(value)
        contents = (json.dumps(value) + "\n").encode()
        path.write_bytes(gzip.compress(contents, mtime=0) if path.suffix == ".gz" else contents)
        if restamp:
            index_path = self.bundle / "index.json"
            index = json.loads(index_path.read_text())
            index["files"][name] = sha256_bytes(path.read_bytes())
            index_path.write_text(json.dumps(index) + "\n")

    def test_retained_full_corpus_replays_without_measuring(self):
        result = verify_bundle(self.bundle)
        self.assertEqual(len(result["workloads"]), 21)
        self.assertEqual(result["outcome"], "inconclusive")
        self.assertEqual(result["issues"], [])

    def replay_comparison(self):
        result = compare_runs(read_json(self.bundle / "first.json.gz"),
                              read_json(self.bundle / "second.json.gz"))
        self.edit("comparison.json", lambda comparison: comparison.update(result))

    def candidate(self, report):
        return report["variants"]["candidate"]["workloads"][0]

    def test_unsupported_metrics_cannot_be_accepted_as_noisy_timing(self):
        self.edit("first.json.gz", lambda report: self.candidate(report)["frames"].update(status="unsupported"))
        self.replay_comparison()
        with self.assertRaisesRegex(MeasurementFailure, "missing/unsupported per-callable"):
            verify_bundle(self.bundle)

    def test_missing_raw_samples_cannot_be_accepted_as_noisy_timing(self):
        self.edit("first.json.gz", lambda report: self.candidate(report).update(compile_samples=[]))
        self.replay_comparison()
        with self.assertRaisesRegex(MeasurementFailure, "missing/invalid raw baseline"):
            verify_bundle(self.bundle)

    def test_corrupted_bytes_and_missing_files_are_rejected(self):
        self.edit("first.json.gz", lambda report: report.update(run_id="corrupted"), restamp=False)
        with self.assertRaisesRegex(MeasurementFailure, "hash mismatch: first.json.gz"):
            verify_bundle(self.bundle)
        (self.bundle / "first.json.gz").unlink()
        with self.assertRaises(OSError):
            verify_bundle(self.bundle)

    def test_comparison_must_reproduce_from_raw_samples(self):
        self.edit("comparison.json", lambda result: result.update(issues=["invented result"]))
        with self.assertRaisesRegex(MeasurementFailure, "does not reproduce"):
            verify_bundle(self.bundle)

    def test_raw_execution_log_cannot_lose_a_warmup(self):
        self.edit("first.json.gz", lambda report: report["events"].pop(0))
        with self.assertRaisesRegex(MeasurementFailure, "order/counts"):
            verify_bundle(self.bundle)

    def test_raw_rows_must_match_the_execution_log(self):
        self.edit("first.json.gz", lambda report: report["events"][2].update(wall_ms=123456))
        with self.assertRaisesRegex(MeasurementFailure, "rows differ from raw events"):
            verify_bundle(self.bundle)

    def test_build_attestation_must_match_clean_equivalent_baselines(self):
        self.edit("build-record.json", lambda build: build.update(dirty=True))
        with self.assertRaisesRegex(MeasurementFailure, "clean-state"):
            verify_bundle(self.bundle)

    def test_untimed_observations_must_match_report(self):
        self.edit("observations.json.gz", lambda observations: observations[0].update(trace_stderr=""))
        with self.assertRaisesRegex(MeasurementFailure, "untimed observations"):
            verify_bundle(self.bundle)

    def test_retained_native_output_must_match_semantic_digest(self):
        self.edit("observations.json.gz", lambda observations: next(
            o for o in observations if o["native_stdout"] is not None).update(native_stdout="corrupted"))
        with self.assertRaisesRegex(MeasurementFailure, "native output differs"):
            verify_bundle(self.bundle)


class RetainedAdoptionNoGoTests(unittest.TestCase):
    def test_bundle_hashes_and_decision_inputs_are_self_consistent(self):
        index = json.loads((ADOPTION_NO_GO / "index.json").read_text())
        self.assertEqual(index["kind"], "low-level-adoption-no-go-evidence")
        for name, expected in index["files"].items():
            self.assertEqual(sha256_bytes((ADOPTION_NO_GO / name).read_bytes()), expected)

        build = json.loads((ADOPTION_NO_GO / "build-record.json").read_text())
        self.assertEqual(
            build["candidate"]["patch_sha256"],
            index["files"]["candidate-corrections.patch"],
        )
        self.assertEqual(build["manifest_sha256"], index["files"]["manifest.json"])

        preflight = json.loads((ADOPTION_NO_GO / "preflight.json").read_text())
        self.assertEqual(preflight["decision"], "no-go")
        self.assertEqual(preflight["candidate"]["status"], 124)
        self.assertGreater(preflight["lower_bound"]["elapsed_ratio"], 300)
        self.assertGreater(preflight["lower_bound"]["peak_rss_ratio"], 30)

        handoff = json.loads((ADOPTION_NO_GO / "ad06c-corrective-handoff.json").read_text())
        self.assertEqual(handoff["decision"], "corrective-preflight-pass")
        self.assertEqual(handoff["candidate"]["status"], 0)
        self.assertLess(handoff["candidate"]["elapsed_seconds"], 120)
        self.assertTrue(handoff["correction"]["strict_replay_preserved"])
        self.assertFalse(handoff["temporary_phase_probe"]["included_in_repository"])

        smoke = read_json(ADOPTION_NO_GO / "corrected-smoke.json.gz")
        self.assertEqual(smoke["qualification"], "smoke")
        self.assertEqual(smoke["compatibility"]["manifest_sha256"], build["manifest_sha256"])


class RetainedAdoptionGoTests(unittest.TestCase):
    def reports(self, first="first.json.gz", second="second.json.gz"):
        return read_json(ADOPTION_GO / first), read_json(ADOPTION_GO / second)

    def test_bundle_hashes_and_build_inputs_are_self_consistent(self):
        index = read_json(ADOPTION_GO / "index.json")
        self.assertEqual(index["kind"], "low-level-adoption-go-evidence")
        for name, expected in index["files"].items():
            self.assertEqual(sha256_bytes((ADOPTION_GO / name).read_bytes()), expected)

        build = read_json(ADOPTION_GO / "build-record.json")
        self.assertEqual(build["candidate"]["patch_sha256"], index["files"]["candidate.patch"])
        self.assertEqual(build["manifest_sha256"], index["files"]["manifest.json"])

    def test_full_pairs_are_independent_compatible_and_replay_exactly(self):
        first, second = self.reports()
        self.assertEqual(first["qualification"], "full")
        self.assertEqual(second["qualification"], "full")
        self.assertNotEqual(first["run_id"], second["run_id"])
        self.assertEqual([first["provenance"]["order_start"], second["provenance"]["order_start"]], [0, 1])
        for report in (first, second):
            configuration = report["compatibility"]["configuration"]
            self.assertEqual(configuration["compile_repeats"], 15)
            self.assertEqual(configuration["native_repeats"], 31)
            self.assertEqual(configuration["compile_warmups"], 1)
            self.assertEqual(configuration["native_warmups"], 1)
            self.assertEqual(len(report["variants"]["baseline"]["workloads"]), 21)
            self.assertEqual(len(report["variants"]["candidate"]["workloads"]), 21)

        comparison = compare_runs(first, second)
        retained = read_json(ADOPTION_GO / "comparison.json")
        self.assertEqual(comparison, {key: value for key, value in retained.items()
                                      if key != "captures"})
        self.assertEqual(comparison["outcome"], "review-required")
        self.assertEqual(comparison["issues"], [])

    def test_supplement_resolves_the_only_noisy_native_metric(self):
        first, second = self.reports("resolution-first.json.gz", "resolution-second.json.gz")
        comparison = compare_runs(first, second)
        retained = read_json(ADOPTION_GO / "resolution-comparison.json")
        self.assertEqual(comparison, {key: value for key, value in retained.items()
                                      if key != "captures"})
        workload = comparison["workloads"][0]
        self.assertEqual(workload["id"], "native/runtime-trace-representative-golden-enabled")
        self.assertEqual(workload["metrics"]["native_wall_ms"]["outcome"], "within-review-limits")

    def test_decision_reviews_every_regression_and_frame_growth(self):
        decision = read_json(ADOPTION_GO / "decision.json")
        self.assertEqual(decision["decision"], "go-with-explicit-transitional-tradeoffs")
        self.assertEqual(decision["full_comparison_outcome"], "review-required")
        self.assertEqual(decision["comparison_issues"], [])
        self.assertTrue(decision["reviewed_regressions"])
        self.assertTrue(decision["accepted_tradeoffs"])

        review = read_json(ADOPTION_GO / "frame-review.json")
        self.assertEqual(review["decision"]["outcome"], "reviewed-growth-accepted")
        self.assertEqual(review["decision"]["frame_limit_failures"], 0)
        self.assertGreater(review["decision"]["maximum_candidate_frame_bytes"],
                           review["decision"]["maximum_legacy_frame_bytes"])
        for capture in review["captures"]:
            for workload in capture["workloads"]:
                for role in workload["roles"].values():
                    self.assertTrue(role["all_functions_supported"])


class RetainedAddressModeFormationTests(unittest.TestCase):
    def test_bundle_replays_and_selects_allocation(self):
        result = verify_address_mode_bundle(ADDRESS_MODE)
        self.assertEqual(result["outcome"], "review-required")
        self.assertEqual(
            result["issues"],
            ["smoke/subset captures cannot qualify foundation adoption"],
        )
        checkpoint = read_json(ADDRESS_MODE / "checkpoint.json")
        self.assertEqual(checkpoint["decision"], "proceed-to-la06")
        self.assertEqual(
            checkpoint["candidate_accounting"]["native/range-u64-while"]["formed"], 13
        )
        self.assertEqual(
            checkpoint["candidate_accounting"]["native/scalar-calls-omitted"]["formed"], 1072
        )

    def test_bundle_hashes_reject_corruption(self):
        with tempfile.TemporaryDirectory() as temporary:
            bundle = Path(temporary) / "evidence"
            shutil.copytree(ADDRESS_MODE, bundle)
            with (bundle / "checkpoint.json").open("a") as output:
                output.write("corrupted")
            with self.assertRaisesRegex(MeasurementFailure, "hash mismatch: checkpoint.json"):
                verify_address_mode_bundle(bundle)


class RetainedRegisterAllocationPilotTests(unittest.TestCase):
    def test_bundle_replays_and_freezes_ra11_thresholds(self):
        checkpoint = verify_allocation_bundle(REGISTER_ALLOCATION)
        self.assertEqual(checkpoint["decision"], "proceed-to-ra10")
        self.assertFalse(checkpoint["tuning"]["justified_before_ra10"])
        for capture in checkpoint["captures"]:
            scalar = capture["workloads"]["native/scalar-calls-omitted"]
            self.assertLess(scalar["candidate"]["instructions"], scalar["baseline"]["instructions"])
            self.assertLess(scalar["candidate"]["maximum_frame_bytes"],
                            scalar["baseline"]["maximum_frame_bytes"])

    def test_bundle_hashes_reject_threshold_corruption(self):
        with tempfile.TemporaryDirectory() as temporary:
            bundle = Path(temporary) / "evidence"
            shutil.copytree(REGISTER_ALLOCATION, bundle)
            thresholds = read_json(bundle / "thresholds.json")
            thresholds["requirements"]["native/scalar-calls-omitted"]["instructions_max"] += 1
            (bundle / "thresholds.json").write_text(json.dumps(thresholds) + "\n")
            with self.assertRaisesRegex(MeasurementFailure, "hash mismatch: thresholds.json"):
                verify_allocation_bundle(bundle)


class RetainedRegisterAllocationAdoptionTests(unittest.TestCase):
    def test_bundle_replays_and_authorizes_cutover(self):
        decision = verify_adoption_bundle(REGISTER_ALLOCATION_ADOPTION)
        self.assertEqual(decision["decision"], "go")
        self.assertEqual(decision["thresholds"]["structural_regressions"], [])
        self.assertLessEqual(decision["thresholds"]["maximum_compile_wall_ratio"], 1.15)
        self.assertTrue(all(
            capture["general_homes"] == 0
            and capture["transfer_scratch_slots"] == 0
            for capture in decision["stack_totals"]
        ))

    def test_bundle_hashes_reject_decision_corruption(self):
        with tempfile.TemporaryDirectory() as temporary:
            bundle = Path(temporary) / "evidence"
            shutil.copytree(REGISTER_ALLOCATION_ADOPTION, bundle)
            decision = read_json(bundle / "decision.json")
            decision["decision"] = "no-go"
            (bundle / "decision.json").write_text(json.dumps(decision) + "\n")
            with self.assertRaisesRegex(MeasurementFailure, "hash mismatch: decision.json"):
                verify_adoption_bundle(bundle)

    def test_bundle_recomputes_the_threshold_summary(self):
        with tempfile.TemporaryDirectory() as temporary:
            bundle = Path(temporary) / "evidence"
            shutil.copytree(REGISTER_ALLOCATION_ADOPTION, bundle)
            decision_path = bundle / "decision.json"
            decision = read_json(decision_path)
            decision["thresholds"]["maximum_compile_wall_ratio"] = 0
            decision_path.write_text(json.dumps(decision) + "\n")

            index_path = bundle / "index.json"
            index = read_json(index_path)
            index["files"]["decision.json"] = sha256_bytes(decision_path.read_bytes())
            index_path.write_text(json.dumps(index) + "\n")

            with self.assertRaisesRegex(
                MeasurementFailure,
                "decision threshold summary does not reproduce",
            ):
                verify_adoption_bundle(bundle)


if __name__ == "__main__":
    unittest.main()

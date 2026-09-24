from __future__ import annotations

import sys
import unittest
from pathlib import Path


SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

from cleanup_measurements.observations import (  # noqa: E402
    parse_analysis_usage,
    parse_pass_occurrences,
    parse_phase_metrics,
)
from measurement_support import MeasurementFailure  # noqa: E402


class CleanupBaselineTests(unittest.TestCase):
    def test_analysis_usage_is_attached_to_the_exact_schedule_occurrence(self) -> None:
        stderr = b"\n".join(
            [
                b"skac: trace: proof-rich MIR pass `fold` (pass identity 2, schedule position 3, occurrence 1) unchanged in 0.100 ms",
                b"skac: trace stats: processed callables: 2",
                b"skac: trace analysis: local-constants: requests 2, computations 2, hits 0, repeated snapshot requests 1, results before 0, inserted 0, discarded 0",
            ]
        )

        self.assertEqual(
            parse_pass_occurrences(stderr),
            [
                {
                    "position": 3,
                    "pass": "fold",
                    "stage": "proof-rich",
                    "occurrence": 1,
                    "outcome": "unchanged",
                }
            ],
        )
        self.assertEqual(
            parse_analysis_usage(stderr),
            [
                {
                    "position": 3,
                    "pass": "fold",
                    "stage": "proof-rich",
                    "occurrence": 1,
                    "outcome": "unchanged",
                    "analysis": "local-constants",
                    "requests": 2,
                    "computations": 2,
                    "hits": 0,
                    "repeated_snapshot_requests": 1,
                    "distinct_callable_snapshot_keys": 1,
                    "results_before": 0,
                    "results_inserted": 0,
                    "results_discarded": 0,
                }
            ],
        )

    def test_orphaned_analysis_usage_is_rejected(self) -> None:
        with self.assertRaisesRegex(MeasurementFailure, "preceded"):
            parse_analysis_usage(
                b"skac: trace analysis: local-constants: requests 1, computations 1, hits 0, repeated snapshot requests 0, results before 0, inserted 0, discarded 0"
            )

    def test_phase_metrics_preserve_repeated_phase_occurrences_without_timings(self) -> None:
        stderr = b"\n".join(
            [
                b"skac: phase: instruction selection and closure completed in 0.100 ms",
                b"skac: stats: values: 8",
                b"skac: stats: frame bytes: 16 bytes",
                b"skac: phase: placement and checking started",
                b"skac: phase: instruction selection and closure completed in 2.500 ms",
                b"skac: stats: values: 3",
            ]
        )
        self.assertEqual(
            parse_phase_metrics(stderr),
            [
                {
                    "phase": "instruction selection and closure",
                    "occurrence": 0,
                    "outcome": "completed",
                    "metrics": [
                        {"name": "values", "value": 8},
                        {"name": "frame bytes", "value": 16},
                    ],
                },
                {
                    "phase": "instruction selection and closure",
                    "occurrence": 1,
                    "outcome": "completed",
                    "metrics": [{"name": "values", "value": 3}],
                },
            ],
        )

    def test_orphaned_phase_metric_is_rejected(self) -> None:
        with self.assertRaisesRegex(MeasurementFailure, "preceded"):
            parse_phase_metrics(b"skac: stats: values: 1")


if __name__ == "__main__":
    unittest.main()

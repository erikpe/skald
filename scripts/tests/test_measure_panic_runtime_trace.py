from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path


sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from measure_panic_runtime_trace import analyze_assembly, runtime_metrics  # noqa: E402


class PanicRuntimeTraceMeasurementTests(unittest.TestCase):
    def analyze(self, assembly: str, policy: str):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "example.s"
            path.write_text(assembly, encoding="utf-8")
            return analyze_assembly(path, policy)

    def test_runtime_measurement_retains_each_repeated_sample(self) -> None:
        metrics = runtime_metrics([1.0, 3.0, 2.0])
        self.assertEqual(metrics.repeats, 3)
        self.assertEqual(metrics.samples_ms, (1.0, 3.0, 2.0))
        self.assertEqual(metrics.median_ms, 2.0)

    def test_checked_emission_counts_instructions_without_inventing_trace_events(self) -> None:
        enabled = self.analyze(
            ".text\n"
            ".Lentry:\n"
            "main:\n"
            "mov rax, QWORD PTR fs:0\n"
            "lea rax, [rax+ska_rt_trace_top@tpoff]\n"
            "mov QWORD PTR [rbp-8], rax\n"
            ".section .rodata\n"
            ".quad .Lentry\n",
            "enabled",
        )
        self.assertEqual(enabled.instructions, 3)
        self.assertEqual(enabled.trace_tls_references, 1)
        self.assertIsNone(enabled.trace_pushes)
        self.assertIsNone(enabled.trace_instructions)

    def test_omitted_policy_rejects_any_trace_tls_reference(self) -> None:
        with self.assertRaisesRegex(RuntimeError, "omitted output references"):
            self.analyze(".text\nlea rax, [rax+ska_rt_trace_top@tpoff]\n", "omitted")

    def test_direct_emission_retains_exact_event_counts(self) -> None:
        assembly = (
            ".text\n"
            "    mov r11, qword ptr fs:ska_rt_trace_top@tpoff\n"
            "    mov qword ptr [rbp - 8], r11\n"
            "    lea r11, [rip + .Lska.trace.location.entry]\n"
            "    mov qword ptr [rbp - 16], r11\n"
            "    lea r11, [rbp - 24]\n"
            "    mov qword ptr fs:ska_rt_trace_top@tpoff, r11\n"
            "    mov r11, qword ptr [rbp - 8]\n"
            "    mov qword ptr fs:ska_rt_trace_top@tpoff, r11\n"
            ".section .rodata\n"
            ".size .Lska.trace.context.entry, 32\n"
            ".size .Lska.trace.location.entry, 24\n"
        )
        metrics = self.analyze(assembly, "enabled")
        self.assertEqual((metrics.trace_pushes, metrics.trace_pops, metrics.trace_replacements), (1, 1, 0))
        self.assertEqual(metrics.trace_instructions, 8)


if __name__ == "__main__":
    unittest.main()

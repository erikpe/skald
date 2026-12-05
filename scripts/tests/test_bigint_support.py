from __future__ import annotations

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

from generate_bigint_references import SEED, cases, corpus, record  # noqa: E402
from measure_bigint import INSPECTED_SOURCES, Workload, allocation_profile, workloads  # noqa: E402
from measurement_support import MeasurementFailure  # noqa: E402


class BigIntReferenceTests(unittest.TestCase):
    def test_signed_floor_oracle_and_narrowing(self) -> None:
        fields = record("signed", -7, 3).split("|")
        self.assertEqual(fields, ["signed", "-7", "3", "-4", "-10", "-21",
                                  "-3", "2", "-1", "7", "7", "3", "-7", "none"])
        self.assertEqual(record("zero", 0, 0).split("|")[6:8], ["none", "none"])
        self.assertEqual(record("wide", 1 << 64, 1).split("|")[-2:], ["none", "none"])

    def test_deterministic_corpus_and_case_identity(self) -> None:
        before = sys.get_int_max_str_digits() if hasattr(sys, "get_int_max_str_digits") else None
        self.assertEqual(corpus(), corpus())
        if before is not None:
            self.assertEqual(sys.get_int_max_str_digits(), before)
        selected = cases()
        self.assertEqual(len(selected), len({name for name, _, _ in selected}))
        self.assertGreaterEqual(max(abs(a).bit_length() for _, a, _ in selected), 8192)
        self.assertTrue(corpus().startswith(f"bigint-reference-v1|seed={SEED}|cases=".encode()))

    def test_check_mode_does_not_rewrite_different_data(self) -> None:
        script = SCRIPTS / "generate_bigint_references.py"
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "fixture.txt"
            command = [sys.executable, str(script), "--output", str(output)]
            subprocess.run(command, check=True, capture_output=True)
            subprocess.run([*command, "--check"], check=True, capture_output=True)
            output.write_bytes(b"corrupt\n")
            check = subprocess.run([*command, "--check"], capture_output=True)
            self.assertEqual(check.returncode, 1)
            self.assertEqual(output.read_bytes(), b"corrupt\n")


class BigIntMeasurementTests(unittest.TestCase):
    def test_workload_shapes_and_output_checksums(self) -> None:
        selected = workloads()
        self.assertEqual(len(selected), len({item.name for item in selected}))
        self.assertEqual(len(next(w.left for w in selected if w.name == "parse-10000-digits")), 10000)
        sample = Workload("sample", "copy", "1", "1", 3, 2, 1)
        self.assertEqual(sample.expected(0), b"2\n")
        self.assertEqual(sample.expected(3), b"8\n")
        wrapped = Workload("sample", "copy", "1", "1", 1, (1 << 64) - 1, 1)
        self.assertEqual(wrapped.expected(1), b"0\n")

    def test_allocation_observations_stop_at_function_boundary(self) -> None:
        assembly = []
        for index, name in enumerate(sorted(INSPECTED_SOURCES)):
            body = "    call .Lska_fn_allocate_limbs_0\n" if name.endswith(".op_mul") else "    nop\n"
            assembly.append(f"# source f{index}: {name}\n.type fn{index}, @function\n"
                            f"fn{index}:\n{body}.size fn{index}, .-fn{index}\n")
        assembly.append("# unrelated helper\ncall ska_rt_alloc\n")
        observed = allocation_profile("".join(assembly))
        self.assertEqual(observed["std::bigint::BigInt.op_mul"], [".Lska_fn_allocate_limbs_0"])
        self.assertEqual(observed["operations::copy_value"], [])
        self.assertEqual(observed["std::bigint::BigInt.op_neg"], [])
        with self.assertRaises(MeasurementFailure):
            allocation_profile(".text\n")


if __name__ == "__main__":
    unittest.main()

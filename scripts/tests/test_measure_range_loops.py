from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path


sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from measure_range_loops import source_instruction_profile  # noqa: E402


class RangeLoopMeasurementTests(unittest.TestCase):
    def profile(self, assembly: str) -> dict[str, int]:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "example.s"
            path.write_text(assembly, encoding="utf-8")
            return source_instruction_profile(path)

    def test_checked_entry_selects_the_called_source_body(self) -> None:
        profile = self.profile(
            ".text\n"
            ".type .Lska_fn_example_main_f0,@function\n"
            ".Lska_fn_example_main_f0:\n"
            "mov rax, 1\n"
            "add rax, rcx\n"
            ".size .Lska_fn_example_main_f0, .-.Lska_fn_example_main_f0\n"
            ".type main,@function\n"
            "main:\n"
            "call ska_rt_abi_v9\n"
            "call .Lska_fn_example_main_f0\n"
            ".size main, .-main\n"
        )
        self.assertEqual(profile, {"mov": 1, "add": 1})

    def test_historical_checked_entry_still_selects_its_source_body(self) -> None:
        profile = self.profile(
            ".text\n"
            ".type .Lska_native_callable_0,@function\n"
            ".Lska_native_callable_0:\n"
            "    mov rax, 1\n"
            ".size .Lska_native_callable_0, .-.Lska_native_callable_0\n"
            ".type main,@function\n"
            "main:\n"
            "    call ska_rt_abi_v9\n"
            "    call .Lska_native_callable_0\n"
            ".size main, .-main\n"
        )
        self.assertEqual(profile, {"mov": 1})

    def test_direct_source_symbol_still_profiles_without_the_entry_wrapper(self) -> None:
        profile = self.profile(
            ".text\n"
            ".type .Lska.fn.app.main.f0, @function\n"
            ".Lska.fn.app.main.f0:\n"
            "    mov rax, 1\n"
            ".size .Lska.fn.app.main.f0, .-.Lska.fn.app.main.f0\n"
        )
        self.assertEqual(profile, {"mov": 1})


if __name__ == "__main__":
    unittest.main()

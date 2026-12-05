#!/usr/bin/env python3
"""Regenerate the deterministic Python-integer bigint golden corpus."""

from __future__ import annotations

import argparse
import random
import sys
from pathlib import Path


REPOSITORY = Path(__file__).resolve().parents[1]
DEFAULT_OUTPUT = REPOSITORY / "tests/golden/standard_bigint/reference_input.txt"
FORMAT_VERSION = 1
SEED = 2406


def cases() -> list[tuple[str, int, int]]:
    """Keep adversarial families explicit; random cases supplement them."""
    result = []
    edges = [0, 1, -1, 2, -2, (1 << 31) - 1, 1 << 31,
             (1 << 32) - 1, 1 << 32, (1 << 64) - 1, -(1 << 63)]
    for i, a in enumerate(edges):
        for j, b in enumerate(edges):
            result.append((f"edge-{i}-{j}", a, b))
    for bits in [32, 33, 64, 65, 128, 256, 512, 1024, 2048, 4096]:
        power = 1 << bits
        pairs = [(power - 1, 1), (power, power - 1),
                 (power + 1, (1 << (bits // 2)) + 1),
                 (power - 1, (1 << 32) - 1)]
        for i, (a, b) in enumerate(pairs):
            for sign_a, sign_b in [(1, 1), (-1, 1), (1, -1), (-1, -1)]:
                result.append((f"boundary-{bits}-{i}-{sign_a}-{sign_b}",
                               sign_a * a, sign_b * b))
    radix = 1 << 32
    difficult = [
        (radix**3 + 1, (radix // 2) * radix**2 + 1),  # add-back
        ((radix**2 - 1) * radix - 1, radix**2 - 1),  # clamped estimate
        (int("53613ee288703ad0552bf1804ee71e1d4f6a7e7f1459213d", 16),
         int("ae30bffde3f47a4aa7d7d401d562e9b3", 16)),  # two corrections
        (radix**5 + 0xabcdef0123456789, radix + 0xffffffff),  # shift 31
    ]
    for i, (a, b) in enumerate(difficult):
        for sa, sb in [(1, 1), (-1, 1), (1, -1), (-1, -1)]:
            result.append((f"division-{i}-{sa}-{sb}", sa * a, sb * b))
    rng = random.Random(SEED)
    widths = [1, 31, 32, 33, 63, 64, 65, 127, 256, 512, 1024, 2048, 4096]
    for i in range(80):
        a = rng.getrandbits(rng.choice(widths))
        b = rng.getrandbits(rng.choice(widths))
        if rng.getrandbits(1):
            a = -a
        if rng.getrandbits(1):
            b = -b
        result.append((f"random-{i}", a, b))
    for bits in [2048, 4096, 8192]:
        for divisor_bits in [33, bits // 2, bits]:
            a = (1 << bits) - 1
            b = (1 << (divisor_bits - 1)) + 17
            result.append((f"wide-{bits}-{divisor_bits}", a, b))
    return result


def record(name: str, a: int, b: int) -> str:
    quotient, remainder = (str(a // b), str(a % b)) if b else ("none", "none")
    signed = str(a) if -(1 << 63) <= a < (1 << 63) else "none"
    unsigned = str(a) if 0 <= a < (1 << 64) else "none"
    fields = [name, str(a), str(b), str(a + b), str(a - b), str(a * b),
              quotient, remainder, str((a > b) - (a < b)), str(abs(a)),
              str(-a), str(abs(a).bit_length()), signed, unsigned]
    return "|".join(fields)


def corpus() -> bytes:
    selected = cases()
    header = f"bigint-reference-v{FORMAT_VERSION}|seed={SEED}|cases={len(selected)}"
    # Only trusted generated integers are converted. Restore Python's process
    # limit so callers/tests do not inherit a changed conversion policy.
    previous_limit = sys.get_int_max_str_digits() if hasattr(sys, "get_int_max_str_digits") else None
    try:
        if previous_limit is not None:
            sys.set_int_max_str_digits(0)
        rows = "\n".join(record(*case) for case in selected)
        return (header + "\n" + rows + "\n").encode("ascii")
    finally:
        if previous_limit is not None:
            sys.set_int_max_str_digits(previous_limit)



def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument("--check", action="store_true", help="compare without writing")
    args = parser.parse_args()
    expected = corpus()
    if args.check:
        if not args.output.is_file() or args.output.read_bytes() != expected:
            parser.exit(1, f"bigint corpus differs; regenerate {args.output}\n")
        print(f"bigint reference corpus is current ({len(cases())} cases)")
    else:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_bytes(expected)
        print(f"wrote {args.output} ({len(cases())} cases)")


if __name__ == "__main__":
    main()

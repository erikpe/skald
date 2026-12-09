# Real-root, magnitude and floating-power numerical qualification

Captured on 2026-12-09; implementation baseline `3164910a` plus the current
uncommitted root/magnitude/power change. This record qualifies the C adapters on
the recorded host. Source goldens separately check every retained case through
direct/function-value calls in both MIR profiles and with reachability disabled.
The frozen finite limits are four adjacent binary64 steps for cbrt/hypot and
eight for pow. Special classes, domain results and zero/infinity signs are exact
checks before numerical distance, and NaN payload/signaling bits are unspecified.

[Retained observations and provenance](roots_power_qualification.json) contain all
2,478 results, a family-only data digest, per-function summaries, compiler identity
and complete runtime options. The corpus contains 1,006 definition cases and
1,472 MPFR 4.2.1 directed enclosures, including the original cube-root foundation
case. This is sampled qualification, not a universal correct-rounding or cross-libc
last-bit guarantee. No acceptance threshold was changed.

Target: `x86_64-sysv`, Linux/WSL2, glibc 2.39, GCC/cc 13.3.0. Runtime C uses `-O2`,
C11, required warning/include flags, `-ffp-contract=off`, per-function builtin
disabling and ordered `-lm`. The JSON record owns exact flags and host version.

| Function | Cases | Worst finite steps | Classification/sign failures | Accuracy failures |
| --- | ---: | ---: | ---: | ---: |
| `cbrt` | 287 | 3 | 0 | 0 |
| `hypot` | 867 | 0 | 0 | 0 |
| `pow` | 1324 | 1 | 0 | 0 |

Cube-root inputs include negative values, subnormals, broad exponent ranges and
exact cubes. Hypot inputs include huge/tiny scales, unbalanced magnitudes, final
overflow/underflow and every infinity/NaN precedence category. Floating-power
inputs cover ordered identities, NaNs, infinite exponents, signed zero/infinite
bases, negative finite domains, integral/nonintegral exponents, the last odd
representable integer below `2^53`, the last fractional values below `2^52`,
and signed final underflow/overflow. Deterministic samples supplement these cases.
The reference uses exact rational parity; the C adapter uses raw binary64 fields.

Replay retained evidence with `make math-reference-test`. Recheck current native
results with `make runtime-test` and the math goldens. To explicitly capture a new
supported-host observation after building the runtime harness:

```sh
python3 tests/golden/oracles/standard_math/qualify_roots_power.py
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
```

Regenerate independent expected data with the [oracle workflow](README.md), then
rebuild the harness and recapture qualification before accepting changed data.
Unresolved enclosures, stale digests, observation/summary disagreement and
classification or accuracy failures reject qualification. The common replay owner
uses per-function limits, preserving the earlier exponential/logarithmic evidence.

# Inverse trigonometry and branch-cut qualification

Captured on 2026-12-09; implementation baseline `cb0a7bb1` plus the uncommitted
inverse-angle change. The [native observation record](inverse_angles_qualification.json)
qualifies all four C adapters on the recorded host. Source goldens exercise the
same 3,276 cases through direct and function-value calls in both MIR profiles
and with reachability disabled. The finite limit remains four adjacent binary64
steps. Specified classes, zero signs and special angular results are exact.
Principal ranges and atan2 result signs are checked separately from accuracy.

| Function | Cases | Worst finite steps | Classification/sign failures | Accuracy failures | Principal-range failures |
| --- | ---: | ---: | ---: | ---: | ---: |
| `asin` | 412 | 0 | 0 | 0 | 0 |
| `acos` | 412 | 1 | 0 | 0 | 0 |
| `atan` | 412 | 0 | 0 | 0 | 0 |
| `atan2` | 2,040 | 1 | 0 | 0 | 0 |

Target: `x86_64-sysv`, Linux/WSL2, glibc 2.39, GCC/cc 13.3.0. Runtime C uses
`-O2`, C11, required warning/include flags, `-ffp-contract=off`, per-function
builtin disabling and ordered `-lm`. The JSON record owns exact flags and host
version. This is sampled qualification, without a universal correct-rounding
or cross-libc last-bit promise. No accuracy limit was changed.

The corpus contains 2,678 directed MPFR cases and 598 definition cases.
Bit-based definitions cover domains, signed zeros, infinities, signaling/quiet
NaNs, asin/acos endpoints, atan infinities and every signed atan2 axis/infinity
quadrant with NaN precedence. Ordinary finite results use directed MPFR 4.2.1
enclosures from exact input encodings. Endpoint neighbors, dyadic samples across
[-1,1], subnormals, broad exponents, unbalanced atan2 ratios in both orders,
ordinary quadrants and deterministic samples (seed 1414) exercise finite paths.
No host libm output or production adapter supplies an expectation.

[Angular evidence](inverse_angle_constants.json) independently encloses
mathematical pi, pi/2, pi/4 and 3*pi/4, rounded to `400921fb54442d18`,
`3ff921fb54442d18`, `3fe921fb54442d18` and `4002d97c7f3321d2`. Regeneration
rejects a changed constant instead of modifying production source. Adapters
explicitly normalize frozen special cases; ordinary finite cases call the
corresponding native function. Atan2 receives y then x without an intermediate
ratio. No general clamping or approximation using rounded pi is introduced.

The C harness and source consumers check principal ranges independently of
adjacent-value distance. Replay rejects an atan result one step above its upper
endpoint even though it satisfies the four-step accuracy limit. All atan2
non-NaN result signs must match y, including underflowed zeros. Source context
cases cover evaluation order, optional control flow, static initialization,
managed temporary cleanup, live values across calls and effectful lookalikes.
Replacement-library cases preserve changed wrapper effects in both call forms.

Replay retained evidence with `make math-reference-test`. Recheck current native
results with `make runtime-test` and the math goldens. To explicitly capture a
new supported-host observation after building the runtime harness:

```sh
python3 tests/golden/oracles/standard_math/qualify_inverse_angles.py
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
```

Regenerate independent data with the [oracle workflow](README.md), rebuild the
harness and recapture before accepting changed observations. Stale digests,
summary disagreement, classification/sign failures, range escapes and excess
finite errors reject qualification. Earlier family digests remain valid.

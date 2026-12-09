# Error functions and complementary-tail qualification

Captured on 2026-12-09; implementation baseline `37000b38` plus the uncommitted
error-function change. The [native observation record](error_functions_qualification.json)
qualifies both adapters on the recorded host. Source goldens independently
exercise all 3,760 cases through direct and function-value calls in both MIR
profiles and with reachability disabled. The finite limit remains four adjacent
binary64 steps. Specified classes and zero signs remain exact.

| Function | Cases | Worst finite steps | Classification/sign failures | Accuracy failures | Range failures |
| --- | ---: | ---: | ---: | ---: | ---: |
| `erf` | 819 | 1 | 0 | 0 | 0 |
| `erfc` | 2,941 | 2 | 0 | 0 | 0 |

Target: `x86_64-sysv`, Linux/WSL2, glibc 2.39, GCC/cc 13.3.0. Runtime C uses
`-O2`, C11, required warning/include flags, `-ffp-contract=off`, per-function
builtin disabling and ordered `-lm`. The JSON record owns exact flags and host
version. This is sampled qualification rather than a universal correct-rounding
or cross-libc last-bit promise. No accuracy or classification limit was changed.

Recipes add 3,758 records: 3,742 directed MPFR 4.2.1 enclosures and 16
bit-definition cases. Both original foundation cases remain in the consumers.
Definitions cover signed erf zeros, erfc's zero/infinity endpoints, signed erf
infinity endpoints and signaling/quiet NaNs. Exact finite encodings cover both
signs, subnormals/tiny inputs, ordinary dyadics, broad exponents, positive/negative
tails, dense gradual-underflow neighborhoods and deterministic samples (seed 1616).
No native result or subtractive composition supplies an expectation. At input 6,
the mathematical erf rounds to one while erfc retains a positive tail. Each
function is checked against its own mathematical target; no exact floating
sum-to-one identity is required.

The first positive binary64 input whose erfc rounds to a subnormal is
`403a8b12fc6e4892`; the first whose erfc rounds to zero is `403b39dc41e48bfd`.
MPFR certificates at each input and its immediate predecessor establish both
rounded transitions. Generation validates provenance, enclosures and result
classes before writing consumers. Corrupted endpoint certificates are rejected.
The zero-boundary predecessor rounds to the least positive subnormal, and the
boundary itself rounds to positive zero. Since mathematical erfc is decreasing,
all larger inputs also round to positive zero.

Uncorrected glibc erfc returned the least subnormal for five retained inputs at/
just above this zero threshold. Finite-step error alone would hide that class
mismatch; the frozen zero requirement rejects it. The adapter returns positive
zero at/above the certified input threshold, correcting native tail double
rounding. The cutoff is a mathematical binary64 property, independent of libc
version, and introduces no extended-precision ABI or extra native symbol.
Other finite results continue through native erfc, including the gradual tail.
Erf and erfc remain separate algorithms, without `1 - erf(x)` evaluation or
general range clamping.

C/source consumers separately enforce erf in [-1,1] and erfc in [0,2]. Replay
regressions reject one-step range escapes despite satisfying the accuracy budget.
Context cases retain static initialization, optional argument control flow,
single evaluation, managed cleanup, nesting, live values across native calls,
ordinary lookalikes and changed wrapper effects in both call forms. Adjacent
source cutoff cases distinguish nonzero and exact positive-zero results without
requiring universal correct rounding of other finite outputs.

Replay retained evidence with `make math-reference-test`. Recheck current native
results with `make runtime-test` and the math goldens. To explicitly capture a
new supported-host observation after building the runtime harness:

```sh
python3 tests/golden/oracles/standard_math/qualify_error_functions.py
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
```

Regenerate independent data with the [oracle workflow](README.md), rebuild the
harness and recapture before accepting changed observations. Stale digests,
summary disagreement, classification/sign failures, range escapes and excess
finite errors reject qualification. Earlier family digests remain valid.

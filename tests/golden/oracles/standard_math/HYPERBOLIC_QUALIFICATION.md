# Hyperbolic and inverse hyperbolic qualification

Captured on 2026-12-09; implementation baseline `e814edee` plus the uncommitted
hyperbolic change. The [native observation record](hyperbolic_qualification.json)
qualifies all six C adapters on the recorded host. Source goldens independently
exercise the same 3,778 cases through direct and function-value calls in both
MIR profiles and with reachability disabled. The finite limit remains four
adjacent binary64 steps. Specified classes and zero signs are exact.

| Function | Cases | Worst finite steps | Classification/sign failures | Accuracy failures | Range failures |
| --- | ---: | ---: | ---: | ---: | ---: |
| `sinh` | 684 | 1 | 0 | 0 | 0 |
| `cosh` | 684 | 1 | 0 | 0 | 0 |
| `tanh` | 684 | 2 | 0 | 0 | 0 |
| `asinh` | 576 | 1 | 0 | 0 | 0 |
| `acosh` | 576 | 1 | 0 | 0 | 0 |
| `atanh` | 574 | 1 | 0 | 0 | 0 |

Target: `x86_64-sysv`, Linux/WSL2, glibc 2.39, GCC/cc 13.3.0. Runtime C uses
`-O2`, C11, required warning/include flags, `-ffp-contract=off`, per-function
builtin disabling and ordered `-lm`. The JSON record owns exact flags and host
version. This is sampled qualification rather than a universal correct-rounding
or cross-libc last-bit promise. No accuracy limit was changed.

The corpus contains 3,087 directed MPFR 4.2.1 cases and 691 bit-definition cases.
Definitions cover signed zeros, infinities, signaling/quiet NaNs, acosh's domain
and positive-zero endpoint, and atanh's signed poles and outside-domain NaNs.
Finite recipes use exact input encodings with directed enclosures, including
subnormals, tiny inputs, dyadic odd/even samples, broad exponents, pole/domain
neighbors, sinh/cosh overflow neighborhoods, tanh saturation and reproducible
samples (seed 1515). Both signs of the largest finite value exercise asinh, and
the positive value exercises acosh; their mathematical results remain finite
even though squaring the input would overflow. Native implementations and host
libm outputs never supply expectations.

Adapters classify special cases explicitly and use the corresponding native
stable algorithm for ordinary finite inputs. No exp/log composition or
intermediate squaring is introduced. Finite sinh/cosh overflow is a legitimate
infinity, while tiny nonzero odd-function inputs retain their rounded result
and sign. Independent classification checks reject wrong zeros/infinities/NaNs
before applying a finite distance budget.

C and source consumers separately check cosh >= 1, tanh in [-1,1] and acosh >= 0.
Replay regressions reject a one-step escape below cosh's minimum or above tanh's
maximum even though it meets the four-step accuracy limit. Source context cases
cover all six functions in static initialization, optional argument control
flow, managed temporary cleanup, nesting and live values across native calls.
Changed wrapper effects remain observable in direct and function-value calls.

Replay retained evidence with `make math-reference-test`. Recheck current native
results with `make runtime-test` and the math goldens. To explicitly capture a
new supported-host observation after building the runtime harness:

```sh
python3 tests/golden/oracles/standard_math/qualify_hyperbolic.py
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
```

Regenerate independent data with the [oracle workflow](README.md), rebuild the
harness and recapture before accepting changed observations. Stale digests,
summary disagreement, classification/sign failures, range escapes and excess
finite errors reject qualification. Earlier family digests remain valid.

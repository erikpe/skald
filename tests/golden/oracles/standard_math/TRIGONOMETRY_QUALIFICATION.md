# Forward trigonometry, paired components and angle conversion qualification

Captured on 2026-12-09; implementation baseline `f49fd8d8` plus the current
uncommitted forward-angle change. The [native observation record](trigonometry_qualification.json)
qualifies C scalar adapters on the recorded host. Source goldens separately check
scalar direct/function-value calls, aggregate-return sine/cosine calls and exact
conversion compositions in both MIR profiles and with reachability disabled.
The frozen finite scalar/component limit is four adjacent binary64 steps.
Special classes and specified zero signs are exact requirements.

The scalar corpus has 1,323 cases: 1,299 MPFR 4.2.1 directed enclosures, including
three original foundation cases, and 24 definition-based special cases. Another
440 paired records carry two matching component certificates or zero/nonfinite
definitions. The 880 conversion records use exact rational one-multiply semantics
with independently rounded factors. This is sampled qualification rather than a
universal correct-rounding or cross-libc last-bit promise. No limit was changed.

Target: `x86_64-sysv`, Linux/WSL2, glibc 2.39, GCC/cc 13.3.0. Runtime C uses `-O2`,
C11, required warning/include flags, `-ffp-contract=off`, per-function builtin
disabling and ordered `-lm`. The JSON record owns exact flags and host version.

| Scalar function | Cases | Worst finite steps | Classification/sign failures | Accuracy failures |
| --- | ---: | ---: | ---: | ---: |
| `sin` | 441 | 1 | 0 | 0 |
| `cos` | 441 | 1 | 0 | 0 |
| `tan` | 441 | 1 | 0 | 0 |

Large finite encodings, including the largest finite value and both signs across
broad exponent ranges, exercise native range reduction. Rounded angular constants
and their neighbors probe near zeros and poles without treating the constants as
mathematical pi. Signed zeros, infinities, signaling/quiet NaNs, subnormals and 64
reproducible magnitude samples supplement these cases.

Paired evidence uses `mpfr-component-enclosures`: each sine/cosine certificate
must match a resolved scalar certificate at the same exact input. The source
consumer checks each component independently and does not assert equality with
separate calls or an exact sum-of-squares identity. `sin_cos` is ordinary inline
construction from two scalar calls, without a C paired symbol or heap result.

[Conversion-factor evidence](angle_factors.json) retains directed MPFR expressions
for mathematical pi/180 and 180/pi, independently rounded to bits
`0x3f91df46a2529d39` and `0x404ca5dc1a63c1f8`. Source bodies each multiply by one
fixed factor; exact rational-product fixtures check both ordinary call forms,
signed zero, gradual underflow and final overflow. No host transcendental or
production implementation supplies expected values.

Replay retained evidence with `make math-reference-test`. Recheck current native
results with `make runtime-test` and the math goldens. To explicitly capture a new
supported-host scalar observation after building the runtime harness:

```sh
python3 tests/golden/oracles/standard_math/qualify_trigonometry.py
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
```

Regenerate independent data with the [oracle workflow](README.md), rebuild the
harness and recapture before accepting changed observations. Stale digests,
unresolved or mismatched component certificates, summary disagreement and
classification/accuracy failures reject qualification.

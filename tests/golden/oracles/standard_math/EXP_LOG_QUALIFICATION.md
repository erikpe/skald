# Exponential/logarithmic numerical qualification

Captured on 2026-12-09; implementation baseline `dd69e48b` plus the current
uncommitted exponential/logarithmic change. This record qualifies the C adapters
on the recorded host; source goldens separately check every retained case through
direct and function-value calls in both MIR profiles and with reachability disabled.
The frozen finite acceptance limit is four adjacent binary64 steps per function.
Special classes, infinity/zero signs and NaN domains are checked separately.

[Retained observations and provenance](exp_log_qualification.json) contain all
1,248 native results, the family corpus digest, per-function summaries, compiler
identity and complete runtime build options. Reference data use MPFR 4.2.1 directed
enclosures (1,113 cases) and binary64/API definitions (135 special cases); ordinary
validation needs no live MPFR installation. This is sampled qualification, not a
universal correctly-rounded or cross-libc last-bit guarantee.

Target: `x86_64-sysv`, Linux/WSL2, glibc 2.39, GCC/cc 13.3.0. Runtime C uses `-O2`,
C11, required warning/include flags, `-ffp-contract=off`, per-function builtin
disabling and ordered `-lm`. The JSON record owns the exact flags and host version.

| Function | Cases | Worst finite steps | Classification/sign failures | Accuracy failures |
| --- | ---: | ---: | ---: | ---: |
| `exp` | 205 | 1 | 0 | 0 |
| `exp2` | 270 | 0 | 0 | 0 |
| `exp_m1` | 205 | 1 | 0 | 0 |
| `ln` | 142 | 0 | 0 | 0 |
| `log2` | 142 | 0 | 0 | 0 |
| `log10` | 142 | 1 | 0 | 0 |
| `ln_1p` | 142 | 1 | 0 | 0 |

`exp_m1` and `ln_1p` use dedicated `expm1`/`log1p` adapters. The input set includes
tiny arguments lost by naive compositions, values adjacent to poles and domains,
overflow/underflow transitions, subnormal inputs, exp2 exponent transitions and
reproducible finite samples. NaN payload/signaling bits are not numerical promises.

Replay retained evidence with `make math-reference-test`. Recheck current native
results with `make runtime-test` and the math goldens. To explicitly capture a new
supported-host observation after building the runtime harness:

```sh
python3 tests/golden/oracles/standard_math/qualify_exp_log.py
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
```

Regenerate independent expected data with the [oracle workflow](README.md), then
rebuild the C harness and recapture qualification before accepting changed data.
Unresolved enclosures, stale digests, changed summary/observation mismatches or
classification/accuracy failures reject qualification; thresholds are not relaxed.

# Specified integer-power composition evidence

Recorded on 2026-12-09; implementation baseline `3a1bff50` plus the uncommitted
integer-power change. The library function is ordinary source arithmetic/control
flow, with no private intrinsic or runtime export. Its contract fixes the
binary64 sequence rather than a correctly rounded mathematical real power.

The 3,540 [sequence recipes](powi.py) classify arithmetic special values using
bits and round exact rational products/reciprocals independently to binary64.
A bit-position scheduler selects products independently of the source low-bit
loop. Each intermediate round includes gradual underflow, overflow and signed
zero; NaN encodings remain unspecified. Neither Python floating arithmetic,
native libm nor a converted floating exponent supplies a sequence expectation.
Source consumers check every non-NaN result exactly through direct and
function-value calls in both MIR profiles and with reachability disabled.

Cases cover both i64 extremes, each magnitude bit, parity beyond 2^53, exponent
zero for every base class, signed zeros/infinities/NaNs, near-one bases, broad
finite magnitudes, final range loss and deterministic samples (seed 1717).
A base of 2^512 and exponent -2 returns subnormal bits `0004000000000000`;
inverting the overflowing positive square would return zero. Rounded 1.1
(input bits `3ff199999999999a`) at exponent 5 returns `3ff9c4a6223e186c`,
while linear repeated multiplication returns `3ff9c4a6223e186d`. These are
order-sensitive witnesses, not accuracy tolerances.

[Real-power observations](powi_real_error.json) separately compare 460 selected
sequence results with MPFR 4.2.1 directed `pow_si` enclosures at exact signed
64-bit exponents. Regeneration passes the exponent as a 64-bit C long, including
values beyond 2^53 and the signed minimum. Existing directed endpoint convergence
and binary64 conversion certify the mathematical targets without simulating
binary64 intermediates. Ordinary tests validate provenance/digest, record/input
matching, certificates and recomputed summary, without loading MPFR.

| Observation | Result |
| --- | ---: |
| Compared sequence cases | 460 |
| Comparable finite results | 240 |
| Final class/sign differences | 2 |
| Largest finite adjacent-value distance | 6,701,910,561,829,931 |

These observations carry no acceptance threshold. The largest finite difference
occurs for input bits `3fefffffffffffff` (the predecessor of one), exponent
`-9007199254740993`: sequence bits are `401d8e64b16f0b95`, whereas the real-power
rounded target is `4005bf0a8b14576a`. For either sign of that near-one base and
exponent `-4611686018427387904`, the sequence overflows while real power remains
finite. Initial reciprocal rounding can be amplified greatly by squaring; this
is part of the specified composition. No four/eight-step real-power limit,
universal correct-rounding promise or equal final-class guarantee is inferred.
Successful exact sequence consumers establish that compiled results match the
sequence side of these observations, with NaN payload freedom unchanged.

Context cases cover argument order and snapshots, evaluation even for exponent
zero, optional later-argument control, static activation, managed cleanup,
nesting, live values across calls, changed public bodies and ordinary lookalikes.
Negative cases reject wrong argument types, unsigned exponents and manufactured
intrinsic leaves. The older version-9 archive test builds and runs integer
power without a math object, then retains existing missing-native-symbol and
output-preservation checks.

Both emitted probe profiles retain the ordinary source call and a power body
with one reciprocal division and two multiply sites. There is no native math
symbol, allocator or exponent-to-f64 conversion in that body. An unreachable
constant-shift range panic remains under the existing checked-shift protocol;
the [deferred proof finding](../../../../docs/roadmaps/STANDARD_MATH_DISCOVERIES.md#proven-internal-shift-bounds)
records this additional site. The constant count is always one, so this is not
an input-dependent numerical-domain panic or a timing result.

Replay retained evidence with `make math-reference-test` and the math goldens:

```sh
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
```

Regenerate both independent sequence fixtures and separate real-power evidence
with the [oracle workflow](README.md). No native observation capture is needed
for this ordinary composition. Earlier family records and qualification digests
remain unchanged. Full numerical/composition, performance and cumulative audits
remain separate roadmap work.

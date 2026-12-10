# Complete standard math numerical audit

Captured on 2026-12-09; implementation baseline `d543aaa6`.
The [observation record](complete_qualification.json) retains exact host, libc,
compiler, runtime flags, source/corpus digests and deduplicated native streams.
Source digests identify the captured library and consumers, including uncommitted changes.
All entries below use that provenance. This is sampled qualification, without
a universal correct-rounding or cross-libc last-bit promise.

Target: `x86_64-sysv`; libc: glibc 2.39; C compiler: cc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0.
All three profiles (default, optimization-none, reachability-disabled) execute
all functions through direct/function-value calls; constants are read in each run.
No acceptance limit was changed. MPFR is a regeneration-only dependency.

| Entry | Class | Cases per run | Exact cases | Worst finite steps | Class/sign failures | Accuracy/exact failures | Range failures |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `std::math::abs` | exact | 3 | 3 | 0 | 0 | 0 | 0 |
| `std::math::copysign` | exact | 3 | 3 | 0 | 0 | 0 | 0 |
| `std::math::signum` | exact | 5 | 5 | 0 | 0 | 0 | 0 |
| `std::math::min` | exact | 6 | 6 | 0 | 0 | 0 | 0 |
| `std::math::max` | exact | 6 | 6 | 0 | 0 | 0 | 0 |
| `std::math::min_number` | exact | 6 | 6 | 0 | 0 | 0 | 0 |
| `std::math::max_number` | exact | 6 | 6 | 0 | 0 | 0 | 0 |
| `std::math::clamp` | exact | 4 | 4 | 0 | 0 | 0 | 0 |
| `std::math::floor` | exact | 16 | 16 | 0 | 0 | 0 | 0 |
| `std::math::ceil` | exact | 16 | 16 | 0 | 0 | 0 | 0 |
| `std::math::trunc` | exact | 16 | 16 | 0 | 0 | 0 | 0 |
| `std::math::round_ties_even` | exact | 16 | 16 | 0 | 0 | 0 | 0 |
| `std::math::round_ties_away` | exact | 16 | 16 | 0 | 0 | 0 | 0 |
| `std::math::fract` | exact | 16 | 16 | 0 | 0 | 0 | 0 |
| `std::math::sqrt` | exact | 20 | 20 | 0 | 0 | 0 | 0 |
| `std::math::cbrt` | qualified | 287 | 8 | 3 | 0 | 0 | 0 |
| `std::math::hypot` | qualified | 867 | 304 | 0 | 0 | 0 | 0 |
| `std::math::pow` | qualified | 1324 | 694 | 1 | 0 | 0 | 0 |
| `std::math::powi` | composition | 3540 | 3540 | 0 | 0 | 0 | 0 |
| `std::math::exp` | qualified | 206 | 6 | 1 | 0 | 0 | 0 |
| `std::math::exp2` | qualified | 270 | 6 | 0 | 0 | 0 | 0 |
| `std::math::exp_m1` | qualified | 205 | 6 | 1 | 0 | 0 | 0 |
| `std::math::ln` | qualified | 143 | 33 | 0 | 0 | 0 | 0 |
| `std::math::log2` | qualified | 142 | 33 | 0 | 0 | 0 | 0 |
| `std::math::log10` | qualified | 142 | 33 | 1 | 0 | 0 | 0 |
| `std::math::ln_1p` | qualified | 142 | 18 | 1 | 0 | 0 | 0 |
| `std::math::sin` | qualified | 441 | 8 | 1 | 0 | 0 | 0 |
| `std::math::cos` | qualified | 441 | 8 | 1 | 0 | 0 | 0 |
| `std::math::tan` | qualified | 441 | 8 | 1 | 0 | 0 | 0 |
| `std::math::asin` | qualified | 412 | 168 | 0 | 0 | 0 | 0 |
| `std::math::acos` | qualified | 412 | 166 | 1 | 0 | 0 | 0 |
| `std::math::atan` | qualified | 412 | 8 | 0 | 0 | 0 | 0 |
| `std::math::atan2` | qualified | 2040 | 256 | 1 | 0 | 0 | 0 |
| `std::math::sin_cos` | qualified | 440 | 8 | 1 | 0 | 0 | 0 |
| `std::math::to_radians` | composition | 440 | 440 | 0 | 0 | 0 | 0 |
| `std::math::to_degrees` | composition | 440 | 440 | 0 | 0 | 0 | 0 |
| `std::math::sinh` | qualified | 684 | 8 | 1 | 0 | 0 | 0 |
| `std::math::cosh` | qualified | 684 | 8 | 1 | 0 | 0 | 0 |
| `std::math::tanh` | qualified | 684 | 8 | 2 | 0 | 0 | 0 |
| `std::math::asinh` | qualified | 576 | 8 | 1 | 0 | 0 | 0 |
| `std::math::acosh` | qualified | 576 | 439 | 1 | 0 | 0 | 0 |
| `std::math::atanh` | qualified | 574 | 220 | 1 | 0 | 0 | 0 |
| `std::math::fma` | exact | 77 | 77 | 0 | 0 | 0 | 0 |
| `std::math::rem_trunc` | exact | 168 | 168 | 0 | 0 | 0 | 0 |
| `std::math::remainder_nearest` | exact | 168 | 168 | 0 | 0 | 0 | 0 |
| `std::math::split_exponent` | exact | 30 | 30 | 0 | 0 | 0 | 0 |
| `std::math::scale_pow2` | exact | 336 | 336 | 0 | 0 | 0 | 0 |
| `std::math::erf` | qualified | 819 | 8 | 1 | 0 | 0 | 0 |
| `std::math::erfc` | qualified | 2941 | 8 | 2 | 0 | 0 | 0 |
| `std::f64::is_nan` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::is_infinite` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::is_finite` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::is_normal` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::is_subnormal` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::is_zero` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::is_sign_negative` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::is_sign_positive` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::next_up` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::next_down` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::total_cmp` | exact | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.pi` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.tau` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.half_pi` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.quarter_pi` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.inv_pi` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.e` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.ln_2` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.ln_10` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.log2_e` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.log10_e` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.sqrt_2` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::Constants.inv_sqrt_2` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.max_finite` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.min_finite` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.min_positive_normal` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.min_positive_subnormal` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.epsilon` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.infinity` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.neg_infinity` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.nan` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.radix` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.significand_bits` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.min_normal_exponent` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::f64::Limits.max_normal_exponent` | constant | 1 | 1 | 0 | 0 | 0 | 0 |
| `std::math::SinCos` | typed layout | results golden | typed fields/copies | n/a | n/a | 0 | n/a |
| `std::math::SinCos.sine` | typed layout | results golden | typed fields/copies | n/a | n/a | 0 | n/a |
| `std::math::SinCos.cosine` | typed layout | results golden | typed fields/copies | n/a | n/a | 0 | n/a |
| `std::math::ExponentParts` | typed layout | results golden | typed fields/copies | n/a | n/a | 0 | n/a |
| `std::math::ExponentParts.significand` | typed layout | results golden | typed fields/copies | n/a | n/a | 0 | n/a |
| `std::math::ExponentParts.exponent` | typed layout | results golden | typed fields/copies | n/a | n/a | 0 | n/a |

## Scope and reproducibility

The frozen inventory reconciles 60 functions, 24 constants, two result layouts
and four fields with source signatures, private leaves, C declarations/definitions
and exact runtime exports. Existing f64 to_bits/from_bits and BoxF64 precede
the frozen additions and remain outside this inventory.

Exact cases compare specified bits/values (numerical NaN encodings remain free
where the policy permits). Finite qualified scalar/component results retain
their frozen four-step limit, or eight for real pow. Composition rows compare
the specified binary64 sequence/factors exactly, not mathematical real power.
See [powi evidence](POWI_COMPOSITION_EVIDENCE.md) for separate real-power error,
and [error-function evidence](ERROR_FUNCTIONS_QUALIFICATION.md) for the certified
erfc zero correction. Range-specific family replays remain enforced separately.

Layout/field execution is captured from the results program in all three profiles,
including signaling-NaN bits, constructor/copy/assignment, transport and statics.
Complete-corpus aggregate calls additionally observe every returned field.
Earlier broad sweeps and owner-local malformed-product tests remain required;
this table reports the common retained corpus, not an exhaustive input space.

Capture after `make runtime-test golden-tools`:

```sh
python3 tests/golden/oracles/standard_math/audit_qualification.py
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
```

Ordinary checks replay observations without executing a compiler or MPFR.
Source goldens execute current code against the same independent expectations.
Full source/compiler-owner verification and composition audit findings are
recorded in the completed math roadmap. The separately retained efficiency
evidence owns timings and allocation counts; this audit establishes numerical behavior.

## Compiler and integration owner audit

| Boundary | Reviewed owner and evidence |
| --- | --- |
| Canonical declarations | [Closed registry](../../../../crates/skald-compiler/src/resolve/resolver/program/intrinsic_registry.rs) and [scalar signatures](../../../../crates/skald-compiler/src/resolve/resolver/program/intrinsic_registry/scalar_family.rs); family malformed/private/spoof tests retain exact module, modes, arity and types. |
| Typed publication and ordinary bodies | [Call lowering](../../../../crates/skald-compiler/src/typeck/expression/call.rs) and [forwarder certification](../../../../crates/skald-compiler/src/typeck/expression/intrinsic_forwarder.rs); unchanged original bindings are required, changed provider bodies/effects and source compositions remain ordinary. |
| Independent MIR verification | [Rvalue verification](../../../../crates/skald-compiler/src/mir/verify/instructions.rs) checks unary/binary operand/result types, all FMA operands and mixed f64/i64 scaling. Family corruption tests reject malformed products. |
| Evaluation and identity traversal | [Control-effect discovery](../../../../crates/skald-compiler/src/mir/lower/control_effect.rs) and [shared identity mapping](../../../../crates/skald-compiler/src/mir/rewrite/map/instruction/operation.rs) visit unary, binary, FMA and scaling operands; snapshots/optional arguments and managed cleanup are exercised by context and composition goldens. |
| Retention and static activation | [Reachability extraction](../../../../crates/skald-compiler/src/passes/reachability/extract.rs) and ordinary source/aggregate paths retain static and callable dependencies; all-profile static, inline and function-value consumers execute them together. |
| Dumps | [HIR expressions](../../../../crates/skald-compiler/src/hir/dump/expression.rs) and [MIR values](../../../../crates/skald-compiler/src/mir/dump/value.rs) cover the complete typed math vocabulary through exhaustive matches, including FMA and scaling. Existing deterministic phase-product tests remain required. |
| Effects and optimization | [Runtime effects](../../../../crates/skald-compiler/src/backend/plan/services.rs) give math services only Call; [primitive evaluation](../../../../crates/skald-compiler/src/passes/pipeline/optimizations/primitive_evaluation.rs) and [floating CSE exclusions](../../../../crates/skald-compiler/src/passes/redundancy/local_cse.rs) retain qualified operations and specified order. Numeric domains add no language panic. |
| Checked native ABI | [Shared call tests](../../../../crates/skald-compiler/src/backend/lir/tests/calls.rs) and [selected math tests](../../../../crates/skald-compiler/src/backend/x86_64_sysv/native/selected/tests/math.rs) cover all 29 runtime signatures, pure effects, ABI locations and full caller clobbers, with corrupt-call rejection. |
| Runtime and observable integration | Strict C/build/export tests, complete native source observations, typed layout execution, changed providers, detailed trace goldens and the new cross-family cast/panic compositions retain the frozen behavior. No compiler verifier or numerical threshold was relaxed. |

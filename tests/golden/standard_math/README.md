# Standard math goldens

The current surface consists of `std::math::Constants`, `std::f64::Limits`,
`SinCos` and `ExponentParts`. Numerical functions and new representation helpers
are not implemented yet. See the [contract](../../../docs/language/MATH.md).

`math.golden.toml` owns all sources here. The constants program imports the
provider under `cases/`, generated from the independent retained oracle data.
It checks every constant's exact bits/type, including NaN encoding and signed
limits. Run `make math-reference-test` to check that provider is current;
regeneration instructions live in the [oracle README](../oracles/standard_math/README.md).

The result program checks public final fields, explicit and synthesized copies,
whole-value assignment, value parameters/results, nested inline fields, static
initialization dependencies and preservation of zero/signaling-NaN bits. The
primitive-only probe supports emitted-code inspection without assertion-library
failure paths. Negative cases reject namespace-class construction, static/field
replacement and unsigned exponent construction. Default, optimization-none and
reachability-disabled variants exercise ordinary static and inline lifecycle.
No math intrinsic or external aggregate ABI is used.

```sh
make golden-filter GOLDEN_FILTER='standard_math/**'
```

To inspect static activation and allocation references without assertion failure
paths, emit the primitive-only probe in each MIR profile:

```sh
target/golden/skac tests/golden/standard_math/inline_probe.ska --emit asm -o /tmp/math-inline.s
target/golden/skac tests/golden/standard_math/inline_probe.ska --mir-optimization none --emit asm -o /tmp/math-inline-none.s
```

The reachable assembly should reference no `ska_rt_alloc`, `ska_rt_free` or
math-runtime helper. Its static-init trace contexts should name only
`Constants.pi`, `Limits.min_positive_subnormal` and `Limits.min_normal_exponent`.
This checks these values use the existing field-grained activation path;
reachability-disabled goldens separately check the complete declared surface.

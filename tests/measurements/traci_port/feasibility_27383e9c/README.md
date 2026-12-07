# Traci feasibility probes

Recorded on 2026-12-07 against Skald `27383e9c`. These small capability probes
support the [port assessment](../../../../docs/roadmaps/TRACI_PORT_FEASIBILITY.md);
they do not implement a renderer or measure throughput. No sibling repository
is required to reproduce them. Generated assembly, executables and images stay
outside the repository.

From the repository root, build the compiler and runtime if needed:

```sh
cargo build --locked --profile golden -p skac
make runtime
```

## Scalar math ABI and link boundary

```sh
mkdir -p /tmp/skald-traci-feasibility
target/golden/skac tests/measurements/traci_port/feasibility_27383e9c/math_probe.ska --emit asm -o /tmp/skald-traci-feasibility/math_probe.s
cc -x assembler /tmp/skald-traci-feasibility/math_probe.s -x none build/runtime/libskald_runtime.a -lm -o /tmp/skald-traci-feasibility/math_probe_libm
/tmp/skald-traci-feasibility/math_probe_libm
```

Observed exit code: zero. Exact stdout:

```text
3.0
0.0
1.0
0.0
0.0
8.0
1.0
0.0
-2.0
```

Normal executable compilation of the same source, without `--emit asm`, was
also attempted. It failed at link time with undefined references to all nine
externs (`sqrt`, `sin`, `cos`, `tan`, `acos`, `pow`, `exp`, `log`, `floor`).
The positive result establishes the current scalar call ABI, while the negative
result establishes that the normal driver does not yet supply libm linkage.
This is a smoke test, not a numerical accuracy or edge-case suite.

## Inline values, shared polymorphism, cloning, vectors and PPM

```sh
target/golden/skac tests/measurements/traci_port/feasibility_27383e9c/value_probe.ska -o /tmp/skald-traci-feasibility/value_probe
/tmp/skald-traci-feasibility/value_probe > /tmp/skald-traci-feasibility/value_probe.ppm
python3 - <<'PY'
from pathlib import Path
data = Path('/tmp/skald-traci-feasibility/value_probe.ppm').read_bytes()
assert data == b'P6\n1 1\n255\n\xff\x00\x00', data
print(data.hex(' '))
PY
```

Observed compile/run exit codes: zero. Internal assertions verify that an
explicit shape clone mutates independently of its prototype, and that a copied
`Vec<shared Shape>` still addresses the same child allocation. This exercises an
inline vector operator result, inline field copying, shared interface returns
and mutable dispatch through a collection getter.

The byte assertion verifies a one-pixel red binary P6 image, including a byte
above ASCII and two zero bytes. Observed hex:

```text
50 36 0a 31 20 31 0a 32 35 35 0a ff 00 00
```

## Host rounding compatibility observation

A separate local Java/libm probe observed:

| Operation | Result |
| --- | ---: |
| Java `Math.round(-0.5)` | 0 |
| Java `Math.round(0.5)` | 1 |
| Java `Math.round(Double.NaN)` | 0 |
| Java `(long) Double.POSITIVE_INFINITY` | 9223372036854775807 |
| libm `round(-0.5)` | -1.0 |
| libm `round(0.5)` | 1.0 |

This explains why the predecessor's C-round wrapper cannot be assumed to
preserve Java checker-pigment behavior. It does not propose changing Skald's
existing checked cast semantics.

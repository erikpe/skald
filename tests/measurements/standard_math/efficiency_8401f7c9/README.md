# Scalar math emitted-code and performance acceptance

Captured 2026-12-10 against compiler/library baseline `8401f7c9`, with uncommitted
measurement tooling and the shared runtime-build-identity fix. No math library,
compiler or runtime implementation changed for this capture. Both
[run-a](run-a/report.json) and [run-b](run-b/report.json) retain complete reports,
source inputs and gzip-compressed original/bridged/probe/C assembly. No native
executables are retained. The benchmark bridge remains validation machinery,
with kernel preservation checked on replay; it is not a production ABI.

Structural acceptance passes in default and optimization-none profiles, with
runtime tracing enabled and omitted:

- All 12 direct abs/copy-sign/signum/sqrt and classification/sign probes are
  call-free, including baseline native square root.
- All 29 direct scalar runtime probes have exactly one corresponding prefixed
  runtime call and no public wrapper call.
- Transitive sine/cosine and exponent-parts construction/cleanup contain no
  Skald allocator/free calls. The sine/cosine path has exactly two scalar
  runtime paths. Dynamic measurements record zero Skald allocations in all
  kernels and controls; each binary separately demonstrates one counted
  allocation in its positive control.
- Direct sine calls its runtime adapter. The function-value kernel retains a
  register-indirect call, with an ordinary callable wrapper behind it.

The eight kernels cover dynamic loops, a dependent chain and mixed composition.
Before timing each workload, the strict C reference and both Skald profiles
produce identical consumed bit checksums, including zero-iteration controls.
Each capture retains 144 such validation rows and 720 timed rows: eight kernels,
three seeds, five repeats, two iteration counts (0 and 200,000), three products.
Checksums agree on every timed row too. These same-host bit matches establish
workload equivalence; [independent numerical qualification](../../../golden/oracles/standard_math/COMPLETE_NUMERICAL_AUDIT.md)
remains the numerical authority. C against the same libm is not an independent
accuracy oracle.

The host is an AMD Ryzen 7 7800X3D, Linux x86-64 under WSL2, glibc 2.39,
GCC 13.3.0. Reports retain the exact host, compiler executable/runtime archive
hashes, full runtime build configuration (including strict math flags and `-lm`),
C flags, input/source/harness hashes and dirty baseline identity. C uses `-O2`,
`-fno-fast-math`, `-ffp-contract=off`, `-fno-math-errno`,
`-fno-tree-vectorize`, `-march=x86-64 -mtune=generic` and disabled builtins for
sin/cos/hypot/fma. Disabling errno matches Skald's unexposed errno policy; it
permits native sqrt. Disabling sin/cos builtins prevents C from silently using a
nonstandard combined sincos routine. Paired and integer-power C helpers are
noinline. Both implementations retain the specified integer-power sequence.
There is no fast-math, new ISA requirement or broad inliner dependency.

Representative medians below use the first retained seed, 200,000 iterations,
and five samples. Times are milliseconds, including the loop/checksum work;
no baseline subtraction is applied. The ratio range covers all three seeds in
both captures, default Skald divided by C.

| Kernel | C A / B | Default A / B | Optimization-none A / B | Default/C range |
| --- | ---: | ---: | ---: | ---: |
| Baseline | 0.156 / 0.157 | 0.436 / 0.437 | 0.440 / 0.444 | 2.79–2.87 |
| Cheap primitives | 0.352 / 0.356 | 1.105 / 1.120 | 1.119 / 1.113 | 3.10–3.16 |
| Direct sine | 1.255 / 1.261 | 1.383 / 1.429 | 1.377 / 1.392 | 1.09–1.42 |
| Indirect sine | 1.501 / 1.234 | 1.573 / 1.552 | 1.572 / 1.549 | 1.05–1.76 |
| Dependent sine | 1.189 / 1.200 | 1.577 / 1.877 | 1.579 / 1.596 | 1.30–1.56 |
| Sine/cosine pair | 2.827 / 2.811 | 4.458 / 4.491 | 4.476 / 4.575 | 1.46–1.60 |
| Mixed | 3.527 / 3.810 | 4.725 / 4.773 | 4.728 / 5.189 | 1.24–1.34 |
| Integer power (-3) | 0.313 / 0.313 | 1.703 / 1.697 | 1.704 / 1.720 | 5.28–5.45 |

Raw reports include every sample, median absolute deviation and extrema. The host
was not pinned or frequency-controlled; scheduling, cache/libm dispatch and WSL
noise remain. In particular indirect-sine C and dependent-sine default vary
between captures. These are reviewable observations, not statistically isolated
per-operation latency, an attribution of every nanosecond, or a portable ratio
guarantee. Zero-iteration samples expose the fixed timer/call floor. Timings omit
runtime tracing; structural evidence separately covers trace-enabled emission.

The static kernel bodies explain material costs without claiming that instruction
counts determine timings. Counts exclude callees, include frame/transfer code,
and count explicit stack-memory operands rather than every implicit push/pop.
Values below are default Skald versus C; optimization-none profiles and complete
mnemonic/callee inventories are in each report.

| Kernel | Instructions Skald / C | Stack operands Skald / C | Body bytes Skald / C |
| --- | ---: | ---: | ---: |
| Baseline | 48 / 23 | 24 / 0 | 210 / 97 |
| Cheap primitives | 113 / 47 | 30 / 0 | 515 / 212 |
| Direct sine | 51 / 42 | 26 / 2 | 222 / 148 |
| Indirect sine | 62 / 47 | 30 / 3 | 272 / 180 |
| Dependent sine | 39 / 24 | 21 / 0 | 155 / 72 |
| Sine/cosine pair | 56 / 44 | 28 / 2 | 246 / 156 |
| Mixed | 67 / 55 | 33 / 10 | 303 / 221 |
| Integer power | 57 / 37 | 27 / 0 | 249 / 140 |

The complete linked binaries are 18,376 bytes C, 32,672 default and 40,864
optimization-none in the first capture. These include different retained helper
sets, runtime support, entry points and metadata, so kernel/callee sizes are the
useful local comparison rather than attributing the full difference to math.

The baseline's frame traffic already costs about 2.8 times C. Cheap primitives
add checked integer selection/carriers, while retaining the required call-free
native paths. Native libm kernels add ordinary runtime adapter and preservation
costs; the indirect variant additionally calls the addressable Skald wrapper.
The paired kernel calls ordinary `sin_cos` plus an empty inline finalizer; the
callee constructs its inline result through the ordinary constructor. C returns
its pair in floating registers whereas Skald uses its ordinary destination ABI.
There is no heap allocation, but constructor, cleanup and transfer work remains.
The power callee has 84 instructions, 31 explicit stack operands and one
unreachable checked-shift panic path versus C's 21 instructions, zero stack
operands and zero calls. Both contain one division and two multiplies in their
static bodies. These explain concrete sources of overhead; this evidence does
not isolate the cost of each instruction or promise a follow-up speedup.

The [discoveries record](../../../../docs/roadmaps/STANDARD_MATH_DISCOVERIES.md)
bounds follow-ups for primitive loop/frame traffic, checked selection and shift
proofs, and trivial inline cleanup. They need general checked compiler work,
not special math identities or unchecked source helpers. No bounded structural
violation required a library/compiler change. Material costs remain explicitly
recorded for review; acceptance means the frozen structural rules pass and the
costs are visible. The design specifies no universal C/Skald timing threshold.

Reproduce using the [owned procedure](../../../benchmarks/standard_math/README.md):

```sh
make math-benchmark MATH_BENCHMARK_ARGS='--output build/measurements/standard-math/run-a --captured-on 2026-12-10'
make math-benchmark MATH_BENCHMARK_ARGS='--output build/measurements/standard-math/run-b --captured-on 2026-12-10'
make math-benchmark-check
```

Offline replay checks hashed artifacts, unchanged bridge instructions, both
trace modes' probe rules, C/kernel structural profiles, run order/completeness,
positive allocation controls, zero measured allocations, matching checksums and
recomputed timing summaries. Fresh measurements replace neither this historical
record nor its input set automatically. Changes to the workload/protocol require
a new reviewed record and updated ownership/tests.

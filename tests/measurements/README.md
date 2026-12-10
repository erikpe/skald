# Retained measurement inputs and evidence

[`traci_port/feasibility_27383e9c/`](traci_port/feasibility_27383e9c/README.md)
retains executable capability probes for the Traci port assessment: scalar
libm linkage, inline values, shared interface cloning, collection semantics and
binary PPM output. These are feasibility evidence, not throughput benchmarks.

[`local_mir_redundancy.toml`](local_mir_redundancy.toml) configures the opt-in
[final-MIR opportunity census](../../docs/development/MIR_REDUNDANCY_MEASUREMENT.md).

[`low_level_compiler/pre_migration_9e3cebb1/`](low_level_compiler/pre_migration_9e3cebb1/README.md)
retains the pre-migration foundation manifest, build attestation, full raw paired
reports, untimed diagnostics/native output and replayed comparison. Reports and
observations use ordinary gzip compression; no executable is checked in.
The [foundation measurement guide](../../docs/development/LOW_LEVEL_COMPILER_MEASUREMENTS.md)
owns the reviewed results, qualification limits and rebuild/comparison commands.

[`low_level_compiler/adoption_ad06_no_go_ab1b6f41/`](low_level_compiler/adoption_ad06_no_go_ab1b6f41/README.md)
retains the adoption candidate's semantic failures, corrected smoke, exact build
patch and bounded large-CFG preflight. It records a diagnostic no-go and cannot
be replayed as a qualifying paired comparison.

[`low_level_compiler/baseline_emission_cleanup_be04_3c3484e8/`](low_level_compiler/baseline_emission_cleanup_be04_3c3484e8/README.md)
retains the two-workload BE04 structural checkpoint against the preserved
legacy compiler. It includes two compressed paired reports, replayed comparison,
exact provenance, emission counts, and the residual ownership decision.

These are durable records, not benchmark runs in the ordinary test gate.
Their integrity and protocol replay are checked by `make measurement-support-test`.

[`low_level_compiler/register_allocation_ra09_192d768d/`](low_level_compiler/register_allocation_ra09_192d768d/README.md)
retains the RA09 private register-allocation pilot. It contains the exact
manifest and source/build attestations, two qualifying reversed-order reports,
comparison replay, attributed checkpoint, and stronger fixed RA11 thresholds.

[`low_level_compiler/register_allocation_ra11_87351860/`](low_level_compiler/register_allocation_ra11_87351860/README.md)
retains the RA11 full-corpus adoption decision. It combines the 21-configuration
foundation corpus with the representative allocator pilot, preserves both
reversed-order reports and exact build/harness provenance, replays the immutable
RA09 thresholds, classifies all stack storage, and authorizes the RA12 go branch.

[`panic_runtime_trace/compact_ct01_8a8f6dda/`](panic_runtime_trace/compact_ct01_8a8f6dda/README.md)
retains the initial checked-emitter enabled/omitted baseline with raw timings
and separate compiler-owned trace recipe and allocator-transfer counts.

[`panic_runtime_trace/compact_ct04_b2fd506d/`](panic_runtime_trace/compact_ct04_b2fd506d/README.md)
retains the compact direct-cell endpoint, including repeated enabled/omitted
samples, exact focused instruction deltas, size changes, and build provenance.

[`standard_math/`](standard_math/README.md) retains strict C/Skald scalar math
acceptance evidence, both MIR profiles, code/call/allocation facts and repeated
consumed-result timings. `make math-benchmark-check` replays it offline in the
ordinary test gate; fresh timing capture is opt-in.

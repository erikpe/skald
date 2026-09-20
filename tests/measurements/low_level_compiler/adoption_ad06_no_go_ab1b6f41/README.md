# AD06 foundation cost no-go evidence

This bundle records the 2026-09-20 cost-checkpoint no-go for candidate revision
`ab1b6f41`. It is diagnostic evidence, not a qualifying two-pair foundation
comparison.

`ad06c-corrective-handoff.json` appends the subsequent owner diagnosis and
bounded successful preflight without changing that historical decision. The
checked candidate completed the same large-CFG workload after placement checking
adopted sparse states, deterministic worklist propagation and immutable relation
indices. Its temporary phase probe was used only in an isolated tree and is not
part of production source. AD06R still owns the fresh qualifying comparison.

The initial semantic smoke exposed incorrect shared-array element placement in
the process-argument path. After that correction, the smoke passed. The first
full capture then exposed stale scalar-check evidence when array-length lowering
expanded a guard block. Both defects have focused regressions and their exact
candidate corrections are retained in `candidate-corrections.patch`.

After both corrections, a bounded preflight of
`compile/many-modules-large-cfg` reached backend emission but did not finish
within the configured ten-minute limit. GNU `time` observed 568.85 seconds and
2,438,568 KiB peak RSS before status 124; the preserved legacy compiler
completed the same command in 1.75 seconds with 74,236 KiB peak RSS. This is a
lower bound of 325.05 times the wall time and 32.85 times the memory. Repeated
qualifying captures were therefore not started.

`build-record.json` records both compilers, the byte-identical runtime, the
toolchain, and the three candidate hashes used while correcting the semantic
failures. `preflight.json` records the bounded comparison. The compressed files
retain the original failed semantic smoke, corrected smoke, and failed first
full-capture records. `index.json` hashes every retained input.

Production remains on direct lowering. The active adoption roadmap schedules
backend-emission scalability correction and a fresh two-pair cost checkpoint
before production adoption.

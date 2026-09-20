# AD06R Low-Level Compiler Adoption Evidence

This bundle records the AD06R **go with explicit transitional tradeoffs**
decision for candidate revision `7c837d6e`. It does not claim that the checked
pipeline is already optimized. It establishes that the complete candidate is
semantically compatible, practical to collect, and suitable as the stable
architecture on which the remaining performance work can proceed.

Two independent full captures cover all 21 foundation configurations with one
warmup, 15 compile samples and 31 native samples per role and workload. They
used reversed starting orders on CPU 14:

- `pair-z8t2qwyh`, starting with the preserved legacy compiler;
- `pair-eu7e3bsn`, starting with the checked candidate.

Both use the preserved clean implementation-baseline compiler from
`2e7e3a42`, the final AD06C candidate plus the exact `candidate.patch`, Rust
1.97.1, the same runtime and standard library, and the frozen foundation
manifest. Every expected native observation, trace policy, deterministic
artifact, input identity and compatibility check passed. The comparator has no
compatibility or validity issues and reports `review-required` because the
candidate's measured baseline costs cross review limits.

One short native timing was inconclusive in the full pairs. Independent subset
captures `pair-nfdxn3pf` and `pair-xhjtnova`, with 101 native samples per role,
resolve it within review limits. These subset reports resolve only that noisy
metric; they do not replace the two qualifying full captures.

The accepted costs are recorded in `decision.json`:

- checked planning, lowering, selection, placement, verification and closure
  increase compile time and peak RSS; future phase profiling and local work or
  memory reductions own this cost without weakening independent checks;
- baseline placement gives selected values stack homes and emits more explicit
  transfers, increasing native time and text size; LA06 register allocation
  and copy coalescing own this transition cost;
- the same baseline policy creates larger frames and more direct frame traffic.
  Re-extraction from the exact captured assemblies found every function
  supported, no frame-limit failure, and maxima of 167,160 candidate bytes
  versus 10,472 legacy bytes.

The frame re-extraction corrected the measurement parser to recognize compact
GNU `.type name,@function` directives and the canonical split
`mov rsp, rbp; pop rbp` epilogue used by candidate assembly. `frame-review.json`
hashes the exact analyzed assemblies and records the complete review. Capture
time's unsupported frame fields are not treated as evidence; the retained
reanalysis is.

Two candidate defects discovered before qualification were fixed and retained
as regressions: shared optional boxes now use their planned payload type, and
resource closure retains transitive nested-array lifecycle artifacts plus
literal backing arrays. The failed nested-ownership and generic-vector records
preserve that diagnostic history. `full-smoke.json.gz` records the subsequent
successful complete-corpus preflight.

`index.json` hashes every retained record. `build-record.json` ties the binary
and candidate patch to their source, toolchain, runtime and manifest.
`comparison.json` and `resolution-comparison.json` replay from their compressed
reports. `decision.json` enumerates each repeated review regression and assigns
its cause, architectural effect and owner. Large repeated assemblies and
executables remain in ignored measurement storage; the retained reports,
hashes, observations and frame review are sufficient for review and replay.

This go decision permits AD07 to change the production facade. It does not
permit a fallback, weaken verification, claim optimized code, or close LA06.

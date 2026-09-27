# Verified true-successor fallthrough

Baseline: committed `62ee8ba819ea0f86e8c698ad65e469b4b7aac037` in a detached
worktree. Candidate: the working-tree renderer change on that commit. Both
capture executables used Rust 1.97.1 and the `golden` profile; their SHA-256
hashes were `69405dc3ae4cd35aedb86b28a2a9490c38e14740228ffca208f925a7be812826`
and `c319aa99db9da480dd3e9b34991f4b645b265ef8f9ecc9d1e67d51d14c0264ac`.
Both sides compiled the eight cases and trace policies frozen by the
[`immediate_eligibility` example](../../../../crates/skald-compiler/examples/immediate_eligibility.rs).
The assembly was linked with the same `libskald_runtime.a` (SHA-256
`4b321ca197cf0d672ea0ffaf60529619725346e1c46612b2c52d490a540969a8`)
using Ubuntu `cc` 13.3.0. Assembly and binaries were generated under `/tmp` and
are not retained in this record.

To repeat the capture, build that example from the baseline commit and the
candidate tree with separate Cargo target directories. Run each executable
with `<source-root> <assembly-output-directory>` and redirect its typed metrics
TSV. Link the eight resulting `.s` files using the existing
[`capture_binaries.py`](../integer_immediate_xi01_880ad06e/capture_binaries.py)
with the same runtime archive. Count full-line `jmp`, `je`, and `jne` mnemonics
in each assembly file; use the linked executable's ELF `.text` bytes and the
`PhysicalRealization` `instructions` metric. The exact result is in
[`comparison.tsv`](comparison.tsv).

The new renderer replaces a terminal `jne true; jmp false` pair only when
`true` is the next emitted block. All eight cases have one fewer `jmp` and
`jne` per inverted pair and one additional `je` per pair. Verified physical
instruction counts are unchanged. ELF `.text` shrinks in six cases: 192 bytes
for trace-omitted scalar calls, 176 with traces, 16 for the allocation pilot,
96 for vector growth, 480 for the primitive operator profile, and 4,064 for
VM modules. The two small range binaries have unchanged `.text` section sizes
as branch encodings and section padding offset the removed jumps. Every
baseline/candidate binary pair had identical exit status, stdout SHA-256, and
stderr SHA-256 when run under the same timeout. Status 1 in three cases is the
existing workload result, not a new failure. Short process-start-dominated
runs do not establish a runtime speedup; this change claims only a measured
machine-text reduction and behavioral parity.

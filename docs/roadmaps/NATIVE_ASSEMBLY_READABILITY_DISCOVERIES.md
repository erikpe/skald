# Native Assembly Readability Discoveries

Status: one deferred follow-up after the completed
[native assembly readability roadmap](../archive/NATIVE_ASSEMBLY_READABILITY_ROADMAP.md).

## D01 — Preserve integer meaning in data initializers

The checked plan currently turns the literal backing's immortal count and
length, trace-context string lengths, and trace-location line and column into
little-endian `DataInitializerFact::Bytes` in
[`planning/resources.rs`](../../crates/skald-compiler/src/backend/planning/resources.rs).
The physical renderer can therefore print only numeric `.byte` lines even
though each field is a single 64-bit value. In the maintained AoC 2025 day 10
part 2 witness, these lines remain the main unreadable part of otherwise
inspectable literal and trace objects.

**Likely owner:** checked plan and LIR data-initializer models, their validators,
and target data rendering. **Priority:** low; readability only, with no known
runtime or object-size cost. **Implementation boundary:** introduce a typed
fixed-width integer initializer where the producer knows a field is an integer,
carry that meaning through verification, and render it as `.quad` on x86-64.
Keep arbitrary eight-byte payloads as bytes. Compare assembled sections and
relocations against the current output, including `u64::MAX`, zero, and large
lengths. Address target byte order explicitly before reusing the initializer
on another architecture.

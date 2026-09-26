# Native Assembly Readability Design Proposal

Status: accepted and frozen on 2026-09-26; implementation pending in the
[native assembly readability roadmap](NATIVE_ASSEMBLY_READABILITY_ROADMAP.md).
Source assessment: `02d605a7`. This proposal concerns the production x86-64
checked backend after register allocation. The existing
[backend contract](../compiler/BACKEND.md#symbols-and-process-entry) keeps
private symbol spelling outside the language and ABI contract.

## Purpose

Make generated assembly useful for inspecting control flow, source ownership,
and literal data without reconstructing compiler-internal IDs by hand. The
former direct emitter produced readable source-derived labels, indented
instructions, and printable strings. The checked emitter currently produces
numbered callable/data symbols, block labels containing hex-encoded Rust debug
identities, unindented instructions, uppercase memory-size keywords, and
decimal `.byte` directives even for ordinary text. The goal is a coherent
presentation for the new architecture, not a byte-for-byte recreation of the
old output.

Assembly remains a deterministic, assembler-ready product of verified physical
code and exact artifact closure. This work must not change selected LIR,
allocation, frame planning, physical instructions, relocation meaning or addends,
reachable artifacts, ABI-visible names, or executable data bytes.

## Current ownership and constraints

| Concern | Current owner | Consequence for this design |
| --- | --- | --- |
| Whole-program names | [`physical/program/mod.rs`](../../crates/skald-compiler/src/backend/x86_64_sysv/native/physical/program/mod.rs) assigns local callable/data names from sorted artifact IDs | A readable name needs a unique, deterministic mapping for every artifact, including helpers and specializations. |
| Callable and data text | [`physical/program/render.rs`](../../crates/skald-compiler/src/backend/x86_64_sysv/native/physical/program/render.rs) renders verified bodies and data | Whitespace, directives, block labels, and byte presentation belong here. Its current block-label prefix hex-encodes `Debug` text, not a hash. |
| Instruction spelling | [`physical/format.rs`](../../crates/skald-compiler/src/backend/x86_64_sysv/native/physical/format.rs) formats typed physical instructions | Keyword case, memory-expression spacing, and zero displacements are presentation rules; typed instructions remain authoritative. |
| Source descriptions | Final MIR declarations and existing [trace naming](../../crates/skald-compiler/src/backend/x86_64_sysv/trace_projection/names.rs) know source callable names | Any source annotation must be supplied through a narrow borrowed naming projection, not through AST/HIR access or a string parsed from emitted assembly. |
| Output consumers | Assembler, native tests, measurement captures, and inspection tooling | Exact assembly text can change, but assembler acceptance, determinism, native behavior, and deliberately textual tests must be reviewed. Historical measurement files stay frozen. |

The renderer streams callable fragments before whole-program closure. Naming
facts needed for a callable must therefore be fixed before its fragment is
written. Do not make physical verification depend on names or comments.

## Proposed rendering policy

### Structure and instruction text

- Put a blank line before each callable and between data objects. Leave labels
  and section directives at the left margin; indent instructions and data
  initializer directives consistently. Avoid blank lines inside a basic block.
- Use lowercase Intel size keywords (`qword ptr`, etc.) and consistent spaces
  around address arithmetic. Elide a zero address displacement, except where
  the assembler requires it. Do not rewrite an instruction to obtain prettier
  text.
- Keep function and block labels visually distinct. Use a short block label
  formed from an already unique callable symbol plus its physical block ID;
  do not encode Rust `Debug` output into assembler identifiers. Apply one
  label formatter to definitions and every jump reference.
- Optionally annotate a function with a concise source display name, or a
  generated-helper family when available. Comments are explanatory metadata;
  source identity and typed artifact keys remain authoritative. Do not infer
  register or stack-slot meanings after allocation.

Illustrative style only (names and exact spelling are subject to the decisions
below):

```asm
# std::io::_next_read_capacity (source function 11)
.type .Lska_fn_std_io_next_read_capacity_11, @function
.Lska_fn_std_io_next_read_capacity_11:
.Lska_fn_std_io_next_read_capacity_11_b0:
    mov rax, qword ptr [rbp - 8]
    jne .Lska_fn_std_io_next_read_capacity_11_b2
```

### Symbols and source context

Prefer a readable *display stem* plus a canonical unique suffix for source
callables. Normalize or escape punctuation into the assembler's safe local
symbol alphabet and bound the stem length. The suffix must disambiguate
overloads, generic applications, generated variants, and equal display names;
the complete artifact identity, not the display text, selects references.
Runtime and external linker symbols, `main`, and target-private namespace
rules remain unchanged. Generated helpers and data should receive short
category/family stems with unique suffixes where that meaning is available;
otherwise retain a compact indexed name. A source comment can carry a richer
name than is suitable for a linker symbol.

Construct the naming projection once from verified final-MIR and closed-plan
facts at the target orchestration boundary, then pass only the required
read-only facts to the physical program builder. Do not teach the renderer to
traverse MIR, add names to selected or physical IR solely for printing, or
reuse runtime-trace strings as unique assembler identifiers. Source comments
must escape newlines and assembler comment characters safely. If this narrow
projection proves disproportionate, pause the naming task and revise this
design explicitly; do not silently replace the accepted symbol scheme with
comments alone.

### Literal and object data

Emit `.ascii` for printable byte runs only when an exact, unambiguous GNU
assembler escape encoding is available. Keep `.byte` for binary or awkward
sequences and `.zero` for zero fills. This is a byte-for-byte representation
change, not a text/UTF-8 assumption: embedded NUL, quote, backslash,
non-ASCII bytes, adjacent digits after escapes, and section relocations must
round-trip exactly. Prefer a small deterministic escaping rule over a broad
string-classification mechanism. Group object declarations so labels,
initializers, and their references can be inspected easily.

Object `.type @object` and `.size` metadata may improve disassembly and symbol
inspection, but it changes ELF metadata. Defer it to a separate, explicitly
validated object-contract task if later inspection shows sufficient value. Function `.p2align 4`
from the old emitter changes layout and potentially runtime behavior; it is
outside this readability design unless separately justified by measurement.

## Frozen decisions

| Concern | Accepted choice |
| --- | --- |
| Source callable presentation | Use a bounded semantic stem plus a canonical unique suffix from typed identity. Add a richer escaped comment only where it clarifies the name. Verify methods, specializations, static lifecycle, and generated callables at the naming boundary. |
| Generated/data symbols | Use a category or helper-family stem when an existing checked fact supplies one; otherwise use a compact deterministic ID. Never encode generic `Debug` text. |
| Block labels | Derive them from the unique callable symbol and physical block ID. Check label length and use one formatter for definitions and references. |
| Source locations | Omit location comments unless a reliable narrow fact is already available. Instruction-level `.file`/`.loc` needs a separate debug-info design. |
| Printable bytes | Use `.ascii` only for provably safe byte runs; fall back to `.byte` for everything else. Prove exact assembled bytes. |
| Data object ELF metadata | Defer `.type @object` and `.size` to a separately justified and validated task. |
| Function alignment | Keep current behavior. Measure any future alignment change independently. |

The source-naming projection is the design's main feasibility checkpoint. If
unique names cannot be formed from narrow checked inputs without expanding
phase dependencies, stop and revise the accepted contract before emitting a
partial second naming authority.

## Validation and boundaries

The future roadmap should stage local formatting separately from naming
projection and data rendering, then end with cumulative output review. Each
stage should test representative physical instructions, source and generated
symbols, branches, literal bytes, and deterministic output in the owning
backend suite. Assemble the result and compare object section bytes and
relocation targets and addends for fixed witnesses before and after
presentation-only changes, normalizing intentionally renamed private symbols.
Run relevant native and golden tests, followed by the repository `make check` gate. Compare large
generated assembly for readability and label length without treating the
textual `.s` size as executable `.text` size.

No change to function alignment, machine-code optimization, unwind/debug
information, or instruction-to-source mapping is required for success. Those
may be designed later with their own correctness and performance evidence.

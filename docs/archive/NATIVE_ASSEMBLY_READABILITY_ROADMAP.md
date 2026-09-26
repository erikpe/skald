# Native Assembly Readability Roadmap

Status: complete; NR01–NR05 delivered and cumulatively reviewed.
Implementation baseline: `d6bce786` (accepted readability design and roadmap),
the last commit before NR01 implementation. The user commits locally between
most PR-sized tasks; inspect history as well as the working tree at each task.
Accepted and frozen design:
[native assembly readability](NATIVE_ASSEMBLY_READABILITY_DESIGN_PROPOSAL.md).
Parent contract:
[x86-64 backend symbols and entry](../compiler/BACKEND.md#symbols-and-process-entry).

Make checked-backend GNU assembly easier to inspect while preserving the
verified physical program, executable bytes, relocation meaning, ABI-visible
symbols, and deterministic output. The roadmap changes presentation at the
target renderer and a narrow target-local naming projection. It does not
recreate the retired direct emitter.

## Scope and invariants

- Preserve exact typed artifact identity and closure. Names and comments never
  become verifier inputs, relocation authority, or source-language semantics.
- Keep external/runtime linker names and `main` unchanged. Private names must
  be unique and deterministic across reordered construction and processes.
- Assemble byte-exact literal data; retain `.byte` for arbitrary binary data.
  Do not infer UTF-8 or append terminators.
- Keep selected LIR, register allocation, frame planning, physical instructions,
  section policy, function alignment, and ABI behavior unchanged.
- Defer data-object `@object`/`.size` metadata, unwind directives,
  instruction-level source mapping, and performance tuning to separately
  justified work.
- Update living backend/inspection guidance when emitted presentation changes.
  Leave historical measurement bundles frozen. Compare object sections and
  relocation targets after normalizing intentionally renamed local symbols.
- Use maintained source fixtures and phase-owned tests; user-provided
  `test_solver*.s` files are comparison examples, not roadmap-owned fixtures.
- Record additional opportunities in
  [native assembly readability discoveries](../roadmaps/NATIVE_ASSEMBLY_READABILITY_DISCOVERIES.md)
  only if a substantial independent issue is found.

## Progress

- [x] NR01 — Normalize physical assembly layout and operand spelling
- [x] NR02 — Project source and generated-callable display names
- [x] NR03 — Adopt readable private symbols and compact block labels
- [x] NR04 — Render printable data without changing bytes
- [x] NR05 — Review the cumulative output and close

## PR-sized implementation sequence

### NR01 — Normalize physical assembly layout and operand spelling

**Purpose:** make the local presentation rules consistent without changing
symbol names, instruction selection, or data representation.

- [x] Indent instructions and data directives, separate callables and objects
  with blank lines, and retain unindented labels and section directives.
- [x] Use lowercase Intel size keywords, consistent address-expression spacing,
  and omit zero displacements only where assembler syntax permits.
- [x] Update exact-text assertions to state intentional formatting contracts;
  do not weaken assembler or native-behavior tests to accommodate string churn.
- [x] Update living assembly inspection guidance for the accepted style.

**Tests:** focused formatter/program tests for every size and address form,
assembler acceptance and native execution of representative fixtures,
deterministic output, `make compiler-test`, `make static-check`,
`make docs-check`, and `git diff --check`.

**Exit criteria:** emitted assembly has consistent layout and lowercase
operands; fixed witnesses assemble to equivalent instructions and data, with
unchanged names and relocation meaning.

**Implementation record (2026-09-26):** the physical renderer now separates
callables and data objects, indents instruction and initializer lines, prints
lowercase Intel size keywords and spaced addresses, and omits legal zero
displacements. Exact-text byte assertions follow the new indentation. Focused
formatter and published-assembly tests, `make compiler-test`, `make static-check`,
and `make check` pass (650 golden cases). Compiling the maintained AoC 2025
day 10 part 2 source before and after NR01 produced byte-identical ELF objects
and relocation output. No symbol spelling, data bytes, or section policy changed.

### NR02 — Project source and generated-callable display names

**Purpose:** give the naming owner useful checked descriptions without
putting source traversal or renderer-only fields into physical IR.

- [x] Derive one read-only target-local display projection from verified
  final-MIR and closed-plan identities before callable fragments are written.
- [x] Cover functions, methods, overloads, generic applications, static
  lifecycle, generated helpers, entry, and data categories where a checked
  description is already available.
- [x] Escape and bound display text; emit concise function comments only when
  they add information. Do not invent post-allocation register or slot names.
- [x] Prove that trace policy, missing source text, and reordered construction
  cannot change typed artifact selection or introduce duplicate descriptions.

**Tests:** focused projection tests for collisions, punctuation, long names,
specializations, generated families, missing source context, and deterministic
cross-process output; assembler acceptance; `make compiler-test`,
`make static-check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** every retained callable has a deterministic bounded display
fact or explicit compact fallback, and no backend source query or mutable
product has been widened solely for rendering. If this boundary cannot meet
those conditions, stop and revise the frozen design before NR03.

**Implementation record (2026-09-26):** target orchestration now projects
bounded, escaped source and generated descriptions from verified final MIR and
closed catalog identities before streaming physical fragments. The renderer
receives only descriptive text and emits comments for source callables,
generated families, entry/coordinators, and data categories. Missing source
context uses an explicit compact fallback; existing private and external
symbols are unchanged. The source-name logic is shared with trace projection
without making trace policy authoritative for assembly names. Focused tests
cover collisions, punctuation, long names, fallback, generated/data comments,
trace-policy independence, assembler acceptance, and cross-process output.
Maintained generic-specialization and static-lifecycle witnesses also emit
recognizable names and assemble. `make check` passed (650 golden cases),
and stripping the new comments from the generic witness produced a
byte-identical object. `git diff --check` passed.

### NR03 — Adopt readable private symbols and compact block labels

**Purpose:** use the accepted display facts for inspectable labels while
retaining exact typed-reference and local-symbol behavior.

- [x] Assign private callable/data symbols from bounded semantic or category
  stems plus canonical unique suffixes. Keep external/runtime names and
  `main` unchanged.
- [x] Derive block labels from the unique callable symbol and physical block ID;
  use one formatter for definitions and every branch reference.
- [x] Check assembler-safe escaping, namespace collisions, label-length bounds,
  direct/indirect calls, data relocations, and helper references.
- [x] Update backend symbol guidance and exact-text tests to assert uniqueness,
  identity, and readability rather than the retired numeric spelling.

**Tests:** symbol collision and determinism tests across reordered and
independent-process construction; assembler/linker acceptance, native call and
relocation fixtures, golden corpus, `make compiler-test`,
`make static-check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** all private references resolve to the same typed artifacts,
labels are compact and recognizable, and assembled code/data plus relocation
targets match the pre-naming behavior after local-symbol normalization.

**Implementation record (2026-09-26):** private callable and data symbols now
combine bounded assembler-safe display stems with tagged suffixes from typed
artifact IDs. Block definitions and branch references share one formatter
based on the callable symbol and physical block ID; `main`, runtime, and
external names retain their spelling. Symbol construction rejects private
namespace collisions. Focused tests cover equal stems, punctuation, long
labels, identity families, references, helper/data relocations, trace policy,
assembler acceptance, and cross-process determinism. A maintained generic
specialization produced a byte-identical ELF object before and after renaming;
its longest local label fell from 199 to 64 characters. `make check` passed
(650 golden cases), as did `make msrv-check` on Rust 1.85.0 and
`git diff --check`.

### NR04 — Render printable data without changing bytes

**Purpose:** make literal strings inspectable while retaining arbitrary binary
and relocation correctness.

- [x] Implement one byte-exact quoted-run renderer with conservative `.ascii`
  use and `.byte` fallback for unsafe runs; keep `.zero` and address
  initializers semantically unchanged.
- [x] Cover quote, backslash, controls, NUL, high bytes, escape/digit
  boundaries, empty and long literals, mixed binary/text, and adjacent
  initializers. Prevent implied terminators or accidental byte merging.
- [x] Update data-rendering guidance and any text-shape tests to distinguish
  human-readable output from executable byte content.

**Tests:** table-driven encoder fixtures plus assembler/object-byte and
relocation comparisons; relevant string, trace, data, native, and golden
suites; `make compiler-test`, `make static-check`, `make docs-check`,
and `git diff --check`.

**Exit criteria:** printable bytes appear readably, every binary input still
assembles to identical bytes, and data-object ELF metadata and section policy
remain unchanged.

**Implementation record (2026-09-26):** byte initializers now emit quoted
`.ascii` for printable runs of at least four bytes, with only quote and
backslash escaping; shorter or binary runs retain `.byte`. Runs are bounded
for readable lines. The renderer adds no terminators and leaves `.zero`,
address initializers, ordering, and section policy unchanged. Table-driven
encoder tests and an assembler test compare full object bytes and relocations
against all-`.byte` output. Maintained string and static-initialization
witnesses also produced byte-identical objects before and after this task.
`make check` passed (650 golden cases), `make msrv-check` passed on Rust 1.85.0,
and `git diff --check` passed.

### NR05 — Review the cumulative output and close

**Purpose:** assess the completed presentation as one change, remove
intermediate scaffolding, and archive only a coherent contract.

- [x] Record the implementation baseline and review
  `git diff <baseline>..HEAD` plus staged, unstaged, and untracked work.
  Inspect task commits for temporary aliases, adapters, duplicate formatting
  paths, stale numeric-name assumptions, and leftover test scaffolding.
- [x] Compare representative large generated assembly for source recognition,
  block/data navigation, label length, and literal readability. Verify
  byte-exact assembly and relocation equivalence on maintained witnesses.
- [x] Reconcile accepted design, backend guidance, tests, discoveries, and
  roadmap checkboxes; archive the roadmap and update both roadmap indexes.
- [x] Run the repository `make check` gate from an artifact-free snapshot or
  clean checkout, then inspect the closing diff. Leave committing to the user.

**Tests:** `make check`, focused independent-process determinism and
assembler/object comparisons, documentation links, and `git diff --check`.

**Exit criteria:** the cumulative review finds no residual transition code;
all planned readability improvements are observable, executable behavior is
preserved, validation passes, and the roadmap is archived with its baseline
and endpoint recorded.

**Cumulative review (2026-09-26):** reviewed `d6bce786..aca48769` across
NR01 `71090177`, NR02 `e9826417`, NR03 `25d6e344`, and NR04 `aca48769`,
including their changed-file inventory and current untracked work. The six
untracked `test_solver*.s` examples are user comparisons, not roadmap assets;
none was changed. No temporary alias, duplicate renderer, or retained test
scaffold remains. The only closing source fix makes diagnostic wording in the
shared callable-name helper neutral to its trace and assembly consumers.
The separate typed-integer initializer opportunity is recorded in the
[discoveries](../roadmaps/NATIVE_ASSEMBLY_READABILITY_DISCOVERIES.md).

The maintained AoC 2025 day 10 part 2 witness has recognizable source and
helper names, 64-character maximum local labels, and 90 printable `.ascii`
lines. Compiling and assembling that source and maintained string-values and
static-initialization witnesses at both endpoints produced **byte-identical
ELF objects**, including all sections and relocations.
The independent-process assembly determinism test passed, as did
`make msrv-check` on Rust 1.85.0. `make check` passed from a clean source
snapshot (650 golden cases), followed by final documentation-link and diff
checks. NR05 source and documentation changes remain uncommitted for the
user's closing commit; `aca48769` is the last committed implementation
endpoint.

## Ordering and dependencies

NR01 has no naming dependency. NR02 establishes the narrow descriptive
contract before NR03 changes linker-visible local spelling. NR04 is independent
of source naming but follows it to limit assembly-shape churn during review.
NR05 verifies the complete series against the recorded baseline, including
earlier locally committed tasks. No temporary compatibility alias is planned;
record any introduced bridge here with its removal task and disposition.

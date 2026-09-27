# Codebase Cleanup Audit

Status: actionable audit; A01–A14, A16, A18–A21, A25, A33–A36, A38, and A43
are complete within the scopes recorded below. A09's stage products and owned
publication selection are delivered; its implementation record is the
[archived publication ownership roadmap](../archive/PUBLICATION_OWNERSHIP_ROADMAP.md).
The [completed retrospective](../archive/CLEANUP_RETROSPECTIVE_REVIEW.md#r04--final-acceptance-and-readiness)
records accepted boundaries, explicit narrowing, and prerequisites for further
work. A13's structural-walking boundary and A14's object-view planning design
are fully implemented. Remaining architectural changes need focused designs
and PR-sized tasks.

Audited: 2026-09-09, revision `ad4feb920d4b`.

Skald's most valuable cleanup is to strengthen ownership of decisions and
reduce the number of places that must change together. The repository already
has useful phase facades, stable identities, explicit lifecycle plans,
independent MIR verification, deterministic products, and extensive tests.
Preserve those foundations. A wholesale rewrite or indiscriminate merging of
IRs would discard much of what is working.

The immediate robustness findings and the first architectural tranche are now
complete, including resolver staging and common MIR graph queries. Larger
changes to optional representations, alias analysis, and register allocation
still need explicit designs and measurements.

## Scope, method, and limits

The audit covers every repository component: the six Rust crates, compiler
frontend and all subsequent phases, module loading, driver and CLI, backend,
C runtime, standard library, tests, benchmarks, scripts, samples, documentation,
and build orchestration. It combines a tracked-file inventory, dependency and
hotspot searches, focused reading of implementations and consumers, inspection
of tests and contracts, and bounded reproducers.

This is a repository-wide engineering audit, not a claim that every line of
every source file received a manual correctness review. Large algorithmic and
representation proposals are candidates, not demonstrated bugs. Performance
benefits are hypotheses unless explicitly identified as observed behavior;
there are no measured speedup claims here. This audit did not run `make check`
or the full golden corpus.

The tracked inventory gives a useful scale, including comments and tests:

| Area | Files | Lines |
| --- | ---: | ---: |
| Compiler `src/`, including colocated tests | 985 | 307,357 |
| Compiler integration tests | 3 | 4,239 |
| Golden runner crate | 69 | 13,951 |
| Binary64 crate | 13 | 1,259 |
| MIR measurement crate | 15 | 2,690 |
| Documentation checker crate | 6 | 675 |
| CLI crate | 4 | 750 |
| Runtime | 5 | 481 |
| Standard library, documentation, and licenses | 25 | 3,813 |
| Scripts | 5 | 725 |
| Shared test corpora and runtime harnesses | 727 | 38,789 |
| Samples | 10 | 267 |
| Documentation, including archives | 202 | 92,767 |

Counts come from `git ls-files` and text line counts, excluding build outputs.
File size guided inspection; it is not itself evidence of poor design. For
example, the MIR identity mapper already deliberately shares mutable and
immutable traversal, and the C runtime is small and cohesive.

The living [architecture](../compiler/README.md),
[phase contracts](../compiler/PHASES_AND_IR.md),
[grammar](../language/GRAMMAR.md), focused language contracts, and
[testing policy](../development/TESTING.md) are the baseline. The previous
[maintainability roadmap](../archive/MAINTAINABILITY_ROADMAP.md) already delivered
many basic decompositions; those are not proposed again as missing work.
The sibling Niflheim repository's overview and repository structure were read
for comparison. Its separation of semantic operations and backend IR is useful
inspiration, but its GC model and retained legacy backend are not templates for
Skald's cleanup.

## Grading

- **Priority:** P0 = address first because a modest source input aborts the
  compiler; P1 = next cleanup tranche; P2 = worthwhile after prerequisites or
  measurement; P3 = opportunistic or explicitly deferred. These are engineering
  priorities, not security severity labels.
- **Impact:** 5 = repository-wide or foundational; 4 = substantial component
  benefit; 3 = meaningful localized benefit; 2 = modest benefit; 1 = cosmetic.
  Impact includes future change cost, not just execution speed.
- **Effort:** XS = up to half a day; S = roughly 1–2 engineer-days; M = 3–5;
  L = 1–3 weeks; XL = multiple staged projects. These estimates include focused
  tests and documentation, assume repository familiarity, and are not delivery
  commitments. L/XL findings must be split before implementation.
- **Risk:** Low/Medium/High describes regression risk from the proposed change.
- **Evidence:** R = reproduced; O = directly observed in source/build wiring;
  C = design or performance candidate grounded in observed code. Confidence in
  an observation does not establish the payoff of its proposed replacement.
- **Benefits:** M = maintainability, E = extensibility, R = robustness,
  C = compiler/tool execution efficiency, N = generated-program efficiency.

## Ranked inventory

Identifiers are finding references within this audit, not implementation tasks.
Status is `Complete` only after the corresponding section records delivered
work and its validation. `Planned` means an accepted design and active
implementation roadmap exist; findings without either record remain `Open`.
`Partial` means a delivered improvement still has an outstanding original
obligation. `Complete (bounded)` means the detailed entry explicitly accepts a
narrower endpoint and names any deferred work.

| ID | Improvement | Status | Priority | Impact | Effort | Risk | Evidence | Benefits |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| [A01](#a01--bound-actual-expression-tree-depth-and-stack-usage) | Bound actual expression-tree depth and stack usage | Complete | P0 | 5 | M–L | Medium | R | R, E |
| [A02](#a02--drain-linker-pipes-concurrently) | Drain linker pipes concurrently | Complete | P1 | 4 | M | Medium | R | R, M |
| [A03](#a03--enforce-process-deadlines-through-pipe-completion) | Enforce process deadlines through pipe completion | Complete | P1 | 4 | M | Medium | R | R |
| [A04](#a04--bound-captured-process-and-output-file-bytes) | Bound captured process and output-file bytes | Complete | P1 | 4 | M | Medium | O | R, C |
| [A05](#a05--check-container-capacity-arithmetic) | Check container capacity arithmetic | Complete | P1 | 4 | S | Low | R | R |
| [A06](#a06--include-binary64-tests-in-repository-gates) | Include binary64 tests in repository gates | Complete | P1 | 4 | XS | Low | O | R |
| [A07](#a07--move-module-entry-selection-out-of-the-driver-layer) | Move module entry selection out of the driver layer | Complete | P1 | 3 | S | Low | O | M, E |
| [A08](#a08--remove-resolutions-dependency-on-type-checking) | Remove resolution's dependency on type checking | Complete | P1 | 5 | L | High | O | M, E, R |
| [A09](#a09--give-resolver-stages-explicit-products-and-publication) | Give resolver stages explicit products and publication | Complete | P1 | 5 | L | High | O | M, E, R |
| [A10](#a10--isolate-and-measure-semantic-range-discovery) | Isolate and measure semantic range discovery | Complete (bounded) | P2 | 4 | M–L | High | C | M, C |
| [A11](#a11--make-provisional-expression-type-queries-explicit) | Make provisional expression-type queries explicit | Complete (bounded) | P2 | 4 | M | Medium | O | M, E, R, C |
| [A12](#a12--consolidate-language-item-discovery-plumbing) | Consolidate language-item discovery plumbing | Complete | P2 | 4 | M | Medium | O | M, E |
| [A13](#a13--share-structural-ast-walking-where-responsibilities-repeat) | Share structural AST walking where responsibilities repeat | Complete | P2 | 3 | M | Medium | O | M, E, R |
| [A14](#a14--separate-object-view-planning-from-alias-argument-checking) | Separate object-view planning from alias-argument checking | Complete | P1 | 4 | M–L | Medium | O | M, E, R |
| [A15](#a15--reassess-overlapping-optionalplace-families) | Reassess overlapping optional/place families | Open | P2 | 5 | XL | High | C | M, E, R |
| [A16](#a16--share-identical-primitive-semantic-descriptors) | Share identical primitive semantic descriptors | Complete (bounded) | P2 | 3 | M | Medium | C | M, E |
| [A17](#a17--reduce-copy-capability-fixed-point-reconstruction) | Reduce copy-capability fixed-point reconstruction | Complete (measured no-go) | P2 | 4 | M–L | Medium | C | C, M |
| [A18](#a18--reuse-structural-cfg-and-dominance-queries) | Reuse structural CFG and dominance queries | Complete | P1 | 4 | M | Medium | O | M, C, R |
| [A19](#a19--reuse-analyses-within-an-immutable-mir-snapshot) | Reuse analyses within an immutable MIR snapshot | Complete (bounded) | P2 | 4 | L | High | C | C, M |
| [A20](#a20--factor-pipeline-observation-bookkeeping) | Factor pipeline observation bookkeeping | Complete | P2 | 3 | M | Medium | O | M, R |
| [A21](#a21--make-the-shared-mir-traversal-easier-to-navigate) | Make the shared MIR traversal easier to navigate | Complete | P2 | 3 | M | Medium | O | M, E, R |
| [A22](#a22--introduce-virtual-register-target-ir-when-justified) | Introduce virtual-register target IR when justified | Complete; checked pipeline and allocation adopted | P3 | 5 | XL | High | C | N, E |
| [A23](#a23--develop-conservative-shared-effectalias-queries) | Develop conservative shared effect/alias queries | Open | P3 | 5 | XL | High | C | N, E, R |
| [A24](#a24--cache-provider-directory-listings-per-request) | Cache provider directory listings per request | Open | P2 | 3 | M | Medium | C | C, M |
| [A25](#a25--use-identity-indexed-lookup-for-resolved-bindings) | Use identity-indexed lookup for resolved bindings | Complete | P2 | 3 | S–M | Low | O | C, M |
| [A26](#a26--split-large-dump-renderers-by-responsibility) | Split large dump renderers by responsibility | Complete | P2 | 3 | M | Low | O | M, E |
| [A27](#a27--render-diagnostics-into-one-output-buffer) | Render diagnostics into one output buffer | Complete | P3 | 2 | S | Low | O | C, M |
| [A28](#a28--restore-concise-facades-in-selected-hotspots) | Restore concise facades in selected hotspots | Complete | P2 | 3 | M | Low | O | M, E |
| [A29](#a29--remove-obsolete-rollout-comments-and-broad-allowances) | Remove obsolete rollout comments and broad allowances | Complete | P2 | 2 | S | Low | O | M, R |
| [A30](#a30--share-standard-library-bounds-normalization) | Share standard-library bounds normalization | Open | P2 | 3 | S–M | Medium | O | M, R |
| [A31](#a31--avoid-mandatory-string-to-array-copies-for-output) | Avoid mandatory string-to-array copies for output | Open | P2 | 4 | L | High | C | N, M |
| [A32](#a32--measure-and-reduce-mapvec-copy-traffic) | Measure and reduce Map/Vec copy traffic | Open | P2 | 4 | L | High | C | N |
| [A33](#a33--consolidate-test-plumbing-while-preserving-independent-checks) | Consolidate test plumbing while preserving independent checks | Complete | P2 | 4 | M | Medium | O | M, R, C |
| [A34](#a34--establish-reproducible-cleanup-measurements) | Establish reproducible cleanup measurements | Complete | P1 | 4 | M | Low | O | C, N, R |
| [A35](#a35--preserve-snapshot-aggregations-saturation-flag) | Preserve snapshot aggregation's saturation flag | Complete | P2 | 2 | XS | Low | O | R |
| [A36](#a36--preserve-raw-compiler-stderr-in-golden-observations) | Preserve raw compiler stderr in golden observations | Complete | P2 | 3 | S–M | Medium | O | R, M |
| [A37](#a37--simplify-literal-selection-and-bound-glob-matching) | Simplify literal selection and bound glob matching | Open | P3 | 2 | S | Low | O | C, R |
| [A38](#a38--refresh-current-behavior-and-shorten-active-indexes) | Refresh current behavior and shorten active indexes | Complete | P1 | 4 | S–M | Low | O | M, E |
| [A39](#a39--define-and-test-the-documentation-checkers-markdown-subset) | Define and test the documentation checker's Markdown subset | Complete | P2 | 3 | S–M | Low | O | R, M |
| [A40](#a40--reconsider-the-measurement-tools-private-sha-256) | Reconsider the measurement tool's private SHA-256 | Open | P3 | 2 | S | Low | C | M, R |
| [A41](#a41--make-runtime-build-configuration-visible-in-artifacts) | Make runtime build configuration visible in artifacts | Complete | P2 | 3 | S–M | Low | O | R, M |
| [A42](#a42--rename-sequential-execution-products-used-by-both-schedulers) | Rename sequential execution products used by both schedulers | Open | P3 | 2 | S | Low | O | M |
| [A43](#a43--add-narrow-automated-phase-dependency-checks) | Add narrow automated phase-dependency checks | Complete | P1 | 4 | M | Low | C | M, E, R |

## Immediate robustness and validation

### A01 — Bound actual expression-tree depth and stack usage

**Status:** Complete (2026-09-09).

**Evidence:** [expression parsing](../../crates/skald-compiler/src/syntax/parser/expression.rs)
previously built unbounded nested expression trees from flat operator chains.
[Parser limits](../../crates/skald-compiler/src/syntax/parser.rs) bounded
recursive grammar nesting, while the former logical-depth walk counted logical
operations rather than all expression-tree edges. Those limits did not
establish a bound on every tree consumed downstream.

**Observed failure:** the current debug `skac` aborts with stack overflow on
`fn main() -> i64 { return 1 + 1 + ...; }` with 1,000 terms. A 10,000-term case
also aborts. No nested parentheses, imports, or large allocation are required.
The reproducer establishes a whole-pipeline failure; it does not pinpoint the
first overflowing traversal or establish release-build thresholds.

**Change:** first give all accepted expression shapes a bounded traversal and
destruction strategy, or reject excessive actual tree depth with a structured
diagnostic before recursive consumers run. Audit construction, validation,
dumping, cloning, and dropping: a late depth check can itself drop an unsafe
tree. Then consider iterative walkers or arena storage only where they remove
the demonstrated limitation without making ordinary code harder to follow.

**First PR / validation:** retain flat arithmetic and postfix-chain cases in
subprocess robustness tests with an external watchdog. Test just below and
above the selected limit, malformed partial trees, and debug/golden/release
builds. `catch_unwind` cannot turn a stack-overflow abort into a diagnostic.
Preserve evaluation order and existing precedence.

**Delivered:** the parser now uses an exhaustive iterative expression walk for
both actual tree depth and logical depth. Binary and logical reductions plus
repeated unary and postfix wrappers are checked as they are constructed, so
even rejected temporary trees remain bounded; completed outer expressions
receive a defensive whole-tree check before leaving syntax. The existing
`PAR005` recovery omits the complete declaration, keeping partial trees out of
later phases. Unit tests fix the accepted/rejected boundary for additive,
multiplicative, bitwise, grouped, and postfix trees. A process-isolated
public-pipeline regression test gives 10,000-term arithmetic and postfix
chains, a nested mixed postfix shape, and malformed arithmetic a 15-second
external watchdog. The regression passes in debug and release profiles.
The full golden suite remains unchanged and passes all 626 leaves.

### A02 — Drain linker pipes concurrently

**Status:** Complete (2026-09-09).

**Evidence:** the former inline
[`execute_link`](../../crates/skald-compiler/src/driver/toolchain.rs) wrote all
assembly to child stdin before calling `wait_with_output` to drain stdout and
stderr. A child that filled stderr before consuming stdin could block against
the parent, which was blocked writing stdin.

**Observed failure:** a fake linker that writes 1 MiB to stderr, then reads
stdin, deadlocks when passed 1 MiB of assembly. The audit's external two-second
watchdog killed the process group.

**Change:** own input writing and both output drains concurrently, with cleanup
on every error path. Preserve the existing useful rule that a failed process
status takes precedence over a coincident broken stdin pipe. The existing
`LinkInvocation`/`LinkObservation` seam is the right policy boundary.

**First PR / validation:** exercise full pipes in both directions, early
rejection, successful early stdin closure, spawn failure, and output
publication failure. Share process mechanics only through a lower-level
utility if warranted; never make the compiler depend on `skald-golden`.

**Delivered:** host-linker process mechanics now live in a private toolchain
submodule. Scoped workers write assembly and drain stdout and stderr
concurrently while the owner waits for the child. Wait failures kill and reap
before worker collection, worker startup and I/O failures remain structured,
and a failed process status still takes precedence over a coincident broken
stdin pipe. Real-process tests cover 1 MiB in both output directions before
reading 1 MiB of input under an external watchdog, early rejection with
captured stderr, successful early stdin closure, spawn failure, and cleanup
after output publication failure. The full compiler suite, workspace static
checks, Rust 1.82.0 check, and all 626 golden leaves pass.

### A03 — Enforce process deadlines through pipe completion

**Status:** Complete (2026-09-09).

**Evidence:** [`run_process`](../../crates/skald-golden/src/process/runner.rs)
times out the direct child, then joins blocking stdin/stdout/stderr threads.
Once the child exits normally, the deadline is no longer enforced. Descendants
can still own inherited pipe handles. Wait/reap errors also return before
joining workers or completing child cleanup.

**Observed failure:** `/bin/sh -c '/bin/sleep 0.3 & exit 0'` with a 20 ms timeout
returns `Code(0)` after about 302 ms. Replacing the finite sleep with a
long-lived descendant can stall a worker indefinitely.

**Change:** define the deadline across child execution and pipe completion;
use an owning cleanup guard and cancellable/bounded I/O completion. Preserve
process-group termination on Linux, report cleanup failures, and specify how
descendants retaining pipes are classified. Killing a group only when the
direct child times out is insufficient.

**First PR / validation:** descendants retaining each output pipe, descendants
retaining stdin, large input, a child exiting before timeout, a real timeout,
and failure paths. Verify completion and cleanup, not only the exit enum.

**Delivered:** the golden process owner now treats direct-child termination and
all three pipe workers as one bounded operation. If any part remains incomplete
at the deadline, the observation is `TimedOut` even when the direct child
already exited successfully. On Linux, cleanup targets the saved process group,
then reaps the direct child and collects every worker; wait, termination, and
reap errors take the same cleanup path, with secondary cleanup failures retained
on `ProcessError`. Real-process regressions cover descendants retaining stdin,
stdout, and stderr, including 2 MiB of blocked input. Each descendant has a
finite two-second lifetime to bound the regression itself, while the fixed
runner returns within one second of a 100 ms deadline and verifies that the
descendant was removed. Existing tests continue to cover successful 2 MiB
bidirectional pipe traffic, ordinary early child exit, direct-child timeout,
signals, and process-group termination. The full runner suite, workspace static
checks, Rust 1.82.0 check, and all 626 golden leaves pass.

### A04 — Bound captured process and output-file bytes

**Status:** Complete (2026-09-09).

**Evidence:** [`read_pipe`](../../crates/skald-golden/src/process/runner.rs)
uses unbounded `read_to_end`; output-file comparison in
[`sandbox.rs`](../../crates/skald-golden/src/execute/sandbox.rs) uses `fs::read`.
A bounded worker count and time limit do not bound memory consumed by a noisy
compiler or generated program. Reports can retain additional copies.

**Change:** introduce explicit capture limits and an overflow observation,
with either bounded draining or spill-to-file storage. Continue draining or
terminate the process when a limit is crossed; merely stopping the reader can
create a pipe deadlock. Apply a separate limit to expected/observed files.

**First PR / validation:** sustained output on both pipes, binary output,
output exactly at the limit, and oversized files. Never silently truncate and
then allow an exact-byte expectation to pass. Choose defaults against the
existing corpus before making them part of the runner contract.

**Delivered:** every process now retains at most 4 MiB from each stdout and
stderr pipe while continuing to drain both streams through EOF. A typed
overflow observation records the pipe, limit, and complete byte count and is
propagated as an explicit compiler, linker, runtime, or native-run failure;
matching the retained prefix can no longer produce a passing result. Generated
assembly and each declared output-file expectation and observation have a
separate 32 MiB bounded read. Exact-boundary files pass, while oversized files
and assembly fail explicitly without exposing truncated assembly as a valid
artifact. Library callers may override limits through the owning process,
compiler, and execution options. The defaults leave substantial headroom over
the measured corpus maxima of 129,944 captured stream bytes and 9,515,537
assembly bytes. Unit and real-process tests cover binary prefixes, exact limits,
2 MiB on both pipes after the retained prefix fills, oversized expected and
observed files, prefix-equal expectations, failure propagation, and oversized
compiler assembly. The complete golden-runner suite, `make check`, Rust 1.82.0
check, and all 628 golden leaves pass.

### A05 — Check container capacity arithmetic

**Status:** Complete (2026-09-09).

**Evidence:** [`Map._normalized_capacity`](../../std/std/map.ska) doubles a
`u64` until it reaches the request. For a request above `2^63`, doubling wraps
to zero and never terminates. The audit compiled and ran
`Map<BoxU64, i64>.with_capacity(18446744073709551615u)`; execution exceeded the
one-second watchdog. This happens before the first backing-array allocation.

[`Vec._ensure_capacity`](../../std/std/vec.ska) also doubles unchecked, and
Map's load-factor/growth calculations multiply capacities. These neighboring
risks are source observations, not separately reproduced reachable failures.
[`io._next_read_capacity`](../../std/std/io.ska) already demonstrates explicit
overflow rejection.

**Change:** define representable element-count limits, check before addition,
multiplication, and conversion to `i64`, and fail with stable container-specific
panics. Compute normalized Map capacity once per constructor instead of four
times. Preserve the distinction between impossible capacity and allocation
failure.

**First PR / validation:** huge capacity requests must terminate without huge
allocations; retain zero/small capacity and power-of-two boundary behavior.
Extract arithmetic-only helpers if needed to test otherwise unreachable
growth boundaries. Do not alter Skald's wrapping integer language semantics.

**Delivered:** `Map` now accepts only capacities that normalize to an
`i64`-representable power of two: its largest table capacity is `2^62`, and a
larger request or growth step terminates with `Map: capacity too large` before
allocation. Capacity normalization is evaluated once by `with_capacity` and
passed into the private initializer. The three-quarter load check and
tombstone rehash check use subtraction/division comparisons instead of
overflow-prone multiplication. `Vec` accepts exact requested capacities
through `i64::MAX`, rejects larger counts with `Vec: capacity too large`,
checks before incrementing a full logical length, and saturates its final
geometric growth step at the representable maximum rather than wrapping.
Representable requests still reach the built-in array byte-layout and host
allocation checks, preserving their separate failures. Golden tests retain
zero and small exact Vec capacities, Map's minimum-eight and next-power-of-two
behavior, and ordinary growth. Maximum-`u64` Map and Vec requests now fail with
the container-specific panic under one-second process deadlines. The full
`make check` gate passes, including 3,089 compiler tests and all 628 golden
leaves.

### A06 — Include binary64 tests in repository gates

**Evidence:** [`Cargo.toml`](../../Cargo.toml) has six members, but
[`Makefile`](../../Makefile) `test-core` invokes behavioral tests for only five.
`skald-binary64` is compiled as a dependency, but its own unit, integration,
and documentation tests are not executed by `make check` or `make check-long`.

**Change:** add a named binary64 test target to `test-core`, help, and testing
guidance. Add a small workspace-member/gate coverage check, or adopt workspace
test execution if the existing suite-specific commands can be preserved
without duplicate runs.

**Validation:** the explicit binary64 command passed during this audit: 29
unit/integration tests and two compile-fail documentation tests. Inspect the
complete gate's command expansion to verify inclusion; compiling test targets
with `cargo check --all-targets` does not execute them.

**Delivered:** `test-core` now runs a single `cargo test --locked --workspace`
target plus the C runtime suite. Cargo therefore derives complete Rust test
coverage from the workspace manifest, including future members, without a
second package inventory or duplicate package runs. The existing focused
package targets remain independently runnable, and `make binary64-test` is now
listed in `make help` and the testing guidance. A dry run of `test-core`
confirmed the workspace-wide command, the focused binary64 target passed all
29 unit/integration tests and both compile-fail documentation tests, and the
full `make check` gate passed with all six workspace members, 3,089 compiler
unit tests, the direct runtime suite, and all 628 golden leaves.

## Frontend and semantic ownership

### A07 — Move module entry selection out of the driver layer

**Status:** Complete (2026-09-09).

**Evidence:** module graph
[`load.rs`](../../crates/skald-compiler/src/module/graph/load.rs) and
[`entry.rs`](../../crates/skald-compiler/src/module/graph/entry.rs) import
`driver::EntrySelector`, while the
[driver request model](../../crates/skald-compiler/src/driver/request.rs)
depends on module paths/providers. A lower-level loader therefore depends on
the orchestration layer for its input vocabulary.

**Change:** let `module` own the file/logical entry selector or a focused
module-loading request. Re-export it from `driver` where existing public paths
are useful. Keep artifact policy and optimization options in the driver.

**First PR / validation:** move the type and imports without semantic changes;
exercise positional, logical, singleton, ambiguous, and invalid entries.
This is a small, low-risk boundary improvement independent of A08.

**Delivered:** the `module` facade now owns `EntrySelector` and
`EntrySelectionError` in a focused entry model beside logical paths, providers,
and graph loading. Module graph implementation and test support import the
module-owned vocabulary directly, leaving the complete `module` tree free of
driver dependencies. `CompilationRequest` consumes that selector while the
`driver` facade re-exports both types so existing workspace callers retain
their public paths. The selector's option-validation test moved to its module
owner, and public API coverage verifies that the module and compatibility
driver paths are the same types. Living architecture and driver documentation
now state the ownership and compatibility boundary.

All 34 module graph tests pass, including positional/logical equivalence,
outside-root singleton behavior, singleton ambiguity, overlapping-root
ambiguity, and invalid positional entries. The public API suite,
documentation validation, full `make check` gate with all 628 golden leaves,
and the Rust 1.82.0 workspace check pass.

### A08 — Remove resolution's dependency on type checking

**Retrospective acceptance (2026-09-12):** fulfilled. The neutral service owns
closed eligibility and lifecycle availability while HIR plans remain in type
checking. Extending automated guarding of the neutral service is a separate
P2 prevention follow-up in the discoveries record.

**Status:** Complete (2026-09-09).

**Original evidence:** specialization
[`validation.rs`](../../crates/skald-compiler/src/resolve/resolver/program/specialization/validation.rs)
called `crate::typeck::failed_specialization_requirements` and named
`typeck::CopyPathElement`;
[`interface_validation.rs`](../../crates/skald-compiler/src/resolve/resolver/program/specialization/interface_validation.rs)
called the interface equivalent. The query lived in type checking, used HIR
types, and lazily computed copy capabilities. Resolution consequently reached
into a later phase even though the intended architecture is forward.

**Change:** make closed-type eligibility and lifecycle capability facts a
semantic service with phase-neutral results, or add an explicit closure
validation stage between resolution and HIR construction. Keep HIR plan
construction in type checking. Extend the existing
[`type_capabilities`](../../crates/skald-compiler/src/type_capabilities/mod.rs)
vocabulary where suitable rather than duplicating the language matrix.

**First PR:** define the neutral query/result boundary, move one capability
family, and preserve diagnostics and atomic rejection of invalid generated
declarations. Subsequent PRs migrate lifecycle facts and remove reverse imports.
**Validation:** class/interface bounds, recursive aggregate capabilities,
repeated application diagnostics, ordinary/generic parity, and HIR erasure.
Do not simply move the whole type checker under a new module name.

**Delivered:** `type_capabilities` now owns the closed-subject query,
phase-neutral class/array lifecycle availability, and lifecycle diagnostic
paths over `ResolvedProgram`. Class and interface specialization validation
call that service directly; the former type-checker query module and all
production resolver imports of `typeck` are gone. Type checking retains
concrete HIR copy/assignment plan construction and consumes the shared
phase-neutral diagnostic path vocabulary. Obsolete type-check-only query
helpers were removed.

The migrated capability tests cover declaration roles, default construction,
shared targets, class/interface subjects, nested optionals, arrays, and
unavailable lifecycle operations. A parity test compares every resolved class
and canonical array capability with HIR plan availability, including recursive
optional/array dependencies. A source-boundary integration test prevents new
production resolution dependencies on type checking. Architecture and generic
class/interface documentation now record the neutral service and the HIR plan
boundary.

The full `make check` gate passed with all six workspace members, 3,090
compiler unit tests, documentation tests, the direct runtime suite, and all
628 golden leaves. The Rust 1.82.0 workspace all-target check also passed.

### A09 — Give resolver stages explicit products and publication

**Status:** Complete (2026-09-12). Named resolver stages, private owned
publication products, ordered class/interface selection, and exhaustive final
assembly are delivered and tested. The implementation and acceptance record is
the [archived publication ownership roadmap](../archive/PUBLICATION_OWNERSHIP_ROADMAP.md).

**Evidence:** [`ProgramResolver::resolve`](../../crates/skald-compiler/src/resolve/resolver/program/resolver.rs)
is roughly 600 lines of coupled ordering: collect declarations and bindings,
validate language items, discover and materialize specializations, rebuild
hierarchy/dispatch, resolve bodies, finish interning, and validate publication.
Publication validation reads borrowed candidate products in
[`publication.rs`](../../crates/skald-compiler/src/resolve/resolver/program/specialization/publication.rs)
before the selected result is assembled.

**Change:** introduce a few named stage products around existing responsibility
boundaries, such as collected declarations, closed candidate declarations,
resolved bodies, and validated publication. Keep candidate state separate from
the published result so rollback does not require remembering every mutated
table. Factor repeated construction of body/language-item environments.

**First PR:** extract collection and its product without changing IDs; follow
with candidate publication and then body orchestration. Coordinate the contract
with A08 before moving lifecycle validation. **Validation:** failed dependent
specializations, ordinary declarations surviving errors, dispatch consistency,
module-order determinism, and byte-identical successful resolved dumps.

**Delivered:** whole-program resolution now passes a named collected-declaration
product into the remaining resolver orchestration and packages completed
function and class bodies before final assembly. One shared body-resolution
stage constructs the declaration, module-context, literal, iteration,
operator, and range environments used by static initializers, specialized
bodies, ordinary functions, and ordinary classes.

Final specialization selection is owned by a consuming candidate-publication
boundary. Class and interface validators inspect a borrowed product view and
return validation results. Class selection moves either candidate declarations,
hierarchy, bodies and dispatch or saved ordinary declarations/hierarchy plus an
empty executable product. Interface selection then runs against that selected
class view and independently moves candidate or saved ordinary interfaces.
Rejected identity transitions remain available as partial diagnostic evidence.
`CandidateProgramProducts::into_program` names every field and assembles the
public `ResolvedProgram` exactly once after both decisions; there is no complete
mutable candidate, restoration list, wildcard/default remainder, or snapshot
clone on rejection.

Regression coverage verifies that an invalid interface candidate preserves an
independent valid class specialization and its bodies. Existing coverage also
exercises failed dependent specializations, restoration of ordinary
declarations, dispatch-product clearing, source-order permutation, and stable
resolved dumps. The full `make check` gate passed with all workspace tests,
3,107 compiler unit tests, documentation and runtime checks, the 53-process
determinism suite, and all 629 golden cases. The Rust 1.82.0 workspace
all-target check also passed. P03 rechecked the 31-field ownership inventory,
the driver error gate, diagnostic-only consumers, and the exhaustive assembly
boundary before archiving the implementation roadmap.

### A10 — Isolate and measure semantic range discovery

**Retrospective acceptance (2026-09-12):** complete for explicit deltas, work
counters, isolation and the no-range fast path. Affected-body scheduling is
not implemented or justified by the current evidence. Work counts are not
a measured timing/RSS speedup; any further optimization needs comparable
baselines before its design. The discovered materialization-error panic is
repaired and regression-tested.

**Status:** Complete (2026-09-11).

**Evidence:**
[`complete_semantic_range_specializations`](../../crates/skald-compiler/src/resolve/resolver/program/semantic_range_requests.rs)
builds provisional classes/hierarchy, clones the type interner in a loop, and
runs diagnostic-isolated semantic discovery before final body resolution.
This is a concrete example of repeated frontend work and delicate provisional
state, not evidence that the current range semantics are wrong.

**Change:** make discovery output an explicit request delta/worklist with a
termination invariant. Measure rounds, bodies revisited, and interner copies.
If material, revisit only affected bodies and reuse immutable declaration
inputs. Keep discovery diagnostics separate from authoritative diagnostics.

**First PR / validation:** add measurements and document the fixed-point
contract; optimize only after a baseline. Test local endpoint bindings,
generated bodies, nested class/interface applications, repeated origins, and
no false range classification for ordinary expressions. Depends on A09's
staging decisions; do not create a second specialization engine.

**Delivered:** semantic range completion now returns a named stage product
containing the existing generic-application discovery and request-local
measurements. Each isolated probe returns an explicit request delta with its
callable-body revisit count. Applying the delta remains exclusively owned by
the existing specialization coordinator introduced around A09's publication
stages; A10 adds no second specialization engine.

The fixed-point invariant is explicit: a new round may run only after applying
the preceding delta strictly increases the class-specialization table. A round
with no increase terminates completion. Probe diagnostics, temporary
function-reference state, and compound types remain isolated from
authoritative body resolution. Programs lacking either a validated range
language item or concise range syntax now skip provisional declaration and
hierarchy construction, body probes, and interner copies.

Resolution detail reports now publish semantic range discovery rounds,
callable bodies revisited, and interner copies. Saturating counters and focused
tests pin structural baselines: ordinary expressions perform zero work; one
local range takes two rounds, two body revisits, and two copies; three nested
endpoint types take four of each; and two closed generated bodies sharing a
deferred source span take two rounds, eight body revisits, and two copies.
Existing range coverage continues to protect generated bodies, nested generic
class/interface applications, repeated origins, and isolated diagnostics. The
baseline supports the no-range fast path but does not justify a more complex
per-body resumption scheduler.

Validation passed through the focused 25-test range-resolution suite and
resolution reporting coverage, then the full `make check` gate with 3,094
compiler unit tests, 53 process-determinism tests, runtime and documentation
checks, 21 compile-fail documentation tests, and all 628 golden leaves. The
Rust 1.82.0 workspace all-target check also passed.

### A11 — Make provisional expression-type queries explicit

**Retrospective acceptance (2026-09-12):** complete for the provisional query
and its consumer distinctions. Binding facts still used lexical scope scans at
that milestone; the identity-indexed storage deferred to A25 is now delivered.

**Status:** Complete (2026-09-11).

**Evidence:** the former `resolved_expression_type` helper in callable-body
resolution recursively predicted types for member/protocol selection. For
example, an unselected arithmetic binary expression inherits the left
operand's kind; `Option<ResolvedTypeKind>` also represented cases with no
available answer. The type checker later performs authoritative validation.

**Change:** name and document this as a provisional shape/type query. Distinguish
unknown, known candidate, and invalid selection where callers need the
distinction. Centralize the query and cache binding facts rather than letting
each new protocol add another informal mini type checker. Some name selection
needs type information; the goal is explicit ownership, not removing it blindly.

**First PR / validation:** characterize invalid operands used as receivers,
optional injection, overloaded operators, and generic witnesses. Preserve the
owner and order of resulting diagnostics. Follow with A25's indexed lookup.

**Delivered:** callable-body resolution now owns one documented
[`provisional_type`](../../crates/skald-compiler/src/resolve/resolver/body/provisional_type.rs)
module. Its exhaustive query returns `Known`, `Unknown`, or `Invalid` instead
of overloading `Option`: contextual `none`/`some` forms remain unknown, one
selected operator application contributes its declared output, failed or
ambiguous operator selection is invalid, and missing declaration/interner
facts are invalid. Syntax-directed primitive inference remains explicitly
provisional, with authoritative operand validation still owned by type
checking.

Member, callable, dereference, bracket, iterable, range, and operator selection
now consume the centralized query. Callers that only need a candidate use one
named conversion; operator selection handles unknown contextual operands and
invalid nested selections separately. Existing diagnostic owners and receiver
carrier restrictions are unchanged. Focused tests cover all three result
states, zero/one/multiple operator candidates, failed operator receivers,
contextual optional operands, selected overload outputs, and the existing
primitive-intrinsic and class-witness generic specialization paths.

At this milestone, binding facts still came from the resolver's lexical scope
maps. A25 subsequently replaced that scan with one callable-local
identity-indexed fact table without changing this query's result contract.

Validation passed through the focused 35-test operator-overloading suite and
the provisional-query unit tests, then the full `make check` gate with 3,099
compiler unit tests, 53 process-determinism tests, runtime and documentation
checks, 21 compiler compile-fail documentation tests, and all 628 golden
leaves. The Rust 1.82.0 workspace all-target check also passed.

### A12 — Consolidate language-item discovery plumbing

**Retrospective acceptance (2026-09-12):** fulfilled for canonical identities,
shared origin collection and body context. Validators remain separate. The
implementation still performs separate graph scans; no traversal speedup or
need to fuse them is claimed.

**Status:** Complete (2026-09-11).

**Evidence:**
[`resolver.rs`](../../crates/skald-compiler/src/resolve/resolver/program/resolver.rs)
has separate span collection for iteration, operators, and ranges; canonical
paths also appear in
[`compiler_dependency_path`](../../crates/skald-compiler/src/module/graph/load.rs).
String, iterable, operator, range, and
[intrinsic validation](../../crates/skald-compiler/src/resolve/resolver/program/intrinsic_registry.rs)
have overlapping discovery/provenance scaffolding.

**Change:** use a small typed catalog for canonical paths, dependency kinds,
and diagnostic origin collection. Keep each protocol's actual structural
validator separate: their requirements differ. Build one body language-item
context after validation and pass it consistently.

**First PR / validation:** centralize canonical identity metadata, then migrate
one repeated collection path. Cover disabled/replaced standard-library roots,
malformed canonical declarations, imports versus implicit dependencies, and
the `std::str`/`std::error` cycle. Lower phases must continue consuming IDs and
plans, never canonical source-name lookup.

**Delivered:** the module facade now owns one private typed catalog for the
compiler-known `std::str`, `std::iter`, `std::ops`, `std::range`, `std::error`,
`std::io`, and `std::f64` module identities. Every compiler dependency kind
maps to that catalog, and module loading, structural language-item validation,
string selection, and intrinsic recognition no longer reconstruct those paths
from scattered string constants. The individual iterable, operator, range,
string, and intrinsic validators retain their separate structural contracts
and diagnostic codes.

Resolution now collects ordered requirement origins into one
`LanguageItemRequirementOrigins` product and canonical declaration origins
into one `LanguageItemDeclarationOrigins` product. This replaces duplicated
per-feature collection code and canonical-module unit lookup in the resolver
orchestrator; requirement families still scan the graph separately. It
preserves explicit-import spans, typed compiler-dependency
spans, canonical-entry fallbacks, source order, and literal decoding identity.

A09's `BodyResolutionStage` now assembles its validated string, iterable,
operator, and range context once. Ordinary functions, classes, static
initializers, and specialized bodies reuse that context. The diagnostic-
isolated semantic range probe constructs the same stage once per probe round
with string selection intentionally unavailable, replacing its two hand-built
language-item environments. Resolved IR and lower phases continue to consume
only selected identities and plans.

Focused validation covered 34 module-graph tests, 24 iteration tests, nine
operator-language-item tests, 25 range tests, nine string tests, and 11
intrinsic tests, including missing, ambiguous, disabled, replacement,
canonical-entry, malformed-declaration, explicit-versus-implicit dependency,
and `std::str`/`std::error` cycle behavior. The full `make check` gate passed
with 3,100 compiler unit tests, 53 process-determinism tests, runtime and
documentation checks, 21 compiler compile-fail documentation tests, and all
628 golden leaves. The Rust 1.82.0 workspace all-target check also passed.

### A13 — Share structural AST walking where responsibilities repeat

**Status:** Complete (2026-09-14). The private iterative syntax traversal contract and its
all-shapes, ordering, span, opaque-type, balanced-event, and pruning coverage
were delivered on 2026-09-13. Parser depth measurement and compiler dependency
collection now use that contract while retaining phase-owned policy. The
specialization scanner now closes local annotations before their initializers,
with exact identity, provenance, dump-order, and downstream regression
coverage. Explicit specialization discovery now uses the shared iterative
walker while retaining template pruning, type closing, lookup, diagnostics,
provenance, and identity allocation in resolution.

**Accepted design:**
[Structural AST Walking Design Proposal](../archive/STRUCTURAL_AST_WALKING_DESIGN_PROPOSAL.md).

**Implementation plan:**
[Structural AST Walking Roadmap](../archive/STRUCTURAL_AST_WALKING_ROADMAP.md).

**Evidence:**
[compiler dependency collection](../../crates/skald-compiler/src/module/graph/compiler_dependencies.rs),
[expression-depth validation](../../crates/skald-compiler/src/syntax/parser/expression_depth.rs),
and the specialization
[source request scanner](../../crates/skald-compiler/src/resolve/resolver/program/specialization/requests/source_request_scanner.rs)
now share the syntax-owned structural traversal while retaining their distinct
phase policy.

**Change:** provide small syntax-owned structural walkers with explicit child
order and prune/continue control where at least two consumers agree. Keep
binding scopes, depth accounting, and dependency meaning with the consumer.
Prefer iterative traversal where it also addresses A01.

The closure audit classified the remaining raw-syntax matches as parser
construction, rendering, semantic transformation, or targeted semantic query.
None repeats the accepted immutable whole-tree observation contract. The
walker therefore remains private and narrow, and the parser, resolver, and
renderer keep their phase-specific control flow.

### A14 — Separate object-view planning from alias-argument checking

**Status:** Complete. The private object-view facade owns checked source facts,
direct and checked planning, relations, access, retention, projections, and
conversion into existing HIR views.

**Accepted design:**
[Object-View Planning Design Proposal](../archive/OBJECT_VIEW_PLANNING_DESIGN_PROPOSAL.md).

**Implementation plan:**
[Object-View Planning Roadmap](../archive/OBJECT_VIEW_PLANNING_ROADMAP.md).

**Evidence:**
[`typeck/expression/alias.rs`](../../crates/skald-compiler/src/typeck/expression/alias.rs)
was 1,689 lines before source extraction and owned primitive aliases,
shared-owner aliases, optional aliases, casts, produced views, iteration
views, ancestor projections, and diagnostic rendering. The relation query now
lives under the private
[`object_view` facade](../../crates/skald-compiler/src/typeck/expression/object_view/mod.rs),
which is the narrower seam selected for the staged cleanup.

**Change:** separate source classification, target/access relation, lifetime
and anchor planning, and context-specific diagnostics. Reuse a typed view plan
for receivers, aliases, and iteration where their rules agree, with explicit
context rather than new booleans for every feature.

**Implemented:** object aliases and implicit view receivers use one direct plan;
iteration selects loop-body retention before HIR construction; casts and copy
construction use a distinct checked plan; and type tests share the checked
source and relation facts while retaining their own result. Consumer-specific
diagnostics, protocol selection, copy allocation, and final HIR wrappers remain
with their semantic owners. Raw source-to-view conversion is private to the
facade. Focused type-operation, iteration, ownership, construction, and MIR
tests passed, followed by `make check` with 3,146 compiler unit tests and all
629 golden cases, plus the Rust 1.82.0 workspace all-target check.

### A15 — Reassess overlapping optional/place families

**Evidence:** [HIR optionals](../../crates/skald-compiler/src/hir/ir/optional.rs)
contain primitive, class, shared, and canonical-identity optional places and
sources. [MIR instructions](../../crates/skald-compiler/src/mir/model/instruction.rs)
retain generic, aggregate, class, and shared optional instruction families;
[`mir/lower/optional.rs`](../../crates/skald-compiler/src/mir/lower/optional.rs)
and target lowering handle their intersections. Recursive optional plans
already exist, so this is an overlap audit, not a proposal to invent them.

**Change:** inventory which distinctions encode different runtime work and
which are historical convenience wrappers around the same canonical plan.
Consolidate only the latter. Keep scalar values, aggregate storage, shared
ownership, checked views, and publication/cleanup evidence distinct wherever
they carry different invariants.

**First PR:** produce a representation/producer/consumer matrix and select one
redundant family for migration. **Validation:** recursive payloads, tagged
arrays, zero-niche owners, aliases, copies, failure paths, and malformed MIR.
Do not hide ownership differences inside a universal untyped place enum.

### A16 — Share identical primitive semantic descriptors

**Status:** Complete (bounded, 2026-09-14). The comparison-predicate experiment
was retained. One private phase-neutral descriptor now owns the six relations,
their stable mnemonics, and equality classification. The existing
`HirComparisonPredicate` and `MirComparisonPredicate` facade names are explicit
aliases, so HIR-to-MIR lowering preserves a selected predicate directly.

**Evidence:** HIR and MIR each define primitive cast kinds, integer kinds,
comparison predicates, shift direction, and division semantics; see
[HIR primitives](../../crates/skald-compiler/src/hir/ir/primitive.rs),
[MIR primitives](../../crates/skald-compiler/src/mir/model/primitive.rs), and
[cast lowering](../../crates/skald-compiler/src/mir/lower/primitive.rs).
Several mappings translate identical semantic cases one-for-one.

**Change:** consider phase-neutral descriptors for genuinely identical
operations and arithmetic rules, with explicit re-exports to retain useful
paths. Keep source operators, HIR operand plans, MIR value/control-flow
operations, and target instructions separate. The existing binary64 facade is
a successful example of one semantic authority.

**First PR / validation:** migrate one small descriptor, such as comparison
predicate or shift direction, and confirm exhaustive coverage. Keep integer
wrapping, checked failure behavior, NaN handling, and dump spellings unchanged.
Stop if the abstraction increases coupling more than it removes duplication.

**Experiment outcome:** the retention condition is satisfied. The shared
descriptor has no HIR, MIR, source, verification, pass, or backend dependency.
It removes both enum and mnemonic implementations, repeated equality
classification, and the production and test-only six-arm lowering mappings.
HIR and MIR retain separate operands and operations, and neither phase depends
on the other through the descriptor. Focused public-path, phase-boundary,
type-checking, MIR, optimization, verifier, and backend comparison coverage
preserves all six predicates, boolean rejection, signed and unsigned integer
selection, unordered binary64 behavior, deterministic dump mnemonics, and
canonical boolean results.

The complete `make check` gate passed with 3,160 compiler unit tests, 53
cross-process determinism tests, runtime and documentation checks, 21 compiler
compile-fail documentation tests, and all 629 golden leaves. The Rust 1.82.0
workspace all-target check also passed.

Shift direction, primitive cast kinds, integer kinds, and division semantics
remain phase-specific. Their smaller payoff or additional phase-owned type and
control-flow behavior does not justify widening this experiment without new
evidence.

### A17 — Reduce copy-capability fixed-point reconstruction

**Status:** Complete (measured no-go, 2026-09-14). The one-pass materializer met
its structural and correctness goals but exceeded the operational threshold in
two of three measurement pairs. The original type-check implementation and
publication path are restored.

**Accepted design:**
[archived Copy-Capability Materialization Design Proposal](../archive/COPY_CAPABILITY_MATERIALIZATION_DESIGN_PROPOSAL.md).

**Implementation plan:**
[archived Copy-Capability Materialization Roadmap](../archive/COPY_CAPABILITY_MATERIALIZATION_ROADMAP.md).

The accepted design reassesses the original borrow-only first-PR sketch after
A08: neutral lifecycle facts become the availability authority and HIR plans
become a separate one-pass materialization, subject to two evidence gates.
The accepted
[measurement record](../development/COPY_CAPABILITY_MATERIALIZATION_MEASUREMENTS.md)
demonstrates repeated baseline reconstruction, the successful one-pass
structural result, unchanged deterministic behavior, and the repeatable
operational threshold failure that selects the no-go branch.

**Evidence:** the CP01 baseline recorded 72 provisional class-plan clones and 20
provisional HIR array entries. CP03 reduced both to zero and built each class
operation once, but its repeated +11.4% and +17.5% compiler-time regressions on
one reviewed workload selected the accepted no-go branch. CP04 restored the
five production files exactly to the pre-experiment revision, removed all
temporary probes and migration-only tests, and retained the explicit semantic
fixture and measurement record. The final repository keeps resolver-local
neutral facts and type-check-owned HIR capability analysis separate.

The narrower borrowed-provisional-view candidate remains deferred in the
[copy-capability materialization discoveries](COPY_CAPABILITY_MATERIALIZATION_DISCOVERIES.md).

**Original direction:** after A08 fixes ownership, expose immutable capability views so
provisional array analysis does not require owned clones. Measure iterations
and cloned records; consider dependency-driven invalidation only if chains of
classes, arrays, and optionals make repeated full reconstruction material.

**Original first-PR sketch:** remove avoidable provisional ownership while keeping
the current solver, then compare facts and failure paths on recursive/missing
copy operations. Preserve deterministic diagnostic paths and constructor-before-
assignment dependencies. Do not introduce an arbitrary iteration cap.

## MIR, passes, and backend

### A18 — Reuse structural CFG and dominance queries

**Status:** Complete (2026-09-12).

**Implementation plan:**
[archived MIR Structural CFG Analysis Roadmap](../archive/MIR_STRUCTURAL_CFG_ANALYSIS_ROADMAP.md).

**Evidence:**
[`mir/verify/checked_scalar.rs`](../../crates/skald-compiler/src/mir/verify/checked_scalar.rs)
previously built predecessor sets and answered dominance with two graph
searches per query. [Logical topology](../../crates/skald-compiler/src/passes/pipeline/optimizations/logical_topology.rs)
had another predecessor builder. Rich edge-preserving facts already existed in
[`mir/rewrite/cfg.rs`](../../crates/skald-compiler/src/mir/rewrite/cfg.rs).

**Change:** extract structural graph facts into a neutral MIR analysis owner
that both verification and rewrite planning can consume. Cache dominance per
callable when repeated queries justify it. Retain successor-edge identity:
two edges from one conditional to the same target are not interchangeable
with one predecessor-set member for every transformation.

**First PR / validation:** share predecessor construction with explicit
set-versus-edge APIs; then replace repeated dominance searches. Verify
disconnected components, malformed IDs, loops, self-edges, and protected roots.
Verifier inputs are untrusted; never require an already verified rewrite
snapshot merely to perform initial structural verification.

**Delivered:** the private `mir::analysis` facade now owns one tolerant,
deterministic topology per callable snapshot. It preserves successor edge
occurrences separately from predecessor sets, supplies entry-rooted and
caller-rooted closure, and lets the strict rewrite layer retain its validation
and protected-root policy. Verification and optimization no longer maintain
callable-local predecessor builders.

`MirDominators` derives deterministic internal ordinals and entry-rooted
dominator membership once per analysis scope. Definition verification shares
one result across primitive aliases, checked integer division, and primitive
casts. Local constant-carrier and scalar-spill analyses each reuse one result.
Same-block instruction ordering remains with those consumers, malformed
identities fail closed, and no result survives mutation.

Focused validation covered eight neutral CFG and dominance tests, 82 MIR
verifier tests, 28 local-constant tests, 46 redundancy tests, and 23 rewrite
CFG tests. The full repository and Rust 1.82 gates also passed.

### A19 — Reuse analyses within an immutable MIR snapshot

**Prerequisite:** A18 is complete. The neutral topology and dominance result
provide callable-local, immutable-snapshot facts; A19 must separately measure
reuse across pass boundaries and define invalidation before extending their
lifetime.

**Design proposal:**
[frozen MIR Snapshot Analysis Reuse Design Proposal](../archive/MIR_SNAPSHOT_ANALYSIS_REUSE_DESIGN_PROPOSAL.md).

**Implementation plan:**
[archived MIR Snapshot Analysis Reuse Roadmap](../archive/MIR_SNAPSHOT_ANALYSIS_REUSE_ROADMAP.md).

**Measurement evidence:**
[MIR Analysis Reuse Measurements](../development/MIR_ANALYSIS_REUSE_MEASUREMENTS.md).

**Evidence:** the
[default schedule](../../crates/skald-compiler/src/passes/pipeline/policy/profile.rs)
contains repeated folding and cleanup passes. The uncached S01 baseline
demonstrates 5,641 same-snapshot repeated local constant requests across the
reviewed workload matrix. The private typed result table invalidates completely
before changed-output verification and at proof normalization. Gate 2 retained
production memoization after computations fell by 25–87.5 percent without a
repeatable timing or memory regression. Individual
[algebraic simplification](../../crates/skald-compiler/src/passes/pipeline/optimizations/primitive_algebraic_simplification.rs)
and constant-folding plans compute local constant solutions; changed outputs
are reverified by the
[runner](../../crates/skald-compiler/src/passes/pipeline/execution/runner.rs).
[Final sealing](../../crates/skald-compiler/src/passes/pipeline/seal.rs)
recomputes reachability and lifecycle checks.

**Status:** Complete within the measured local-constant scope on 2026-09-12.
The runner retains one typed lazy result table only across unchanged
proof-rich outcomes, invalidates it completely before changed-output
verification and proof normalization, and exposes deterministic usage through
existing pipeline reporting. Exact policy-equivalence tests cover solutions,
failures, pass results, final MIR, assembly, and lifecycle boundaries. No
revision keys, partial invalidation, other cached analyses, verification
elision, or general analysis manager were introduced.

**First PR / validation:** measure recomputation and reuse one read-only fact
inside a pass. Verify that changed CFGs, identities, static effects, and
retention cannot reuse stale facts. Preserve mandatory verification, fresh
reachability, pass selection, checkpoints, and independent seals. This is not
permission to skip verification or remove repeated passes without evidence.

### A20 — Factor pipeline observation bookkeeping

**Implementation plan:**
[archived MIR Pipeline Observation Bookkeeping Roadmap](../archive/MIR_PIPELINE_OBSERVATION_BOOKKEEPING_ROADMAP.md).

**Evidence:**
[`execution/runner.rs`](../../crates/skald-compiler/src/passes/pipeline/execution/runner.rs)
repeats timing, statistics, occurrence-record construction, and failure
handling across proof-rich and final-stage loops. Their transformation and
resealing authorities are correctly different.

**Change:** extract small observation/failure-recording helpers while keeping
stage-specific execution functions and capability types explicit. Avoid a
generic runner that erases proof consumption or permits invalid stage order.

**First PR / validation:** factor record creation; compare enabled/disabled
reporting, changed/unchanged/error outcomes, occurrence numbering, inspection
order, and observer-independent artifacts.

**Delivered:** one private occurrence recorder owns enabled-only timing,
allocation, and ordered publication across all three selectable stages. A
private execution context exposes typed proof-rich, proof-transition, and final
stage methods, leaving the top-level sequence explicit. It centralizes only
identical pass-start accounting and ordinary execution/rewrite failure
adaptation; verification, analysis invalidation, normalization, resealing,
definition retention, and checkpoint publication remain stage-specific.
Enabled and disabled reporting, failure data, occurrence identity and order,
analysis usage, verification counts, inspection, diagnostics, final MIR,
assembly, and artifacts retain their contracts. Focused pipeline, composition,
source-equivalence, inspection, reporting, and cross-process determinism tests
pass, as do the clean-artifact repository gate, 629 golden cases, and the Rust
1.82 gate. Completed on 2026-09-12.

### A21 — Make the shared MIR traversal easier to navigate

**Status:** Complete (2026-09-12).

**Implementation record:**
[MIR Identity Traversal Navigation Roadmap](../archive/MIR_IDENTITY_TRAVERSAL_NAVIGATION_ROADMAP.md).

**Evidence:** the [MIR identity traversal facade](../../crates/skald-compiler/src/mir/rewrite/map/mod.rs)
originated as one 2,492-line file. It now composes cohesive definition, body,
instruction, terminator, place, and typed-leaf fragments while retaining one
structural inventory for mutable mapping and read-only observation.

**Delivered change:** the 202-line facade owns composition, mutable and
immutable leaf behavior, stable internal re-exports, definition observation,
and owner validation. Private fragments preserve exhaustive matches and
destructuring, deterministic visitation, identity sites, definition/use roles,
write authorizations, and callable-owner validation without separately
maintained visitors.

**Validation:** exact reconstruction checks confirmed that each extraction
retained the previous structural inventory. Remapping, identity preservation,
malformed-owner sites, role censuses, editing, commit, import, CFG, and
mapper/observer parity tests pass. The artifact-free repository gate passed
3,146 compiler tests and 629 golden cases, and the Rust 1.82 gate passed.

### A22 — Introduce virtual-register target IR when justified

**Evidence:** the target
`crates/skald-compiler/src/backend/x86_64_sysv/machine.rs` (retired in AD08; source at `f7e9bb29`)
is already typed, but uses physical registers;
`crates/skald-compiler/src/backend/x86_64_sysv/frame.rs` (retired in AD08; source at `f7e9bb29`)
assigns fixed homes before instruction selection. The limitation is not
unstructured assembly strings. It is the absence of a representation suitable
for register allocation and liveness-based placement.

**Direction:** introduce explicit low-level phases with typed virtual values,
memory/ABI effects, calls, trace barriers, and ownership operations before
physical placement. Establish complete LIR lowering with baseline stack
placement, then implement register allocation through the same boundary.
Measure compiler and native costs separately from architectural completeness.
This is a substantial architecture program, not a prerequisite for ordinary
cleanup.

**Planning status:** the accepted
[low-level compiler architecture proposal](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md)
defines LIR phases, shared/target ownership, AArch64 constraints, complete
migration, and architectural consolidation before a separate final allocation
workstream. The first focused
[phase architecture and backend ownership proposal](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_DESIGN_PROPOSAL.md)
is frozen and defines layout-specialized shared lowering, phase products,
machine value flow, and foundation validation. Its
[preparation roadmap](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_ROADMAP.md) is complete and
archived. Boundary regressions and complete durable pre-migration inputs are
qualified; eleven noisy compile timings remain inconclusive, without adoption
cost clearance. The maintained
[migration handoff](../archive/LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md#preparation-handoff-and-next-designs)
maps current owners, pending delivery, witnesses and joint design questions.
The [LIR model design](../archive/LOW_LEVEL_IR_MODEL_DESIGN_PROPOSAL.md) is accepted, frozen
and promoted from that handoff. The [model implementation roadmap](../archive/LOW_LEVEL_IR_MODEL_ROADMAP.md) is complete.
Checked lowered/selected models, independent verification and immutable
publication, inventories/receipts, consuming edits, snapshot-bound analyses and
deterministic inspection are delivered. The archived
[migration handoff](../archive/LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md#common-model-readiness)
records executable-model evidence and final artifact dispositions.
The [archived native target design](../archive/TARGET_SELECTION_PHYSICAL_REALIZATION_DESIGN_PROPOSAL.md)
and [completed roadmap](../archive/TARGET_SELECTION_PHYSICAL_REALIZATION_ROADMAP.md)
deliver concrete native selection, ABI handling, transfers, checked baseline
placement, symbolic frames, independently verified physical realization and a
whole-program pipeline now used in production. The implemented
[complete lowering migration design](../archive/COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_DESIGN_PROPOSAL.md)
and [archived roadmap](../archive/COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_ROADMAP.md)
deliver whole-program, no-fallback parity across the full language,
lifecycle, helper, data and artifact surface. AD06R accepts the checked
foundation's explicit transitional costs; the production cutover and direct-
backend retirement and cumulative review are complete. LA06 checked register
allocation is adopted and cumulatively reviewed through RA14; A22 is
complete. Scalar promotion and semantic SSA remain separate follow-ups.

**Current state:** the [architecture discovery](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md#5-checked-low-level-placement-and-emission)
and [checked placement contract](../compiler/PLACEMENT_CHECKING.md#production-register-allocation)
record the delivered boundary. ABI, clobber, alignment, trace, native-equivalence,
and spill coverage remain part of its regression gates.

### A23 — Develop conservative shared effect/alias queries

**Evidence:** static-lifecycle and reachability passes already describe
callable dependencies, while local redundancy analyses have their own
barriers. Skald's aliases are deliberately non-exclusive, and destruction
and shared ownership are observable.

**Direction:** start with conservative reusable summaries of reads, writes,
calls, allocation, termination, and ownership effects. Add alias precision
incrementally. Consumers should ask focused queries rather than each inventing
their own safety model. Do not merge independent verification with the analysis
it is intended to check.

**Planning/validation:** tracked in the existing
[alias/effect discovery](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md#7-conservative-alias-effect-and-ownership-knowledge)
and [optimization catalog](OPTIMIZATION_CANDIDATE_CATALOG.md). A first milestone
needs conservative fallback and overlapping-alias/destructor/callback tests.
This audit does not propose changing alias semantics, whole-world checking,
or the single-threaded language contract to make optimization easier.

## Local efficiency and code organization

### A24 — Cache provider directory listings per request

**Evidence:** [`probe_provider`](../../crates/skald-compiler/src/module/provider/lookup.rs)
reads each directory component for every logical module/provider lookup;
`select_directory_component` sorts the entire listing before selection.
Related modules repeatedly inspect common roots. A successful probe also
opens the file for readability before loading later reads its contents.

**Change:** measure filesystem operations for many sibling/nested imports,
then cache directory-name indexes for the duration of loading. Preserve exact
case preference, case-mismatch/collision reporting, provider ambiguity, error
precedence, symlink behavior, and deterministic ordering. Define the request's
filesystem-change semantics before caching failures or reusing open handles.

**First PR / validation:** cache successful directory listings only, with the
existing provider tests plus many-sibling imports and filesystem errors.
Avoid a persistent filesystem cache or import-order-dependent first-match
shortcut. No measured speedup is claimed.

### A25 — Use identity-indexed lookup for resolved bindings

**Status:** Complete (2026-09-12).

**Evidence:** the binding branch of
[`provisional_expression_type`](../../crates/skald-compiler/src/resolve/resolver/body/provisional_type.rs)
previously searched all scope-map values for an already selected `BindingId`.
Name lookup and identity lookup are different responsibilities. This repeated
scan sat on member/protocol resolution paths.

**Change:** retain a callable-local table of parameter/local type facts indexed
by their stable IDs; use scope maps only to select names. Keep receiver facts
explicit. For module path lookup, the separate linear
[`ProgramModuleTable::find`](../../crates/skald-compiler/src/module/metadata.rs)
is another measurement candidate, but does not justify a repository-wide
replacement of vectors with maps.

**First PR / validation:** index binding facts and check shadowing, nested
scopes, generic substitutions, and invalid IDs. Preserve deterministic
allocation and avoid duplicating authoritative mutable type state.

**Delivered:** callable-body resolution now owns a private
[`BindingTypeFacts`](../../crates/skald-compiler/src/resolve/resolver/body/binding_facts.rs)
table with separate dense parameter and local identity spaces. Lexical scopes
retain only name-to-identity selection and declaration spans. Every name-based
type consumer resolves the selected identity through the table, and the
provisional expression query performs the same direct lookup for retained
binding expressions. Local facts are recorded atomically with accepted locals;
receiver class remains an explicit callable fact. Exact identity checks reject
foreign-callable, out-of-range, and mismatched entries without name fallback.

Focused validation passed the three fact-table tests and all 351 resolver
tests, including nested shadowing, indexed loop bindings, generic
specialization, call targets, object places, assignments, and deterministic
resolved dumps. The full `make check` gate passed with 3,110 compiler unit
tests, integration and compile-fail documentation tests, runtime tests, and all
629 golden leaves. The Rust 1.82.0 workspace all-target check also passed.

### A26 — Split large dump renderers by responsibility

**Status:** Complete (2026-09-12).

**Implementation plan:**
[archived Phase Dump Renderer Ownership Roadmap](../archive/PHASE_DUMP_RENDERER_OWNERSHIP_ROADMAP.md).

**Evidence:** [HIR dumping](../../crates/skald-compiler/src/hir/dump/mod.rs) was
3,122 lines before its recursive-module split, while
[resolved dumping](../../crates/skald-compiler/src/resolve/dump/mod.rs) was
2,747 lines before its recursive-module split, and
[MIR dumping](../../crates/skald-compiler/src/mir/dump/mod.rs) was
2,100 lines before its recursive-module split.
Declaration, type, expression, lifecycle, and body formatting have grown
together. Shared byte/span/indentation helpers already exist in
[`dump_format.rs`](../../crates/skald-compiler/src/dump_format.rs).

**Change:** split each phase's renderer by these responsibilities behind its
current entry point. Reuse small formatting primitives, but do not create one
generic dump model that obscures phase-specific semantics.

**First PR / validation:** split one phase at a time; require byte-identical
dumps and independent-process determinism. File length alone is not a reason
to redesign the dump format or replace exact expectations.

**Delivered:** MIR, typed HIR, and resolved-program dumping now use recursive
private modules behind the unchanged `dump_mir`, `dump_preliminary_mir`,
`dump_hir`, and `dump_resolved` phase facades. Each phase retains its own
formatting vocabulary and shared renderer state while declarations, bodies,
values, aggregates, ownership, object navigation, generic metadata, and type
naming have cohesive implementation owners. No old monolithic `dump.rs`,
duplicate renderer, or cross-phase semantic abstraction remains.

The unchanged generic-module determinism fixture produced the same normalized
30,973-byte resolved, HIR, preliminary MIR, planned MIR, and final MIR stream
before and after the split. Existing exact expectations cover headings,
ordering, empty and conditional sections, quoted and UTF-8 names, spans,
generic/object/optional/array/shared forms, and trailing newlines. The complete
phase suites, dump-preserving rewrite coverage, cross-process phase-product
tests, full repository gate, and Rust 1.82.0 workspace check passed.

### A27 — Render diagnostics into one output buffer

**Status:** Complete (2026-09-13).

**Evidence:** [`render_diagnostics`](../../crates/skald-compiler/src/diagnostics/render.rs)
renders each diagnostic into a separate `String`, collects a vector, then
joins it. All renderers already use `fmt::Write` internally.

**Change:** add a private append/write entry point and keep the public
single-diagnostic `String` convenience wrapper. Append separators in the
outer loop. Profile source-location column scans separately before considering
additional caches.

**First PR / validation:** exact multi-diagnostic output, UTF-8, tabs, empty
diagnostics, and invalid-span fallback. This is a small allocation/readability
improvement, not an expected major compiler speedup.

**Delivered:** single and batch rendering now share one private append path.
Batch rendering writes diagnostics and separators directly into one `String`
without a per-diagnostic `String` vector, and label indentation and markers no
longer allocate temporary strings. The CLI's severity-filtered presentation
uses the same iterator-based crate-private boundary while the public
`render_diagnostic` and `render_diagnostics` APIs and their exact text remain
unchanged.

Exact owner tests cover ordered multi-diagnostic output, UTF-8 character
columns, tab-preserving marker alignment, empty diagnostics, and invalid-span
fallback. Focused diagnostics and CLI tests, public API coverage,
cross-process diagnostic determinism, all-target Clippy, the complete
repository gate, all 629 golden observations, and the Rust 1.82.0 workspace
check pass.

### A28 — Restore concise facades in selected hotspots

**Roadmap:** [Compiler Facade Ownership Roadmap](../archive/COMPILER_FACADE_OWNERSHIP_ROADMAP.md)

**Evidence:** [`typeck/program/mod.rs`](../../crates/skald-compiler/src/typeck/program/mod.rs)
mixes orchestration, diagnostic codes, type conversion, and declaration
validation. Resolver child files often inherit implementation imports through
`use super::*`; for example,
[`program/mod.rs`](../../crates/skald-compiler/src/resolve/resolver/program/mod.rs).
This makes ownership less visible during an unfamiliar change.

**Change:** extract cohesive implementations and keep the facade's public API
and stage outline easy to scan. Prefer explicit imports at responsibility
boundaries; avoid converting every small sibling module into a verbose import
list. Keep implementation files private and avoid widening visibility merely
to make a move compile.

**First PR / validation:** extract program diagnostics/type conversion as one
bounded change, or apply this during A09/A14. Compile all public paths and run
owner tests. Do not impose one-type-per-file or zero-logic `mod.rs` rules.

**Delivered:** the type-check program facade now presents the whole-program
stage sequence while private owners contain diagnostic vocabulary, type and
parameter conversion, capability categories, and declaration validation and
lowering. The resolver program facade and its direct responsibility modules
name their dependencies explicitly; local wildcard imports remain only inside
the tightly coupled generic-template and specialization contexts and their
tests. All existing public paths and diagnostic constants remain stable, no
visibility was widened, and focused type-check, resolver, public API,
phase-boundary, exact dump, and cross-process determinism coverage passed with
the full repository and Rust 1.82.0 gates.

### A29 — Remove obsolete rollout comments and broad allowances

**Status:** Complete (2026-09-13).

**Evidence:** [`passes/mod.rs`](../../crates/skald-compiler/src/passes/mod.rs)
says reachability is awaiting its first retention/backend consumers, which
already exist. It and [`mir/mod.rs`](../../crates/skald-compiler/src/mir/mod.rs)
have broad `allow(dead_code, unused_imports)` attributes. Generic template and
identity comments also describe already activated consumers. The lexer still
exports an integer-only
[compatibility name](../../crates/skald-compiler/src/lexer/scanner.rs) for the
numeric-literal error.

**Change:** remove stale staging comments, try removing broad allowances, and
scope any legitimate remaining suppression to its item with a current reason.
Inventory compatibility aliases and their callers before removal; the crate
is repository-internal, but downstream workspace tools still matter.

**First PR / validation:** one owner at a time, all-target Clippy and public API
tests. Preserve diagnostic codes and documented names even when internal Rust
names change. Historical wording in archives should remain historical.

**Delivered:** the pass facade no longer describes whole-program reachability
as awaiting consumers or suppresses warnings across that active subsystem.
Reachability facade exports now contain only production consumers, while
test-only query helpers compile only with their owning tests. The unused
future-only semantic-declaration vocabulary and obsolete array-capability
forwarder were removed.

The MIR facade no longer suppresses unused imports recursively. Unused rewrite
re-exports and observation-only accessors were removed or made test-only.
Remaining `dead_code` expectations are scoped to the edit, import, and
mutable-map owners that support fully tested rewrite operations awaiting a
production transformation, plus individual reserved operations and
conservative value-use roles. The closed rewrite-error enum has one reasoned,
item-scoped allowance because Rust 1.82 and current Rust disagree on its unused
variant lint. Active loop, path-condition, cleanup, specialization, template,
static-activation, provider, module, and package owners no longer carry
rollout-era dead-code annotations or comments.

The undocumented `MALFORMED_INTEGER_LITERAL` compatibility alias had no
workspace production caller and was removed. Lexer tests now use the current
`MALFORMED_NUMERIC_LITERAL` name; the stable `LEX002` diagnostic code and all
documented lexer names remain unchanged. Focused lexer, identity, MIR rewrite,
reachability, static-lifecycle, public API, and phase-boundary suites pass, as
do workspace all-target Clippy with warnings denied, the complete repository
gate, and the Rust 1.82.0 compatibility gate.

## Standard library, tests, and repository tools

### A30 — Share standard-library bounds normalization

**Evidence:** [`Vec`](../../std/std/vec.ska) repeats negative-index and slice
bound normalization in get/set operations; [`Str`](../../std/std/str.ska)
contains the same signed-index policy with different ownership afterward.

**Change:** introduce a small dependency-light helper returning normalized
indices/bounds, or first share helpers within each class. Preserve each public
operation's error message and the difference between copied Vec slices and
shared Str slices. Avoid pulling container dependencies into low-level helpers
and creating new canonical-module cycles.

**First PR / validation:** consolidate Vec's own bounds logic, then evaluate
cross-module reuse. Cover negative extremes, omitted endpoints, empty/end
slices, reversed bounds, overlapping assignment, and exact diagnostics.

### A31 — Avoid mandatory string-to-array copies for output

**Evidence:** [`write_stdout` and `write_stderr`](../../std/std/io.ska) call
`Str.to_bytes()` before every write; [`to_bytes`](../../std/std/str.ska) returns
an array slice copy. `_write_stdout_line` repeats this path for the newline.
Reading also constructs an intermediate byte array before `Str.from_bytes`.

**Change:** investigate a bounded read-only byte view or a focused internal
string I/O bridge that can retain the owner and pass a pointer/length without
exposing mutable backing or raw pointers to ordinary source. The C runtime
already consumes pointer/length; the missing contract is above that boundary.

**First PR:** count allocations/copies and specify the lifetime/private-storage
contract before implementation. **Validation:** empty and sliced strings,
embedded NUL and non-UTF-8 bytes, partial writes, failed writes, and owner
lifetime. Keep public `to_bytes` copy semantics unchanged. This may require
language-item/intrinsic work and is not just a local replacement of one call.

### A32 — Measure and reduce Map/Vec copy traffic

**Evidence:** [`Map._rehash`](../../std/std/map.ska) snapshots four backing
arrays, unwraps entries into owning locals, and passes them into `_insert_new`;
`_insert_new` takes an owning key even when some callers hold a read-only alias.
[`Vec`](../../std/std/vec.ska) grows and slices through array copy/assignment.
Skald's copy constructors can be observable, so fewer source temporaries do
not automatically mean a valid optimization.

**Change:** benchmark primitive and owning element types, count actual
copy/destruction operations, and remove only proven redundant traffic. A
read-only key parameter for internal insertion is a candidate, not a blanket
solution; overload and lifecycle behavior must be checked. Bulk ownership
transfer would need an explicit language/compiler contract.

**First PR / validation:** add a focused Map rehash benchmark beside the
existing Vec benchmark and freeze collision, tombstone, replacement,
self-aliasing, and destructor observations. Fix A05 first. Keep representation
changes separate from generic optimizer work in the catalog.

### A33 — Consolidate test plumbing while preserving independent checks

**Status:** Complete (2026-09-13).

**Design proposal:**
[Test Plumbing Ownership Design Proposal](../archive/TEST_PLUMBING_OWNERSHIP_DESIGN_PROPOSAL.md).

**Roadmap:**
[Test Plumbing Ownership Roadmap](../archive/TEST_PLUMBING_OWNERSHIP_ROADMAP.md).

**Evidence:** compiler
[pipeline determinism tests](../../crates/skald-compiler/tests/pipeline_determinism.rs)
spanned 2,913 lines before the staged recursive-module split; pipeline tests
and reporting tests also contain large feature-specific fixture groups.
Compiler [`test_support`](../../crates/skald-compiler/src/test_support.rs) and
[MIR fixtures](../../crates/skald-compiler/src/mir/test_fixtures.rs) already
provide reusable foundations. Golden process tests retain additional temporary
fixture and subprocess setup.

**Change:** split large suites by responsibility and share repeated source-to-
checkpoint, temporary directory, subprocess, and assertion plumbing within the
appropriate test owner. Keep negative MIR builders capable of deliberate
corruption; tests must not become consumers of the same production proof that
they are supposed to challenge. Use complete golden behavior for cross-phase
contracts and local tests for phase invariants.

**First PR / validation:** migrate the determinism subprocess harness and one
fixture family, then compare the discovered test inventory. Preserve the
delivered A01–A05 crash, nontermination, pipe, capture, and overflow regressions;
add focused characterization only for new shared helper behavior. Preserve
intentionally independent-process determinism and native equivalence checks;
do not delete similar-looking tests solely to shorten the suite.

**Delivered:** compiler integration tests now own one bounded subprocess and
temporary-resource boundary. The determinism binary is a concise 53-case
registry over recursive semantic generators; every case still launches two
independent processes, and all 13 permutation cases still supply distinct
source or provider orders. Driver reporting and pipeline tests have explicit
responsibility modules while retaining their 18 and 42 tests. Golden planning
and process tests depend only on low-level resources, while compiler,
scheduler, and reporting tests compose the high-level fixture. The golden
support facade has focused temporary, fake-tool, fixture, and spec-writer
owners. MIR test fixtures retain their independent corruption-capable
constructors and existing recursive checked-operation and I/O families.

The final sorted inventories were compared directly with revision
`f1bdae7171a7a2219cd4d33c5ffdb1828a871b48`. The compiler library remains at
3,148 tests; exactly 60 fully qualified names gained the reviewed reporting or
pipeline responsibility prefix, with every leaf name preserved. The
determinism inventory is byte-identical at 53 names and SHA-256
`c04091410676bb92fc34d395ad06ec986502f726e84a3a03d8982e2287f2e1f0`.
Golden integration binaries retain all 79 original names and add three direct
temporary-workspace contract tests, for 82 integration tests; the complete
`skald-golden --tests` selection rises from 112 to 115 for the same additions.
The archived roadmap records the complete prefix map and inventory hashes.

The ordinary manifest-derived workspace gate continues to select the A01–A06
expression-depth process watchdog, full-duplex linker regression,
deadline-through-pipe-completion cases, bounded stream and file captures,
Map/Vec capacity goldens, and all `skald-binary64` tests. Validation passed all
focused owner suites plus `cargo fmt --all -- --check`,
`cargo clippy --locked --workspace --all-targets -- -D warnings`, `make check`
with 629 golden leaves, `make golden-determinism-test` with 1,032 compiler and
922 native processes, `make msrv-check`, the documentation checker, and
`git diff --check`.

### A34 — Establish reproducible cleanup measurements

**Status:** Complete (2026-09-09).

**Evidence:** [range](../../scripts/measure_range_loops.py) and
[Vec](../../scripts/measure_generic_vec.py) scripts duplicate timing and error
helpers, use fixed build directories, and launch subprocesses without
timeouts. The [trace benchmark](../../scripts/measure_panic_runtime_trace.py)
has a separate harness. Current Make benchmark targets build debug `skac`.
The [MIR measurement tool](../../crates/skald-mir-measure/src/measure.rs)
already offers structured checkpoints and optional operational context.

**Change:** retain workload-specific metrics but share minimal process/timing/
artifact helpers. Record compiler profile, revision/dirty status, target,
runtime trace policy, resolved pass schedule, input size, and repetitions.
Use unique run directories and watchdogs. Pair or alternate native variants
to reduce order effects; record dispersion as well as medians.

**First PR:** capture a baseline with small source, many modules, many generic
applications, large callable CFGs, nested ownership, and the existing native
workloads. Separate compiler wall time/peak memory from native time and code
size. **Validation:** repeated runs preserve semantic results and deterministic
metrics, timing noise does not fail ordinary `make check`, and operational
metadata is excluded from deterministic projections. Use this before A10,
A17, A19, A22, A24, A31, or A32.

**Delivered:** a documented `make cleanup-baseline` procedure now measures 19
reviewed compile and native workloads with the optimized assertion-enabled
compiler. Reports record repository/compiler identity, target, trace policy,
source inventory, the resolved 17-occurrence MIR schedule, repetition policy,
deterministic assembly hashes and sizes, and repeated native-result digests.
Compiler wall time and peak RSS, executable-build cost, and native timing live
in a separate operational section with medians and median absolute deviations.
Every invocation uses a unique artifact directory and every child process has
a process-group watchdog. Paired native variants alternate execution order.
The existing range, generic-Vec, and panic-trace tools reuse the same bounded
process, timing, ordering, and artifact helpers while retaining their focused
metrics; Make targets now consistently use the `golden` compiler profile.

The helper unit suite covers timing dispersion, alternating order, unique run
directories, process-group deadlines, and exclusion of operational metadata
from deterministic projections. The complete 19-workload baseline preserved
repeated assembly and native semantics. Focused measurements for all three
existing scripts, documentation validation, `git diff --check`, and the full
`make check` gate pass, including all 628 golden leaves.

### A35 — Preserve snapshot aggregation's saturation flag

**Status:** Complete (2026-09-09).

**Evidence:** [`merge_snapshot`](../../crates/skald-mir-measure/src/aggregate.rs)
passes `&mut target.saturated` to `merge_named_pairs`, then overwrites the flag
with an OR of child-category and source flags. Overlap-only overflow can thus
produce a saturated count with `saturated == false`. Existing tests exercise
the arithmetic helper and candidate aggregation, not this complete path.

**Change / first PR:** make snapshot saturation sticky, including flags set
while merging overlaps and earlier snapshots. **Validation:** merge overlap
counts `u64::MAX` and `1` with otherwise unsaturated inputs, then merge zero;
both the snapshot and total report must retain the flag. This is a directly
observed arithmetic-reporting defect, not a claim that normal corpora approach
this count.

**Delivered:** snapshot aggregation now accumulates the existing saturation
state when folding structure, candidate, overlap, and source flags. An overlap
regression drives the complete workload-to-totals path with `u64::MAX`, then
`1`, then `0`; the count remains clamped, and both the checkpoint snapshot and
top-level totals remain marked saturated. The measurement contract documents
that sticky behavior. The focused measurement suite, full `make check` gate,
Rust 1.82.0 check, and all 628 golden leaves pass.

### A36 — Preserve raw compiler stderr in golden observations

**Status:** Complete (2026-09-13).

**Roadmap:**
[Raw compiler stderr observation roadmap](../archive/GOLDEN_COMPILER_STDERR_OBSERVATION_ROADMAP.md).

**Evidence:** before this cleanup, compile-fail handling in
[`compile/invoke.rs`](../../crates/skald-golden/src/compile/invoke.rs) mutated
`ProcessObservation` through `strip_stderr_prefix`. Its process-layer helper
replaced every non-overlapping occurrence of the bytes, rather than just one
leading prefix, so the stored observation lost the original child bytes.

**Change:** preserve raw process output and make normalized comparison bytes
an explicit expectation-layer view. Give the replacement operation an honest
name and document whether it is path normalization or general byte removal.
Do not silently change existing matcher semantics during the ownership move.

**First PR / validation:** repeat path occurrences, binary bytes, matching text
inside diagnostic messages, and raw versus normalized report views. Preserve
current golden expectations and deterministic comparison behavior.

**Delivered:** `ProcessObservation` now retains the compiler's exact bounded
stderr. Each `CompilerObservation` owns a private diagnostic view that borrows
unchanged bytes or stores a normalized result only when the planned absolute
fixture path occurs. Compile-fail matching, diagnostic determinism, and
compiler reports use that explicit view; successful compilation, capture
overflow, and pipe failures continue to inspect the raw process. The planned
input and explain output now call this operation a diagnostic path prefix and
document that every non-overlapping occurrence is removed.

Binary integration coverage separates raw and normalized bytes across repeated
and adjacent prefixes, a path embedded in message text, two compiler
repetitions, all report formats, matcher metadata and offsets, a non-path
determinism difference, and capture overflow. The complete `skald-golden`
suite, workspace all-target Clippy, `make check` with all 629 golden leaves,
the Rust 1.82 workspace check, formatting, documentation links, and diff
hygiene pass.

### A37 — Simplify literal selection and bound glob matching

**Evidence:** [`selection/glob.rs`](../../crates/skald-golden/src/selection/glob.rs)
allocates a `(pattern length + 1) × (value length + 1)` memo table for every
match and recurses over byte positions, including literal patterns.

**Change:** add direct equality for patterns without stars. If profiling or
long-input tests justify more, tokenize patterns once and use bounded iterative
matching with rolling state. Keep the deliberately small `*`/`**` grammar and
its `/` and `:` component boundaries; a third-party glob language may have
different semantics.

**First PR / validation:** literal, empty, component, recursive, repeated-star,
and long patterns, plus existing canonical leaf selection tests. Avoid a
large selection framework for a small local optimization.

### A38 — Refresh current behavior and shorten active indexes

**Status:** Complete (2026-09-09).

**Evidence:** the root [README](../../README.md) says the compiler accepts one
UTF-8 file and still describes declaration-wide eager statics awaiting a
reachability cutover. The [static-field contract](../language/STATIC_FIELDS.md)
and implemented driver describe the delivered behavior. The
[active roadmap index](README.md) was 248 lines at the audited revision, much
of it narrating completed
deliveries despite having no implementation roadmap in progress.

**Change:** make the root overview accurately describe one selected entry and
its reachable modules and the current reachability-gated lifecycle. Keep the
active index to actionable work, status, next step, and dependencies; link to
the archive for completed records. Trim repeated rollout/status inventories
in living architecture documents, keeping one authoritative contract per fact.

**First PR / validation:** correct the root overview and simplify the index,
then tackle living documents by owner. Preserve archive history and incoming
anchors or provide compatible anchors during moves. Run `make docs-check` and
manually compare behavior claims with source: a passing link checker does not
detect stale semantics.

**Delivered:** the root overview now describes selection of one positional or
logical entry module, reachable import-closure loading, whole-world declaration
checking, and the implemented entry-rooted active-static lifecycle. The active
roadmap index is reduced from 256 lines of repeated completed-delivery history
to a 26-line index of the three actionable records, each with status, purpose,
next step, and dependencies; the archive remains the history owner. Related
language, phase, driver, reporting, and backend summaries no longer present
the delivered static-activation cutover as future work. Their current-contract
headings and all incoming links, including links from archived records, were
updated together. The claims were compared with the request, module-graph, and
static-activation owners and their existing tests. No product behavior changed,
so no new behavior test was added. `make docs-check` and the full `make check`
gate pass, including all 628 golden leaves.

### A39 — Define and test the documentation checker's Markdown subset

**Status:** Complete (2026-09-13).

**Evidence:** [`markdown.rs`](../../crates/skald-docs-check/src/markdown.rs)
implements its own link/fence/heading parser. Fence state remembers only the
marker character, so three backticks can close a four-backtick fence; closing
line syntax is not distinguished from opening syntax. Reference definitions
are checked, but reference uses are not resolved as a complete Markdown model.

**Change:** state the accepted subset and fix demonstrated fence/heading/link
edges, or evaluate a maintained Markdown parser if broader syntax is wanted.
Keep repository index policy separate from syntax parsing. A new dependency
should be justified by less maintenance, not merely completeness.

**First PR / validation:** long fences containing shorter fences, closing
markers with trailing text, escaped/nested labels, reference uses, and duplicate
heading slugs. The checker must neither invent links inside code nor silently
skip real repository links.

**Delivered:** the dependency-free parser now retains each fence's marker and
opening width, accepts only whitespace after a closing fence, and keeps shorter
or trailing-text marker runs inside the fenced block. A document-level second
pass resolves forward, full, collapsed, and defined shortcut reference links
through normalized labels while reporting undefined explicit references at
their use sites. Balanced and escaped label delimiters and escaped destination
punctuation are handled without weakening inline-code exclusion. Duplicate ATX
headings continue to receive deterministic source-order suffixes. The living
[documentation guide](../README.md#checked-markdown-subset) defines the exact
checked subset and its exclusions.

Focused tests cover both fence failures, nested and escaped labels, every
supported reference form, undefined and missing reference destinations,
duplicate headings, code exclusion, encoded destinations, local anchors, and
required indexes. `make check` passed with 3,148 compiler unit tests, 14
documentation-checker tests, runtime coverage, and all 629 golden cases. The
Rust 1.82.0 workspace all-target check also passed.

### A40 — Reconsider the measurement tool's private SHA-256

**Evidence:** [`digest.rs`](../../crates/skald-mir-measure/src/digest.rs)
implements SHA-256 locally and checks the empty and `abc` vectors. This is a
standard primitive unrelated to compiler semantics, unlike the intentionally
owned binary64 facade.

**Change:** decide whether a small maintained hash dependency is preferable
to carrying the implementation. If retaining it, add multi-block and padding
boundary vectors and clarify that the digest identifies measurement bytes;
this audit does not identify a cryptographic vulnerability.

**First PR / validation:** compare lengths around 55/56/63/64 bytes and long
inputs, preserving the existing digest format. Do not change the report schema
or use an unstable general-purpose hash as a replacement. Check MSRV if adding
a dependency.

### A41 — Make runtime build configuration visible in artifacts

**Status:** Complete (2026-09-13).

**Evidence:** [`runtime/Makefile`](../../runtime/Makefile) builds objects and
the archive under one default directory, with prerequisites based on source
and header timestamps. Changing `CC`/`CFLAGS` does not itself make existing
objects stale. This can invalidate comparisons between ordinary, instrumented,
or alternate-compiler builds.

**Change:** use distinct configured build directories or a small compiler/flags
stamp prerequisite. Document the artifact configuration in benchmark output.
Keep `make check` as the automation interface; adding repository CI is not
needed. The runtime's allocation, panic, and I/O split is already appropriate.

**First PR / validation:** changing flags must rebuild the intended archive;
an identical invocation should stay incremental. Retain existing ABI version,
symbol inventory, C layout assertions, allocation-failure, I/O, and
allocation-free panic tests. Do not centralize the deliberately different
panic and ordinary I/O error policies just because both use `write`.

**Delivered:** the runtime build now writes a versioned `build-config.txt`
beside its archive with the selected compiler, archiver, and effective flags.
Every compiled runtime and test product depends on that record. The recipe
preserves the record's timestamp when its contents are unchanged and removes
products before replacing a changed record, so compiler or flag changes
cannot reuse stale objects even on filesystems with coarse timestamps. The
runtime's required language, warning, and include flags remain effective when
callers override `CFLAGS`.

The shared measurement support validates the configuration record and reports
its path and fields together with the runtime archive path and SHA-256 digest.
Cleanup-baseline, generic-Vec, panic-trace, and range-loop measurements all
include that identity, including when `SKALD_RUNTIME_ARCHIVE` selects a custom
archive. Runtime and measurement documentation describes the record and the
panic-trace JSON object's updated shape. An isolated regression test uses
compiler and archiver wrappers to prove that identical invocations remain
incremental while changed flags or compiler commands rebuild all three
runtime objects and the archive. The focused runtime suite, nine measurement
support tests, four small benchmark smoke runs, and the full `make check` gate
pass; the latter includes 3,148 compiler unit tests, seven runtime harnesses,
and 629 golden cases. The Rust 1.82 MSRV check also passes.

### A42 — Rename sequential execution products used by both schedulers

**Evidence:** the
[parallel scheduler](../../crates/skald-golden/src/execute/scheduler/coordinator.rs)
accepts `SequentialOptions` and returns `SequentialExecution`. These types
describe common stage policy/results as well as sequential execution, so their
names now obscure their ownership.

**Change:** choose behavior-oriented names such as stage execution options and
suite execution, keeping scheduler policy distinct. Use temporary re-exports
only if they materially simplify callers; this is repository tooling.

**First PR / validation:** rename types/imports and documentation without
changing scheduling or JSON/JUnit fields. Run both scheduling paths and report
tests. Keep this opportunistic; it should not block A03's deadline repair.

### A43 — Add narrow automated phase-dependency checks

**Status:** Complete (2026-09-11).

**Evidence:** A07/A08 contradict the documented forward-dependency goal while
compiling successfully inside one crate. The
[binary64 API tests](../../crates/skald-binary64/tests/public_api.rs) already
demonstrate focused checks that keep implementation dependencies confined.
Rust `pub(crate)` alone cannot express every intended phase relationship.

**Change:** establish a small allowed-dependency policy for phase roots and
check production imports with a Rust-aware mechanism or a deliberately limited,
tested source check. Cover grouped imports, qualified references, and test
exclusions. Use compiler-enforced visibility/compile-fail tests for seals and
mutation authority, where those are stronger than source scanning.

**First PR / validation:** encode current intended boundaries and documented
temporary exceptions, then remove A07/A08 exceptions as their fixes land.
Ensure the checker detects a deliberately introduced reverse edge without
flagging legitimate lowering inputs or test-only dependencies. Consider crate
splitting only after boundaries stabilize and build measurements justify it.

**Delivered:** the compiler's phase-boundary integration test now enforces an
explicit direct-dependency allowlist across the source, lexer, syntax, module,
resolution, HIR, type-checking, MIR, pass, backend, reporting, and driver roots.
The policy rejects the former module-to-driver and resolution-to-type-checking
directions while admitting documented phase inputs such as module products in
HIR and MIR. Neutral support modules remain outside the phase-root matrix.

The deliberately limited scanner recognizes direct and grouped `crate` paths,
raw identifiers, and `super` paths that escape the owning phase. It ignores
comments and literals and excludes repository test and fixture conventions.
Focused tests cover those parsing limits, a synthetic reverse edge, legitimate
lowering inputs, test-source classification, and exception scope. Violations
include source lines, and the guard reports an exception once its matching edge
becomes stale.

One exact temporary exception permits `mir/retain/mod.rs` to consume the
pass-owned, sealed whole-program reachability result. The exception cannot
spread to another MIR file and is documented in the phase contract. Rust
visibility and existing compile-fail documentation tests continue to enforce
opaque seals and mutation authority where compiler enforcement is stronger.

Validation passed through the focused seven-test phase-boundary suite, the full
`make check` gate with 3,091 compiler unit tests, 53 process-determinism tests,
runtime and documentation checks, 21 compile-fail documentation tests, and all
628 golden leaves, plus the Rust 1.82.0 workspace all-target check.

## Recommended implementation order

The [retrospective readiness table](../archive/CLEANUP_RETROSPECTIVE_REVIEW.md#r04--final-acceptance-and-readiness)
governs dependencies on the reviewed frontend contracts. The publication
ownership prerequisite is complete; future publication fields must join an
owned product and the exhaustive assembly, while rejection changes must
preserve the documented selection and partial-error contracts. Narrow fixes
may proceed with a bounded task and tests. Cross-phase, representation and
substantial algorithm changes require a design decision before PR-sized
implementation tasks.

This is a selection guide, not a promise that an entire tranche fits one PR.
Each selected change should acquire an owner, focused test plan, measurable
exit criteria, and any necessary contract decisions in its own roadmap.

1. **Repair demonstrated failures and gate coverage.** Start with A01, then
   A02/A03, A05, and A06. A04 follows the process-lifetime design so capture
   limits cannot reintroduce deadlocks. A35 is a separate tiny reporting fix.
2. **Restore reliable guidance and gather baselines.** A38 and A34 can proceed
   independently. Capture compile/native evidence before performance-sensitive
   changes, and retain all reproducers as regressions in their owning suites.
3. **Fix dependency ownership before moving large implementations.** A07 is
   independent. Settle A08's neutral capability contract and A09's publication
   boundary together, but implement them in separate PRs. Add A43's checks.
4. **Reduce repeated frontend and MIR work.** A09 guided A10/A11/A12, and A25
   completed their remaining callable-local binding lookup work. A18 preceded
   the completed cross-pass analysis reuse in A19. A17 is closed with its
   measured no-go result and narrower follow-up recorded separately.
5. **Decompose code along those established responsibilities.** A14, A20, and
   A21 established patterns that A26, A28, A29, and A33 should follow while
   preserving current products and diagnostics.
   A13 must cooperate with the actual tree-depth fix rather than merely hiding
   recursion in a helper.
6. **Select measured runtime and representation investments.** A30 is bounded;
   A31/A32 need ownership observations. A15 needs its inventory/design first.
   A22/A23 remain distinct larger projects tracked with the existing
   optimization work. The remaining tool improvements are independent.

For every implementation PR, preserve stable identity allocation, declaration-
wide semantic checking, exact reachable execution roots, proof-to-final seals,
evaluation/cleanup order, observable copies and destruction, permissive alias
semantics, ABI, and deterministic diagnostics/dumps unless that PR explicitly
changes an agreed contract. Expected-output updates must explain behavior
changes; they are not evidence of equivalence by themselves.

Use focused owner tests while developing, then the repository's `make check`
gate for implementation delivery. Run `make msrv-check` when manifests, Rust
APIs/syntax, or supported toolchains change. Structural Rust moves require
formatting and all-target compilation; source/native changes require relevant
goldens and runtime checks. Keep timing thresholds in controlled benchmark
runs rather than ordinary correctness tests.

## Work that should not become cleanup by default

- Do not merge AST, resolved IR, HIR, and MIR. Shared semantic descriptors are
  different from shared phase products.
- Do not replace independent verifiers with producer assertions, remove seals,
  or skip normalization to reduce compile time.
- Do not rewrite the small C runtime, move ordinary library behavior into C,
  or change its ABI to accommodate a cosmetic refactor.
- Do not add SSA, incremental compilation, a universal query system, a plugin
  pass registry, or more targets without a separately chosen objective. The
  [optimization catalog](OPTIMIZATION_CANDIDATE_CATALOG.md) already records the
  relevant larger possibilities and dependencies.
- Do not substitute broad string interning, arenas, pervasive boxing, or map
  replacement for measured allocation/lookup hotspots.
- Do not judge test duplication or large files solely by line count. Repeated
  independent semantic checks and exhaustive IR matches are often valuable.

## Audit validation and reproducibility

The audit built the current debug compiler and golden library with
`cargo build --offline --locked -p skald-golden --lib -p skac`, ran the explicit
binary64 suite, and ran `make docs-check`. Source/build observations above are
distinct from those executed checks. Probe sources and outputs were placed in
temporary directories; no compiler, library, runtime, or test implementation
was changed as part of this audit.

The process reproducers linked a temporary Rust program against the just-built
workspace libraries. The golden case used the public `ProcessCommand` and
`run_process` API; the linker case used `Toolchain::link_assembly`, an existing
temporary file as its archive input, and an executable fake linker. The latter
tested process mechanics rather than a real link. External watchdogs terminated
the intentionally stuck processes; compiler abort probes disabled core dumps.

The expression case can be reconstructed by generating a validly named
`chain.ska` containing 1,000 `1` terms joined by ` + ` in `main`'s return
expression and invoking debug `skac --emit asm`. Run it under a process
watchdog, not inside an in-process panic assertion.

The container case was:

```ska
from std::map import Map;
from std::u64 import BoxU64;

fn main() -> i64 {
    var values: Map<BoxU64, i64> =
        Map<BoxU64, i64>.with_capacity(18446744073709551615u);
    return (i64) values.capacity();
}
```

Compilation succeeded; the resulting program exceeded a one-second watchdog.
The unchecked doubling loop explains the nontermination independently of that
timing observation. Performance candidates elsewhere in the audit require
their own baselines and do not inherit a performance claim from these probes.

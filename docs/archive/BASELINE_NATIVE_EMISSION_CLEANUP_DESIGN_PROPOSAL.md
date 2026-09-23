# Baseline Native Emission Cleanup Design Proposal

Status: accepted, frozen, implemented, and archived on 2026-09-22. Delivery is
recorded by the [baseline native emission cleanup roadmap](BASELINE_NATIVE_EMISSION_CLEANUP_ROADMAP.md).
Source assessment: `af1d4288`. Parent workstream:
[LA05R native baseline recovery](../roadmaps/LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md).
Retained evidence:
[native baseline recovery static investigation](../../tests/measurements/low_level_compiler/native_baseline_recovery_af1d4288/README.md).

## Purpose and completion boundary

Remove three fixed costs from the adopted low-level backend before x86 address
mode formation and register allocation:

- preserve only callee-saved resources that a placement actually overwrites;
- emit only the data closure required by the selected artifact policy; and
- lay out the physical entry first and encode a jump to the immediately
  following block as fallthrough.

These corrections are independently useful and do not require liveness,
register residency, spilling, instruction selection changes, or a new optimizer
framework. They must preserve the checked placement contract, symbolic frame
planning, physical verification, typed artifact dependencies, deterministic
output, and the current x86-64 SysV ABI.

This design is complete when ordinary baseline placements no longer allocate
callee-save storage for untouched preserved registers, reachable artifacts omit
unreferenced private data while complete artifacts remain definition-complete,
and each callable enters its prologue without the two unconditional trampoline
jumps measured today. Observable program behavior must remain unchanged and the
complete native test corpus must continue to pass.

This proposal does not include x86 object-address folding. That transformation
changes the selected instruction vocabulary and has a separate design boundary.
It also does not promise broad frame-size or runtime recovery: whole-callable
homes for selected values remain until LA06 allocation.

## Evidence and current ownership

The production u64-while assembly has two callables. It executes ten
callee-save stores, fifteen restores across its return sites, and four
entry/prologue jumps even though no preserved GPR is otherwise mentioned. It
also emits thirteen unreferenced failure strings. The scalar/call witness has
250 saves, 300 restores, 100 entry/prologue jumps, and eight unreferenced
private data definitions.

The causes are separate:

| Cost | Current behavior | Owning correction |
| --- | --- | --- |
| Preserved registers | Shared baseline placement allocates all target-declared `CalleeSave` slots before it knows which resources the finished placement overwrites | Shared placement finalization derives the exact preservation set from the completed draft |
| Private data | Physical program rendering concatenates every lowered and target-declared data definition | Physical program closure selects data roots according to `ArtifactPolicy` and follows initializer relocations |
| Entry jumps | Physical realization appends the prologue block after selected blocks; rendering first jumps to it, and the prologue jumps back to the source entry | Realization publishes entry-first physical order; rendering aliases the callable symbol with that entry and elides only a jump to the next emitted block |

The selected and physical receipts already retain typed artifact references.
Planning already distinguishes complete and reachable roots, including active
static-storage roots. The physical state verifier already seeds original
callee-saved contents and rejects a return that does not restore them. The
design uses these existing authorities rather than adding parallel facts.

## Design decisions

### Finalize preservation from placement writes

Callee preservation belongs after ordinary placement decisions and before the
draft crosses independent placement checking. A shared placement finalizer
derives which canonical preserved views may be overwritten by the completed
draft. Its inputs are the draft, selected operand descriptions, and immutable
target resource facts.

The derived set includes a preserved view when any overlapping resource is:

- the destination of a placement transfer;
- transfer scratch;
- assigned to an instruction definition or scratch operand; or
- covered by an instruction clobber.

The analysis is conservative about overlap and preservation width. A narrow
write to part of a preserved GPR requires saving and restoring the target's
canonical preserved view. Merely reading an incoming preserved resource does
not require a save.

For each derived view, finalization allocates one whole-callable
`StoragePurpose::CalleeSave`, prepends its save to the entry transfers, and
appends its restore after ordinary return transfers at every return site. Saves
must precede any entry movement that could overwrite the resource; restores
must follow result and argument movements but precede the physical epilogue.
Ordering is deterministic by target view identity.

Baseline production is restructured into ordinary placement followed by this
finalizer. The finalizer is shared placement machinery so LA06 can use the same
preservation rule when an allocator starts assigning preserved registers. It
does not infer liveness, choose registers, or trust target-specific assembly.

Independent placement and physical verification remain unchanged in
authority. They must still reject missing, partial, stale, or incorrectly
ordered preservation. The finalizer produces an untrusted draft; successful
checking remains the only publication boundary.

### Derive emitted data closure at physical program completion

Planning continues to declare and validate the complete typed data catalog.
Lowered and selected program inventories may continue to retain definitions
needed for phase checking and inspection. Emission policy belongs to physical
whole-program completion, where all verified callable receipts and concrete
data definitions are available.

For `ArtifactPolicy::Complete`, physical completion emits every validated data
definition, preserving current behavior. For `ArtifactPolicy::Reachable`, it
computes a deterministic transitive closure from:

- data artifacts referenced by completed physical receipts;
- explicit reachable plan roots whose artifact is data, including active
  static storage; and
- data artifacts referenced by initializers of already reached definitions.

Callable, runtime, external, and TLS dependencies encountered during traversal
remain validation obligations but do not become data definitions. Every reached
data key must resolve to exactly one definition across lowered and target data;
missing or duplicate definitions are structured program errors. Definitions
outside the reached set are not rendered.

The existing complete catalog continues to own symbol assignment. Filtering
therefore does not renumber retained private symbols or make names depend on
traversal order. Rendering retains its canonical keyed order and section
selection. Failure messages are removed only when no verified instruction,
initializer, or explicit root requires them; planning does not special-case or
delete the shared failure catalog.

This is an emission closure, not a new reachability analysis over source or
MIR. It consumes the artifact references already verified by earlier phases.

### Make entry order explicit and fallthrough an encoding choice

Physical realization constructs the entry/prologue block first, followed by
selected blocks in their existing deterministic order and then any forward
transfer blocks. Physical block IDs continue to equal vector positions; the
entry therefore becomes block zero. The selected source-entry block follows
it directly for the current realization strategy.

Rendering writes the callable symbol immediately before the entry block label,
so both names denote the same address and no symbol-to-entry jump is needed.
When a verified unconditional `Jump` targets the next block in emitted order,
the renderer emits no instruction and execution falls through to that block's
label. The verified physical model retains the explicit jump and CFG edge; only
its final machine encoding is empty.

The omission is legal only for an unconditional jump at the terminating
position of a block and only when its target is exactly the next emitted block.
All other jumps remain explicit. This proposal does not invert conditions,
reorder selected blocks for profitability, merge blocks, remove labels, or
introduce a general peephole framework.

Physical inspection continues to show the verified explicit jump. Assembly
inspection shows its fallthrough encoding. This distinction is deliberate:
the former describes checked control flow, while the latter describes one
equivalent target encoding. Focused renderer tests and assembler/native tests
cover the equivalence.

### Keep measurement diagnostic and scoped

This cleanup has structural acceptance criteria rather than a wall-clock
speedup threshold. The u64-while witness should lose all 25 callee
saves/restores, all four entry/prologue jumps, and all thirteen unreferenced
failure strings. The scalar/call witness should show the corresponding
repository-wide reductions. Static counts and artifact hashes are recorded at
the implementation checkpoint.

Native time can be noisy and most remaining hot-path traffic is outside this
design, so a failure to measure a large runtime improvement does not invalidate
correct structural cleanup. Any regression in runtime, native text, frame
traffic, or compile cost must still be investigated before closure.

The later LA05R checkpoint, after address-mode formation, reruns the full
foundation comparison and decides whether LA06 begins. This cleanup does not
make that final decision by itself.

## Preserved contracts

- The x86-64 SysV calling convention, frame pointer, stack alignment, incoming
  and outgoing ABI areas, and return-value behavior do not change.
- Placement producers remain untrusted; independent checking proves content,
  clobber, transfer, and preservation correctness.
- Frame planning continues to derive storage from checked placement. There is
  no frame-layout special case for this cleanup.
- Complete artifact mode remains definition-complete. Reachable mode retains
  explicit data roots and the full transitive typed dependency closure.
- Runtime-trace enabled and omitted policies retain their exact TLS, context,
  location, and diagnostic behavior.
- Physical dumps remain deterministic and describe checked physical CFGs.
  Assembly remains deterministic and executable by the supported system
  assembler.
- No source, HIR, MIR, LIR, selected opcode, public compiler API, diagnostic,
  or optimization-profile spelling changes.

## Rejected approaches

- **Disable all baseline callee saves.** Current measured placements happen not
  to use preserved GPRs, but fixed constraints or LA06 allocation may do so.
  Preservation must follow actual writes.
- **Keep preservation x86-specific.** The placement contract already models
  preserved views generically, and a target-local bypass would duplicate the
  rule needed by future allocation and AArch64.
- **Filter failure messages during planning.** This would special-case one data
  family, move emission policy into semantic planning, and miss dormant literal,
  descriptor, trace, or target data.
- **Change lowered program closure to discard declarations immediately.**
  Earlier phases still use the complete validated catalog and definitions for
  checking and inspection. Physical completion has the concrete publication
  inputs and is the narrow owner of emission.
- **Delete jumps from the physical draft.** Independent physical state checking
  relies on explicit CFG termination. Fallthrough is an equivalent encoding of
  a verified edge, not hidden control flow in the draft.
- **Add general block scheduling or branch inversion.** Those transformations
  require separate profitability and correctness decisions and are not needed
  to remove the measured entry trampolines.
- **Fold frame-object addresses in the renderer.** Address-mode formation must
  be represented and verified before placement; it is the next focused LA05R
  design.
- **Add local value forwarding.** Broad forwarding would duplicate allocator
  responsibilities without liveness, spilling, or a coherent adoption test.

## Validation

Placement-focused tests cover no-use, narrow-overlap, definition, scratch,
transfer-destination, clobber, multiple-return, and malformed preservation
cases. They verify exact `CalleeSave` storage and transfer ordering through the
same independent checker used in production. Existing cross-bank preserved-bit
tests remain authoritative.

Physical program tests cover complete versus reachable policy, explicit static
roots, direct receipt references, transitive data initializers, target data,
missing/duplicate definitions, stable symbol naming, and deterministic section
order. At least one test proves that an unreferenced failure message is absent
while a referenced one retains its exact bytes.

Physical realization and rendering tests cover entry block identity, symbol and
entry-label aliasing, next-block fallthrough, retained non-next jumps, forward
transfer blocks, multiple returns, deterministic dumps, assembler acceptance,
and native behavior. Renderer tests compare semantic block targets rather than
depending on private ordinal spellings where that spelling is irrelevant.

Implementation tasks run their focused crate tests and `git diff --check`. The
cumulative task runs `make check`, `make check-long`, the ABI/native/golden and
MSRV gates included by those commands, and the two retained static witnesses.
No wall-clock assertion enters ordinary tests.

## Implementation and handoff

After acceptance and freezing, one implementation roadmap may cover this
proposal because all three corrections consume existing checked products and
do not change selected instruction semantics. Keep them as separate PR-sized
tasks ordered as follows:

1. shared preservation finalization and baseline adoption;
2. policy-aware physical data closure;
3. entry-first physical order and next-block fallthrough encoding;
4. structural measurement checkpoint; and
5. cumulative review, removal of temporary instrumentation, full validation,
   and archival.

The roadmap must record its starting commit because the user normally commits
between tasks. Its final cumulative review compares against that baseline and
checks history for temporary bridges or measurement code introduced earlier.

On completion, promote a separate x86 address-mode formation design. After that
roadmap, run the combined LA05R recovery checkpoint defined by the parent
investigation. If the residual is general selected-value home traffic, proceed
to LA06 without adding more local forwarding exceptions.

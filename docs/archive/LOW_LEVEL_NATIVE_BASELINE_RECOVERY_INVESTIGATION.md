# Low-Level Native Baseline Recovery Investigation

Status: measured investigation at `af1d4288`, with baseline-emission cleanup
closed at `a46d1869` and address-mode formation measured at committed AM06
endpoint `a6caf3e6`. The [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md)
passes the bounded structural checkpoint and assigns the remaining material
cost to LA06 register allocation. LA06 is now adopted and reviewed through RA14: checked
allocation owns value residency and spills, and the superseded baseline producer
has been removed. The archived
[x86 address-mode formation roadmap](../archive/X86_ADDRESS_MODE_FORMATION_ROADMAP.md)
and accepted [design](../archive/X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md)
close LA05R after the archived
[baseline emission cleanup design](../archive/BASELINE_NATIVE_EMISSION_CLEANUP_DESIGN_PROPOSAL.md)
and [implementation roadmap](../archive/BASELINE_NATIVE_EMISSION_CLEANUP_ROADMAP.md).
It does not change the accepted placement contract or claim that local cleanup
can replace an allocator.

The checked low-level compiler is semantically complete and is now the sole
production backend. Its generated code is nevertheless materially worse than
the preserved pre-migration compiler on several workloads. The retained AD06R
evidence measures up to 2.36x native time, 3.92x native text, 15.96x maximum
frame size, and 5.05x static frame traffic on representative configurations.
Those regressions do not have one cause.

## Finding

Do not begin with the full register allocator immediately. Four narrower
backend defects or missing target transforms have independent value and should
be corrected first:

1. Baseline placement saves and restores all five allocatable SysV
   callee-saved GPRs in every callable whether or not the resulting placement
   uses them. Neither measured workload uses them outside those sequences.
2. Object loads and stores materialize a frame address with `lea`, spill the
   address to its own value home, reload it, and only then access memory.
   x86-64 can address the frame object directly.
3. Physical layout emits a jump from every callable symbol to a prologue block
   placed last, followed by a jump from that prologue to the first body block.
4. Program rendering emits declared data that no retained instruction or data
   initializer references. A trivial loop currently carries all thirteen
   failure strings.

These are not speculative optimizer ideas. They are visible consequences of
the current baseline implementation and can be removed while retaining the
selected-LIR, checked-placement, symbolic-frame, physical-verification, and
exact-artifact boundaries.

They are also not the whole performance gap. `produce_baseline` allocates a
whole-callable stack home for every selected value and moves every use and
definition through those homes. Complex code therefore retains thousands of
loads, stores, and mutually disjoint frame slots after the four fixes. Removing
that remaining traffic requires liveness, coalescing, register residency, and
spill decisions. A block-local forwarding scheme broad enough to solve it
would be a small register allocator under another name.

## Evidence

The [retained static analysis](../../tests/measurements/low_level_compiler/native_baseline_recovery_af1d4288/README.md)
re-emits two established workloads with the production compiler and the
preserved `2e7e3a42` compiler. Its assembly hashes match the corresponding
AD06R u64-loop and legacy scalar/call artifacts.

| Static assembly observation | u64 while: legacy | u64 while: current | scalar/calls: legacy | scalar/calls: current |
| --- | ---: | ---: | ---: | ---: |
| Instructions | 85 | 157 | 6,213 | 14,637 |
| `mov` instructions | 60 | 114 | 3,813 | 10,811 |
| Frame-address `lea` | 0 | 13 | 88 | 1,011 |
| Exact direct-object load/store candidates | 0 | 13 | 0 | 841 |
| Callee saves and restores | 0 | 25 | 0 | 550 |
| Callable-entry/prologue jumps | 0 | 4 | 2 | 100 |
| Unreferenced private data definitions | 0 | 13 | 0 | 8 |

Each exact direct-object candidate currently contains three instructions
solely to create, spill, and reload the address before the real load or store.
For the loop, direct frame addressing can remove 39 instructions, selective
callee preservation can remove 25, and physical layout can remove four. Those
68 instructions account for 94% of the 72-instruction static gap. This simple
class can realistically return close to the old backend before allocation.

For scalar/calls, the same conservative count explains 2,523 address
instructions, 550 preservation instructions, and 100 layout jumps: 3,173 of
8,424 excess instructions, or about 38%. This is a lower bound because it
recognizes only object-address accesses with zero displacement, but it also
shows that most of this workload's gap remains after local cleanup.

The AD06R measurements support the distinction:

- u64 while is already only about 1.02x slower but has 1.28x native text and a
  328-byte maximum frame versus 184 bytes.
- generic vector growth is 1.54–1.58x slower, has 3.33x native text, a
  4,168-byte maximum frame versus 552 bytes, and 5.05x static frame accesses.
- scalar/calls without runtime traces is about 1.92x slower and has 2.67x
  native text; its measured maximum frame is 5,864 bytes versus 952 bytes.
- the representative golden workload is only 1.04–1.07x slower while carrying
  3.84–3.92x native text and roughly 16x the maximum frame, showing that static
  bloat and hot-path cost do not always move together.

### Baseline-emission structural checkpoint

The retained
[BE04 evidence](../../tests/measurements/low_level_compiler/baseline_emission_cleanup_be04_3c3484e8/README.md)
repeats the u64-while and scalar/call comparison twice with reversed starting
order. At `3c3484e8`, both witnesses have zero untouched-preserved-GPR
references, saves, restores, or slots; zero callable-entry/prologue
trampolines; and zero unreferenced private data definitions. Assembly,
executables, and semantic outputs are deterministic across captures.

The cleanup reduces u64 from 157 to 127 instructions and scalar/calls from
14,637 to 13,921. U64 is now 1.025–1.038x legacy native time with 1.16x native
text. Scalar/calls is still 1.853–1.856x native time with 2.57x text, a 5,816-byte
maximum frame, and 3.38x direct static frame accesses. These residuals are
explained by the already identified 13 and 1,011 frame-address materializations
plus general whole-callable value homes. The checkpoint therefore promotes x86
address-mode formation and does not reopen BE01–BE03 or advance LA06 early.

The largest frames follow directly from whole-callable homes. The many-module
witness has a maximum 167,160-byte candidate frame versus 10,472 bytes and
4.60x total static frame accesses. Direct addressing removes address
temporaries, but broad frame recovery requires lifetime-aware reuse and spills
and therefore belongs with allocation.

### Address-mode formation checkpoint

The retained
[AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md)
repeats the same two witnesses twice with reversed starting order at committed
AM06 endpoint `a6caf3e6`. U64 forms every one of its 13 eligible accesses.
Scalar/calls forms 1,072/1,072 eligible accesses, so every one of the 841 prior
exact candidates is accounted for. Its 179 ordinary value-address fallbacks are
3 static and 176 unknown addresses; no eligible access remains unformed.

Formation returns u64 to the legacy 184-byte maximum frame and 1,383-byte text.
It runs at 0.992–0.997x legacy time. Scalar/calls improves from BE04's 13,921
instructions, 10,261 moves, 1,011 address `lea`, 5,816-byte maximum frame, and
78,680-byte text to 9,925 instructions, 7,397 moves, 44 address `lea`, a
3,752-byte maximum frame, and 55,448-byte text. The remaining 44 `lea` match 44
retained object-address values and homes exactly.

Scalar/calls still runs at 1.819–1.821x legacy time with 1.808x text, 6,304
direct frame accesses, and 2,406 selected values backed by 2,406 homes. This is
the stop condition: the dominant residual is general value-home traffic, not a
missed independently legal address shape. LA05R therefore hands the residual
to the frozen
[LA06 checked register-allocation design](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md)
and completed [implementation roadmap](REGISTER_ALLOCATION_ROADMAP.md).
A further local forwarding or address special case would duplicate allocation's
liveness, residency, coalescing, spilling, or stack-slot-reuse responsibilities.

## Code-path attribution

This table records ownership at the investigation checkpoint; the bounded local
items and the final allocation residual have since been implemented.

| Cause | Owner at investigation | Consequence | Correct owner |
| --- | --- | --- | --- |
| Unconditional callee preservation | `backend/placement/baseline/produce.rs` | Forty frame bytes, five entry stores, and five loads per return even when preserved GPRs are unused | Baseline placement should preserve only resources it actually assigns or clobbers |
| Address materialization through values | LIR/selected `ObjectAddress` + `Load`/`Store`; x86 physical recipes | Three redundant instructions and an extra whole-callable home for common direct object accesses | Target selection/selected-LIR transform should form verified x86 memory operands while retaining address values that escape |
| Prologue-last physical order | x86 physical program rendering and realization | Two unconditional jumps per callable and poorer fallthrough/layout | Physical block layout should place entry first and omit jumps to the immediately following block where legal |
| Definition-complete data rendering | physical program `finish` | Unused failure strings and other private data inflate assembly and read-only data | Whole-program physical closure should emit only the transitive referenced data closure |
| Home for every selected value | shared baseline placement | Dominant residual moves, frame traffic, frame size, and runtime cost | LA06 liveness, allocation, coalescing, spilling, and stack-slot reuse |

Address-mode formation must be a checked target transformation. It should
recognize an object address and constant displacement only while provenance,
width, alignment, effects, and use counts prove that folding is legal. Address
values used by calls, stored as data, selected by control flow, or otherwise
escaping remain ordinary values. Do not teach physical realization to inspect
arbitrary producer instructions behind placement's back.

Selective preservation must remain generic at the placement boundary. The
current baseline policy uses no preserved GPRs outside its own save/restore
sequences on either measured current assembly. A future allocator will use
them and must report that use so the same preservation contract adds exactly
the required saves.

Data pruning must traverse data-to-data initializers as well as instruction
references. Merely filtering failure messages at declaration time would move
closure ownership into planning and would miss other dormant private data.

## Recommended sequence

Add a focused **LA05R baseline recovery** workstream before LA06. It should use
two focused designs rather than one large optimization roadmap:

1. **[Baseline emission cleanup](../archive/BASELINE_NATIVE_EMISSION_CLEANUP_DESIGN_PROPOSAL.md):**
   selective callee preservation, referenced data closure, and
   entry/fallthrough physical layout. Its focused implementation and structural
   checkpoint and cumulative closure are complete in the archived
   [implementation roadmap](../archive/BASELINE_NATIVE_EMISSION_CLEANUP_ROADMAP.md).
2. **[x86 address-mode formation](../archive/X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md):**
   the accepted selected-LIR design is implemented, measured, and archived.
3. **Recovery checkpoint:** AM07 is complete with retained, replayable evidence.
   It passes the formation target and selects LA06 because general value homes
   dominate the material residual. AM08 reproduced the evidence and closed the
   cumulative delivery.

Use the checkpoint to decide only the ordering of later work:

- If simple loops and small scalar programs are near baseline and complex
  workloads retain broad frame traffic, proceed to LA06 register allocation.
- If a large residual consists of another narrow, independently legal target
  shape, document and evaluate that shape once before LA06.
- If the residual is general value-home traffic, stop local cleanup and proceed
  to LA06. Do not grow a collection of local forwarding exceptions.

The expected result is near-baseline code for simple memory-heavy scalar
workloads, meaningful text and runtime improvement across the corpus, and
smaller but still materially oversized frames for complex workloads. It is not
reasonable to promise that almost all workloads reach baseline before LA06.
Allocation remains necessary to remove the dominant general value-home cost;
later scalar-storage promotion may still be needed to keep mutable MIR locals
resident after allocation.

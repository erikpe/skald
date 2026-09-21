# AD08 Direct Backend Retirement Record

Baseline: committed AD07 cutover `f7e9bb29`. The direct x86-64 emitter was
reachable only from its private tests at this baseline. AD08 removes that
emitter and its MIR-to-machine planning, lowering, trace expansion, artifact
closure, and assembly model. The target facade now enters the checked native
pipeline alone; there is no fallback or implementation selector.

The checked path still needs three target fact owners. `layout` computes exact
x86-64 sizes and offsets; `dispatch` selects class method entries; and
`fact_projection` builds semantic facts for checked planning. The former
symbolic trace metadata bridge was replaced by `trace_projection`, which
directly builds typed trace facts in deterministic context/location order.
Neither retained owner emits assembly. Checked selection, ABI classification,
placement, frame planning, physical verification, closure, and emission remain
under their existing phase owners.

The [CC07 witness reconciliation](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md)
assigned direct assembly-shape assertions to retirement and retained their
semantic/native replacements in checked and public suites. AD08 additionally
moves the hand-built bitwise edge-pattern execution witness into MIR tests,
retains checked ABI register/stack assertions without comparing to the old
classifier, and tests trace-path byte escaping under the new projection owner.
Driver source/request witnesses now invoke ordinary public compilation APIs;
the candidate policy and checked-only test aliases are gone.

| Retired direct-suite family | Continuing checked/public owner |
| --- | --- |
| Scalar arithmetic, bitwise, shifts, casts, division, branches, and calls | [Native pipeline execution](../../crates/skald-compiler/src/backend/x86_64_sysv/native/pipeline/tests.rs), [MIR bitwise witness](../../crates/skald-compiler/src/mir/tests/bitwise.rs), and operator/call goldens. |
| ABI pressure, aggregate results, object views, dispatch, generic interfaces, and function values | [Native ABI tests](../../crates/skald-compiler/src/backend/x86_64_sysv/native/tests.rs), native pipeline execution, [generic-interface goldens](../../tests/golden/generic_interfaces/README.md), and MIR object/dispatch tests. |
| Copy, destruction, shared ownership, optionals, boxes, and arrays | Native pipeline lifecycle/array tests, [public array and object driver tests](../../crates/skald-compiler/src/driver/tests/pipeline/features/arrays.rs), and ownership/optional/array goldens. |
| Strings, I/O, static initialization/shutdown, and artifact reachability | Native pipeline I/O/static and policy matrices, [public static driver tests](../../crates/skald-compiler/src/driver/tests/pipeline/features/statics.rs), and golden execution. |
| Runtime-trace attribution, locations, panic frames, omission, and determinism | Native pipeline failure/trace tests, [driver trace tests](../../crates/skald-compiler/src/driver/tests/runtime_trace.rs), [pipeline determinism](../../crates/skald-compiler/tests/pipeline_determinism.rs), and trace goldens. |

The direct suite's register, offset, label, instruction-spelling, and
assembly-section assertions described the removed emitter. They were not
copied into the checked suite. The current phase-owned tests check the relevant
ABI, selected instruction, frame, physical, and artifact invariants instead.

The annotation audit removed 143 redundant `cfg_attr(not(test), allow(...))`
annotations, including the whole-target dead-code allowance and projection
facade allowance. The 186 retained item-scoped annotations are owned by the
following current private phase APIs. Removing them without gating or deleting
the associated test/portability surface produces non-test unused-item warnings;
the phase owners retain responsibility for those surfaces in AD10's cumulative
review. This is not an allowance for an alternate emitter.

| Owner | Retained annotations | Current reason |
| --- | ---: | --- |
| `backend::plan` | 66 | Fact-model variants and constructors exercised by plan validation and synthetic-target tests. |
| `backend::lir` | 55 | Draft editing, verification failures, inspection, and model forms exercised by phase-owned tests. |
| `backend::selected` | 31 | Selection/verification model and test-only failure construction. |
| `backend::graph` | 17 | Graph queries and mutation checks used by independent verifier tests. |
| `backend::x86_64_sysv::native` | 11 | Physical/selection negative-test builders and profiling surfaces. |
| `backend::effects` | 4 | Effect relation forms retained for phase tests. |
| `backend::frame` | 1 | Frame-model test surface. |
| `backend::placement` | 1 | Placement-model test surface. |

AD08 go/no-go: **go**. The direct implementation has no remaining module
entry, driver switch, or test adapter. The checked pipeline passes the compiler
and golden behavior suites, deterministic golden rerun, static checks, and
MSRV check. The retained phase-model allowances above have explicit owners and
do not restore direct lowering. AD09 owns current-document reconciliation;
AD10 owns the cumulative source and allowance review before LA05 closure.

The source audit searched `crates/skald-compiler/src` for
`emit_direct_assembly`, `CandidateArtifactPolicy`, `candidate_backend`,
`PlanningObserver`, and `runtime_trace::Metadata`; none remain. The x86 target
facade declares only `dispatch`, `fact_projection`, `layout`, `native`, and
`trace_projection`, and both emission entries call `native::compile_native_pipeline*`.

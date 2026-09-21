# Low-Level Compiler Adoption Inventory

Status: archived AD01 inventory, 2026-09-20. This record supports the completed
[consolidation and adoption roadmap](LOW_LEVEL_COMPILER_ADOPTION_ROADMAP.md).
The roadmap and retirement record give final dispositions; this snapshot is
historical evidence, not living backend documentation.

AD08 resolved the direct-owner dispositions in the
[retirement record](LOW_LEVEL_COMPILER_ADOPTION_RETIREMENT.md). The tables below
preserve the AD01 baseline and introducing commits; paths to removed owners
remain historical evidence at `f7e9bb29`.

## Baselines and preserved legacy build

| Identity | Value |
| --- | --- |
| Accepted design commit | `b7c838fa` |
| Implementation baseline | `2e7e3a42f83fd2dad3f8f4cb562d1127d4d73f8c` |
| Program baseline | `495debd3` |
| Complete private pipeline / placement scalability endpoint | `0c56a9f9` |
| Baseline source state | Clean committed archive produced by `git archive 2e7e3a42`; the implementation working tree was clean before AD01 |
| Build command | `make golden-tools runtime` in the isolated archive |
| Cargo profile / extra flags | `golden` / none |
| Rust toolchain | `rustc 1.97.1 (8bab26f4f 2026-07-14)`; Cargo `1.97.1 (c980f4866 2026-06-30)` |
| Preserved local compiler | `build/preserved/low-level-adoption/legacy-skac-2e7e3a42` (ignored, executable SHA-256 `28d4557eb172936d294ecfca8e5045f61479cdc8e7c259fc1e80f9f21533a0f4`) |
| Preserved local runtime | `build/preserved/low-level-adoption/libskald_runtime-2e7e3a42.a` (ignored, SHA-256 `4b321ca197cf0d672ea0ffaf60529619725346e1c46612b2c52d490a540969a8`) |
| Foundation manifest | `tests/benchmarks/low_level_compiler/manifest.json`, SHA-256 `b1e779bd317354f61450b65c874d78b8986727cf2e3fe3be32b1bb32c9634d57` |

The executable is intentionally local and ignored. The commit, toolchain,
profile, command, flags, and hashes above are the durable rebuild record. AD06
must use this preserved build or reproduce the same hash from the committed
baseline before collecting qualifying evidence.

### AD06 candidate and no-go record

AD06 built candidate revision `ab1b6f41` from an isolated archive with the same
`golden` profile, Rust toolchain, flags and byte-identical runtime. The private
archive patch selected the checked pipeline at the target facade without adding
a repository or public selection mode. Two correctness fixes found during
capture were added to that patch and to the working tree with focused tests.

The final local candidate hash is
`430684f017cd24a1200067541b549bbdc4f03081a7748a78446b8f584b0e7e75`.
Its exact patch and intermediate hashes are in the retained
[AD06 no-go build record](../../tests/measurements/low_level_compiler/adoption_ad06_no_go_ab1b6f41/build-record.json).
The candidate failed the bounded large-CFG cost preflight, so no qualifying
pair exists and the production facade remains unchanged. AD06C must correct the
backend-emission scalability blocker before AD06R rebuilds a final candidate.

The current compatible harness identity is the following complete set. Any
change requires recapturing both roles with the same new set.

| Harness input | SHA-256 |
| --- | --- |
| `scripts/measure_cleanup_baseline.py` | `5d969fe30b94c5dcdcbf4466cedc6350685eff755f6a826fd121520952e09a7b` |
| `scripts/measurement_support.py` | `258072fd98948933854221e90b75e5090a0b08fd11189593835bc6f9dd563389` |
| `scripts/cleanup_measurements/__init__.py` | `2996568b5d3ef18788c16b3baf0e95969418ec57dfc4062fbc78d9baba78db91` |
| `scripts/cleanup_measurements/comparison.py` | `f0f652c74fce399208e78b0d8543eb2b522985015116909e9b70164fd1be0917` |
| `scripts/cleanup_measurements/foundation.py` | `c639ca5fb72f96ab058ef1f7c2ad16bc12c8585c37ef12ec030b4918ac435cb9` |
| `scripts/cleanup_measurements/manifest.py` | `640e5420497b8c0cc012484b80aa120616da92a8960e524a410ecfbabf1207ee` |
| `scripts/cleanup_measurements/metrics.py` | `615649bc392a3309a2686d0c12f4f6e4a94a5b185715ff97359fd685475a7beb` |
| `scripts/cleanup_measurements/observations.py` | `97a83f557c82bc56ae096fed0833977bd3723f4f610d2e9db2daadee83f90cd8` |
| `scripts/cleanup_measurements/provenance.py` | `c9313f956b30f677d8b0d17d5abd14ee65a1ca75119138ac7f72b639f41a45bd` |
| `scripts/cleanup_measurements/stack.py` | `5980022fbd3e20dd41f1df30fc68488482e32204f6bd4517caa2b8a4c5a024ef` |
| `scripts/cleanup_measurements/workloads.py` | `c850ba9071c2c202c291ef0f56a092342b2963d1c60d7f3d347a58cefa237b87` |

The manifest parser hash above is checked against the smoke report before AD01
closure; it is listed here as part of the comparator identity rather than as a
standalone acceptance claim.

### Equivalent-role smoke

The nonqualifying smoke at
`build/measurements/low-level-compiler/adoption-ad01-smoke/pair-4jq9zc58/report.json`
used the preserved compiler for both roles, two compile samples and one native
sample per role for `compile/small-source` and
`native/scalar-calls-omitted`. It completed successfully with identical
assembly, observations, supported frame/text metrics, and exact native output.
The collector checkout was intentionally dirty with AD01 work, while both
compiler roles attest the clean implementation baseline. The report is ignored
scratch evidence; the command and required identities are durable here:

```text
python3 scripts/measure_cleanup_baseline.py foundation \
  --compiler build/preserved/low-level-adoption/legacy-skac-2e7e3a42 \
  --candidate-compiler build/preserved/low-level-adoption/legacy-skac-2e7e3a42 \
  --compiler-revision 2e7e3a42 --candidate-revision 2e7e3a42 \
  --build-toolchain 'rustc 1.97.1 (8bab26f4f 2026-07-14)' \
  --host-notes 'AD01 nonqualifying equivalent-role smoke; uncontrolled local host' \
  --smoke --compile-repeats 2 --native-repeats 1 \
  --workload compile/small-source \
  --workload native/scalar-calls-omitted \
  --output-root build/measurements/low-level-compiler/adoption-ad01-smoke
```

## Direct backend ownership

Production `backend::emit_assembly` dispatches to
`x86_64_sysv::emit_assembly`, which calls `emit_assembly_observed` with the
direct planning observer. The checked candidate remains test-only in AD01.

| Direct owner | Initial commit | Classification and disposition |
| --- | --- | --- |
| `abi.rs`, `emit.rs`, `frame.rs`, `legality.rs`, `lower.rs`, `machine.rs` | `a6084ba7` | Superseded ABI, legality, direct lowering, physical model, frame and rendering; delete in AD08 after witness migration |
| `array_legality.rs` | `02556a6b` | Superseded array legality projection; delete in AD08 after checked-plan negatives cover it |
| `artifacts.rs` | `eb8a3d1f` | Superseded assembly-owned reachability/retention; delete in AD08 after typed closure reconciliation |
| `dispatch.rs` | `af1dcd8c` | Superseded direct dispatch layout and table emission; delete in AD08 after ABI/data witnesses migrate |
| `layout.rs` | `d9dcdd28` | Superseded direct layout; preserve only facts already projected into checked planning |
| `literal_data.rs` | `22ca21ca` | Superseded literal/data emitter; delete in AD08 after exact data closure witnesses migrate |
| `planning.rs`, `emit_assembly_observed`, `PlanningObserver` | `7e6557fd` | Direct planning observation and test hooks; production cutover in AD07, deletion/test migration in AD08 |
| `runtime_trace/` | `2ae695ff` | Direct trace activation/instrumentation/rendering; durable attribution/location behavior migrates to checked owners in AD08 |
| `static_fields.rs` | `23109872` | Direct static layout/lifecycle emission; delete in AD08 after checked static and artifact witnesses migrate |
| `symbol.rs` | `c50f304e` | Direct rendered-symbol owner; retain no assembly-text dependency inference after AD08 |
| `fact_projection.rs` | `879bfb47`; current semantic projection expanded by `b0536e52` | Canonical bridge into checked planning, not automatically legacy; AD02/AD08 must retain only checked-pipeline consumers under an accurate owner/name |

The direct `lower/` subtree, its call/optional/array/ownership/runtime helpers,
and all target tests rooted in `x86_64_sysv/tests/` inherit the disposition of
their owning row. The 52 top-level test files divide as follows:

- Durable source/native/ABI behavior: calls, control flow, arithmetic, casts,
  arrays, aliases, objects, dispatch, copy/destruction, ownership, optionals,
  strings, I/O, statics, termination, native execution, assembler acceptance,
  and value-parameter pressure. AD08 migrates these assertions to public or
  checked phase owners before deleting the direct fixtures.
- Direct implementation or planning detail: `instruction_selection.rs`,
  `legality.rs`, `static_planning.rs`, `retained_domain.rs`, and assertions in
  other files about legacy scratch registers, offsets, labels, or instruction
  spellings. AD08 replaces these only where a final owner needs the invariant.
- Reusable fixtures/support: the `*_fixtures.rs`, `*_oracle.rs`,
  `native_support.rs`, `source_support.rs`, and `io_probes.rs` files survive
  only when final checked/public tests consume them.
- Runtime-trace attribution and location tests remain durable behavior; direct
  activation/instrumentation implementation tests migrate or retire in AD08.

## Checked candidate and transition history

| Artifact | Introducing commit | AD01 state | Owner |
| --- | --- | --- | --- |
| `native::pipeline`, `compile_native_pipeline`, `NativePipelineError` | `2d252cc3`; production names/error boundary in AD02 | Production-owned orchestration with private candidate access, request-local phase observation, and no fallback | Retain; AD04 inspection consumes it |
| `backend::observation` and the private driver report adapter | AD03 | Neutral backend phase events translated into public reports only by the driver | Retain the boundary; AD07 makes the adapter live and AD10 reviews surface |
| `NativePipelineInspection` and requested checkpoint adapter | `bcf4cb6d`; renamed in AD02 | Removed in AD04 after migration to the driver inspection service | Superseded; no residual symbol or writer path |
| `LowLevelCheckpoint`, `LowLevelInspectionSelection`, `LowLevelInspector`, and the backend presentation session | AD04 | Borrowed render-only lowered, selected, placement, frame, and physical streams composed by `CompilationInspectors` | Retain as the request-local inspection boundary; AD07 makes the checked producer live by default |
| `emit_assembly_observed` / `PlanningObserver` | `7e6557fd` | Direct production/test path | AD07 cutover; AD08 deletion/migration |
| `begin_semantic_projection` and checked semantic projection | `b0536e52` | Consumed by checked planning through target bridge | AD02/AD08 ownership review |
| `backend::emit_candidate_assembly`, target candidate adapter, `BackendImplementation::CheckedCandidate`, and `compile_request_to_assembly_with_candidate_backend` | `e2461ca0` | Present only under `cfg(test)`; request-local and unavailable to CLI/target lookup/non-test builds | Remove after AD07, mandatory by AD08 |

The test seam selects the candidate only inside the private driver pipeline. It
does not add a `CompilationRequest` field, target name, CLI option, environment
variable, Cargo feature, or global setting. Ordinary `emit_assembly` remains
the direct backend until AD07.

## Allowance and facade inventory

At implementation baseline `2e7e3a42`, this exact search identifies 337
`cfg_attr(not(test), allow(dead_code|unused_imports))` annotations across 71
backend files:

```text
rg -n 'cfg_attr\(not\(test\), allow\((dead_code|unused_imports)\)' \
  crates/skald-compiler/src/backend
```

The commit plus predicate is the exact symbol-level snapshot; the maintained
[migration coverage inventory](LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md#retained-model-artifacts-and-removal-owners)
names the principal APIs. Current groups and dispositions are:

| Owner group | Annotations | Disposition |
| --- | ---: | --- |
| `effects.rs` | 4 | AD02 production consumption; AD10 removes unexplained residuals |
| `frame/` | 2 | AD02 checked pipeline consumption; AD08/AD10 cleanup |
| `graph/` | 35 | Durable checked graph/edit/analysis services; AD02 consumes, AD10 trims unused surface |
| `lir/` | 84 | Durable lowering/model/verification/program authority; AD02 consumes, AD04 consumes inspection, AD08/AD10 trim residuals |
| `placement/` | 5 | Durable strategy-independent model/checking; AD02 consumes, AD10 trims residuals |
| `plan/` | 109 | Durable checked fact/catalog/service authority; AD02 consumes, AD10 trims residuals |
| `planning/` | 3 | Checked whole-program planning facade; AD02 consumes and narrows exports |
| `selected/` | 60 | Durable selected model/edit/verification/program authority; AD02 consumes, AD04 consumes inspection, AD10 trims residuals |
| `x86_64_sysv/` | 35 | AD02 consumes native production APIs; AD04 consumes checkpoint APIs; AD08 removes direct/facade residue; AD10 rejects unexplained annotations |

No allowance was added for the AD01 candidate injection. Non-test compilation
has no candidate variant or entry. Later tasks update this inventory by current
symbol, rather than preserving the baseline counts as a target.

After AD02, the same predicate finds 330 annotations across 69 files. The
`x86_64_sysv/` group fell from 35 to 28 as the production pipeline owner made
native phase APIs live and test-only re-exports became explicit `cfg(test)`
surface. No new allowance was introduced.

AD03 leaves this count unchanged at 330 annotations across 69 files. Its new
observation contract and adapter need no staged dead-code or unused-import
allowance.

After AD04, the predicate finds 329 annotations across the same 69 files. The
private inspected-pipeline entry and its non-test dead-code allowance were
removed; the maintained driver checkpoint contract and phase-owned renderers
need no staged allowance.

## AD01 acceptance

- The implementation baseline and clean preserved build are fixed.
- All direct modules, target-test families, transition APIs, and allowance
  groups have a removal or retention owner.
- The candidate can traverse the ordinary request pipeline only in in-crate
  tests, and production target/CLI/request contracts remain unchanged.
- Equivalent-role collection proves the preserved baseline and current harness
  can support AD06's later paired comparison. It does not provide cost
  clearance.

# AD07 cutover no-go evidence

This bundle preserves the complete compiler-library failure surface from the
first unconditional checked-pipeline cutover attempted on 2026-09-20 from
committed AD06R baseline `0b1230af`.

The attempted working diff changed the x86-64 target facade and ordinary driver
observation adapter to the checked pipeline, removed the private candidate
selection seam, and adjusted focused facade tests. It added no public selector,
fallback, eligibility rule, or retry. Focused public-shaped tests passed. The
command `cargo test -p skald-compiler --lib` then completed with 3,401 passes
and 146 failures, so the roadmap-required rollback restored all source and test
changes to `0b1230af`.

`compiler-lib-test.log.gz` is the raw test output. `failures.tsv` names every
failed witness and records its owner, first observed barrier, and disposition.
The classification is intentionally about the first failing assertion:

| Classification | Count | Meaning |
| --- | ---: | --- |
| `checked-planning-defect` | 3 | Supported input reached `InvalidDomain` during checked planning. |
| `checked-lowering-defect` | 11 | Supported final MIR was rejected by checked lowering. |
| `checked-selection-defect` | 6 | Selected publication rejected a referenced value. |
| `durable-contract` | 6 | Public reporting, artifact, trace, or publication behavior needs a checked-path assertion. |
| `direct-emitter-shape` | 120 | The first failure names direct symbols, labels, registers, offsets, instructions, helpers, frames, or instruction counts. |

The last category is not evidence that every test is disposable. Several tests
contain native or semantic assertions after their direct-assembly assertion.
Correction work must isolate the direct shape portion for later deletion and
rerun the remaining behavior through the checked path before assigning final
disposition. No independent native-execution mismatch was reached in this run.

SHA-256:

- `failures.tsv`: `91e17e6cb9913216d191636cb9218138c3c188e64ec006e8f2ad9106132cdef8`
- `compiler-lib-test.log.gz`: `ffaeff427921e651a6d22b1fb5278bc77ce102d9e740c6e35704fc79070d65fa`


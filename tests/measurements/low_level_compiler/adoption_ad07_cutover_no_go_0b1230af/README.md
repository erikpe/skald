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

CC01 reproduced the cutover from roadmap commit `412b8813` using the retained
`minimal-cutover.patch`. Its focused five-test candidate matrix and request-seam
equivalence witness passed. The fresh complete compiler run then reported 3,387
passes and 160 failures. Every original manifest row recurred, including the
same 3 planning, 11 lowering, and 6 selection errors. The remaining 14 are
stale direct-shape witnesses that the first attempt had already adapted; they
are retained in `reproduction-supplement.tsv` and owned by CC05 or CC06.

`witness-dispositions.tsv` appends source, correction task, final owner, final
intent, and native-followup columns without changing the immutable original
classification. It identifies 55 original shape-coupled tests whose body has a
later native assertion. `cc01-build-record.json` records the exact toolchain,
commands, results, hashes, and restoration. `cc01-compiler-lib-test.log.gz` is
the fresh raw output. The cutover patch was reversed after capture; production
source remains unchanged, and the restored compiler-library suite passes all
3,547 tests.

SHA-256:

- `failures.tsv`: `91e17e6cb9913216d191636cb9218138c3c188e64ec006e8f2ad9106132cdef8`
- `compiler-lib-test.log.gz`: `ffaeff427921e651a6d22b1fb5278bc77ce102d9e740c6e35704fc79070d65fa`
- `minimal-cutover.patch`: `f154b021a4df05e13bc8fcf17fc6d1ce42e8e83761bc689407d26192575123b7`
- `cc01-compiler-lib-test.log.gz`: `064a462564c5167781956febd3e891c6489121890e6637e8378320ffe197b2b0`
- `witness-dispositions.tsv`: `2c79c7e9081091fab3a1d669ef402a34895bd55e2878b786a17f9ab167b8fc7e`
- `reproduction-supplement.tsv`: `ba3ae8ee1400b9aa35d350f020e4145defd1bc5c53b086b86ed3b30581ca0a8b`

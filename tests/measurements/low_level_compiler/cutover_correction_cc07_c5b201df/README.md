# CC07 isolated cutover proof

This bundle records the unconditional checked-backend proof from committed
correction boundary `c5b201dffeb156f6cfaf3c79ddf94f051dcaf33d`. The
[isolated cutover patch](isolated-cutover.patch) changes the production target
facade and driver observation path without a selector, fallback, or retry. Its
scoped `dead_code` allowance exists only because the legacy emitter remains in
the tree for the subsequent AD08 deletion. The patch is reversed after proof;
the [retained corrections](retained-corrections.patch) remain in the worktree.

The isolated compiler-library run passed **3,556 tests with zero failures**.
That standalone log predates only the production-only `dead_code` allowance;
the interrupted `make check` reran the same 3,556 tests successfully with the
captured exact patch.
The [reconciliation](witness-reconciliation.tsv) matches all 146 original
failure witnesses and 14 CC01 supplemental witnesses to passing tests. Three
historical test names have explicit current-name mappings. Of the 160 rows,
100 (91 original, 9 supplemental) remain direct-emitter shape witnesses owned
by CC05 and scheduled for AD08 deletion; their split checked-native behavior
is retained separately. The other 60 rows have corrected phase or public
contract owners. The original manifest and classifications remain unchanged in
the [first cutover bundle](../adoption_ad07_cutover_no_go_0b1230af/README.md).

The proof also found five compiler tests that still crossed a direct-shape
assertion through the public facade, plus two CLI tests that expected a direct
call-symbol spelling. The affected x86 tests now pin their legacy shape checks
to the private direct helper and run the meaningful behavior through checked
native assembly. The driver and MIR tests assert checked execution. The CLI
tests retain compilation, module-root selection, and artifact publication
checks without naming a backend-private call target.

`make check` passed formatting, workspace build, Clippy, documentation, CLI,
and compiler-library gates under the cutover. It then spent at least 15 minutes
in `bounded_deep_indexed_arrays_compile_deterministically` without completing.
The run was interrupted, so the repository-wide gate is **unproven** and the
cutover is **not cleared for adoption**. This is a compile-scalability finding,
not a test failure or evidence of a native-output mismatch. The isolated patch
was reversed after the run; a follow-up must bound and repair the checked
pipeline cost, then rerun the complete proof.
With production restored to direct lowering, `make check` passes, including
all 3,556 compiler-library tests and 650 golden cases. The same six-test
generative robustness suite finishes in 2.56 seconds; the isolated checked
run did not finish its deep-array member in over 900 seconds.

The complete commands, pass/fail counts, toolchain, restoration state, and
SHA-256 digests are recorded in [the build record](cc07-build-record.json).
The raw compiler, CLI, and repository-check output is retained as compressed
logs alongside it.

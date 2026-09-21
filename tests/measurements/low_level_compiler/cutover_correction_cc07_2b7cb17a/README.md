# CC07 complete isolated cutover proof

The unconditional checked-backend cutover was reapplied at committed baseline
`2b7cb17ad5e34685a3618eced6c1ad09971d3663` using the unchanged
[isolated patch](../cutover_correction_cc07_c5b201df/isolated-cutover.patch)
(SHA-256 `d5bef6627d8e0fce4dd80b12926ee0e112ca2a27b074fcc0e947ac07c83d1043`).
The patch has no selector, fallback, or retry. The baseline already includes
the deep-array prefix correction; the working tree also contains the CC07
planning, reachability, lowering, and contract-test corrections.

`make check` exited successfully under the cutover. Its compiler-library suite
passed **3,562 tests**; the cross-process determinism suite passed **53 tests**;
the golden corpus passed **650 cases**, with no failures or cancellations.
The complete [compressed gate log](make-check.log.gz) records the other suites
and commands. The [compressed MSRV log](msrv-check.log.gz) records a successful
`make msrv-check` (`cargo +1.82.0 check --locked --workspace --all-targets`).
The host toolchain was `rustc 1.97.1` and `cargo 1.97.1`. The proof was captured
on 2026-09-21 UTC. The raw `make check` log has SHA-256
`ebf94b364d6d6f51435d416dd60851b278cf2c9a1cc2d76ec9ae8657bc73c455`.

After proof, the isolated patch was reversed. The production facade, driver,
and direct emitter match the committed baseline; the accepted corrections and
contract tests remain. A separate restored-production `make check` passed
3,562 compiler-library tests, 53 cross-process determinism tests, and 650
golden cases with no failures or cancellations. Its
[compressed log](restored-make-check.log.gz) has raw SHA-256
`d4267f614038a419754fb09bad608cb1e1b724d6b76839f690ec87821c6f871c`.
`make docs-check`, `git diff --check`, and a forward patch applicability check
also passed after reversal. This establishes the CC07 gate; cumulative
correction review and the production adoption decision remain with CC08 and
AD07 respectively.

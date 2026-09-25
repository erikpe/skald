# `skald-compiler` third-party notice

`skald-compiler` uses the following third-party package in the host compiler.
This dependency is not linked into generated Skald programs or their runtime.

## `regalloc2`

- Package release: `0.15.2` (selected by the exact Cargo requirement `=0.15.2`)
- Source: <https://crates.io/crates/regalloc2/0.15.2>
- Purpose: callable-local register allocation behind Skald's private low-level
  adapter; Skald independently checks the resulting placement
- License: Apache-2.0 WITH LLVM-exception

The exact resolved package and its transitive dependency graph are recorded in
the workspace `Cargo.lock`.

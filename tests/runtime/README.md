# Runtime Tests

Runtime tests are small C harnesses linked directly with the runtime archive.
They verify the [public runtime ABI](../../docs/compiler/RUNTIME_ABI.md)
independently of compiler code generation. The
[testing guide](../../docs/development/TESTING.md) owns general placement and
selection policy.

Run the current runtime suite from the repository root with:

```text
make runtime-test
```

The suite first compares the runtime archive's complete defined global symbol
set with the version-9 ABI, checks configuration-sensitive rebuilds, then runs
eight focused executables. The build check uses an isolated temporary output
directory and counting compiler/archiver wrappers to prove that an identical
invocation stays incremental while changes to `CC` or `CFLAGS` rebuild the
archive. The ordinary products and their effective configuration remain in
`build/runtime/` for compiler and measurement use.

The focused executables are:

- `test_runtime_contract.c` checks link/version compatibility and platform
  requirements;
- `test_runtime_allocation.c` checks successful non-null, suitably aligned,
  writable allocations and exact-base deallocation;
- `test_runtime_allocation_failure.c` uses child processes to verify private
  hard failure without stderr for invalid sizes and the exact panic record for
  valid-request host exhaustion;
- `test_runtime_io.c` uses temporary files and pipes to verify standard
  handles, read-only open, close-on-exec, exact binary transfers, partial
  progress, EOF, host failures, normal close, and post-close behavior;
- `test_runtime_io_defects.c` uses child processes to verify hard failure for
  invalid selectors, modes, handles, and pointer/length pairs;
- `test_runtime_panic.c` verifies exact length-delimited panic records; single,
  nested, replaced, capped, over-cap, and cyclic trace chains; reporter
  failure after trace output begins; and invalid-input hard failure;
- `test_runtime_panic_no_allocation.c` link-wraps the heap operations and
  verifies that rendering a valid trace never calls one;
- `test_runtime_math.c` checks independent math fixtures and qualified finite
  results, including inverse-angle principal ranges/branch cuts and hyperbolic domains,
  poles, tiny/huge finite inputs and result ranges, plus separate error-function
  tails and certified final underflow.
  Explicit observation modes support the [retained numerical evidence](../golden/oracles/standard_math/README.md).

The allocation-failure, I/O, and panic harnesses share only the small system
error-reporting helper in `runtime_test_support.c`. The Makefile builds and runs the runtime archive
before entering the runtime test Makefile, which retains the archive dependency
for direct use. It runs the harnesses in responsibility order so a failure
identifies the affected boundary directly.

Passing tests write nothing to stdout or stderr and compile under C11 with
`-Wall -Wextra -Werror`.

Exact symbols, signatures, output bytes, versioning rules, and responsibility
boundaries belong only in the [runtime ABI](../../docs/compiler/RUNTIME_ABI.md);
the symbol-set check is executable evidence for that single authority.

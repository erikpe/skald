# Golden Test Fixtures

Golden tests exercise complete source-to-diagnostic or source-to-executable
behavior through the Rust `skald-golden` runner. General test-layer guidance
lives in the [testing guide](../../docs/development/TESTING.md); this file owns
the fixture format and runner workflow.

## Organization and ownership

The runner recursively discovers `**/*.golden.toml` below this directory and
loads repository variants from `config.toml`. Each spec groups related source
programs under a language, runtime, or toolchain feature directory. A test
program belongs to exactly one spec; use named runs when several data cases can
share one compilation without obscuring the behavior under test.

Planning validates every spec and referenced path before filtering. It also
audits the complete fixture tree: every source, external expectation, and data
file must have exactly one spec owner. Explicit source and data references
determine ownership first. Compiler module and standard-library roots own
otherwise unowned provider files, and read-only fixture working directories
own otherwise unowned contained data. This lets aggregate tests import and
read fixtures owned by individual specs. For otherwise unowned files, the
nearest enclosing directory root determines ownership, allowing nested
aggregates to contain supporting files and pending inputs. Competing explicit
owners or equally specific directory owners are still errors.
`oracles/` is the sole non-discovered
area; it contains independent generators for checked-in corpora, and each
generator names the spec and external files it updates.

Feature-local READMEs describe observation ownership and useful filters.
Provider trees belong below their feature's `cases/` directory so supporting
`.ska` files remain part of one typed compiler invocation rather than becoming
independent tests.

## Spec format

Every spec starts with `schema = 1` or `schema = 2`. Schema 1 is the frozen
singular-expectation format. Schema 2 adds independent matcher collections and
compile-fail stdout expectations while retaining the singular syntax as
shorthand. Repository variants remain in schema-1 `config.toml`; omitted
`variants` selects `default`.

A native test compiles one source once per selected variant and may execute it
through several named runs:

```toml
schema = 1

[[test]]
name = "format"
mode = "run"
source = "format.ska"
compiler_args = ["--no-stdlib"]
variants = ["default"]

[[test.run]]
name = "small"
args = ["12"]
stdin = { inline = "input" }
expect = { stdout = { file = "data/small.stdout" } }

[[test.run]]
name = "large"
argv_file = "data/large.argv"
expect = { stdout = { match = "contains", inline = "done" } }
```

A compile-fail test requires compiler status 1. Schema 1 also requires empty
stdout. Its stderr expectation is explicit:

```toml
[[test]]
name = "wrong_type"
mode = "compile-fail"
source = "wrong_type.ska"

[test.expect.stderr]
match = "starts-with"
inline = """error[TYP005]: return value has the wrong type
 --> tests/golden/example/wrong_type.ska:2:12"""
```

Schema 2 may match compiler stdout explicitly and may attach one or more
independent matchers to native stdout, native stderr, compile-fail stdout, or
compile-fail stderr:

```toml
schema = 2

[[test]]
name = "several_errors"
mode = "compile-fail"
source = "several_errors.ska"

[test.expect.stdout]
match = "exact"
inline = ""

[[test.expect.stderr.matches]]
name = "invalid left operand"
match = "contains"
inline = """error[TYP010]: invalid left operand
 --> tests/golden/example/several_errors.ska:3:9"""

[[test.expect.stderr.matches]]
name = "invalid right operand"
match = "contains"
file = "expected/invalid-right-operand.stderr"
```

The compact equivalent uses TOML inline tables:

```toml
[test.run.expect.stdout]
matches = [
  { match = "starts-with", inline = "header" },
  { match = "contains", file = "expected/result.stdout" },
]
```

Logical module entries omit `source` and express the invocation with typed
compiler arguments:

```toml
[[test]]
name = "modules"
mode = "run"
compiler_args = [
  "--entry", "app::main",
  "--module-root", "cases/modules",
  "--no-stdlib",
]

[[test.run]]
name = "default"
```

Source, module-root, standard-library-root, working-directory, input, and
expectation paths are relative to the containing spec and must remain inside
the golden root. Unknown compiler arguments pass through unchanged.

## Inputs, processes, and expectations

Inline data is UTF-8. External data files and `argv_file` are loaded byte for
byte without newline, encoding, whitespace, zero-byte, or terminal-escape
normalization. An argument file is a sequence of NUL-terminated byte strings;
consecutive delimiters preserve empty arguments, and every nonempty file must
end in NUL.

An omitted run expectation defaults to exit code `0` with exact empty stdout
and stderr. Within an explicit expectation, omitting `exit` likewise defaults
to `0`, so successful cases should specify only the streams or output files
they actually own.

Omitted stdout and stderr expectations mean exact empty bytes. Compile-fail
stderr remains required and cannot be empty or ignored. In schema 2,
compile-fail stdout is optional and defaults to exact empty bytes.

Singular stream expectations support `exact` (the default), `starts-with`,
`contains`, or `ignore = true`; partial fragments must be nonempty. Schema-2
`matches` is a nonempty AND-list: every matcher independently examines the
same complete captured stream and every matcher must succeed. Declaration
order affects result ordering, not acceptance, and compatible matchers may use
the same actual bytes. Each matcher selects `exact`, `starts-with`, or
`contains`, exactly one `inline` or `file` source, and an optional nonempty
`name` unique within that stream. `matches` cannot coexist with singular
fields, and `ignore` applies only to a whole stream.

Inline and file data work with every match mode and may be mixed within one
matcher list. An exact matcher may coexist with partial matchers but normally
dominates them. Use exact matching for complete output ownership and reviewed
partial matchers for stable diagnostic or panic fragments that may gain richer
surrounding context.

When one compile-fail source intentionally contains several independent
invalid cases, give each intended primary diagnostic a named `contains`
matcher. Include its diagnostic code, primary message, and source location so
similar cases remain distinct. Do not match labels, notes, recovery messages,
or secondary diagnostics unless those details are themselves part of the
test's contract.

Each run receives a private mode-`0700` temporary directory. Declared
`input_files` are written there, `output_files` are compared afterward, and
`{tmp:name}` in arguments or stdin expands to an absolute named path. The
private directory is the default working directory. A
`cwd = { fixture = "..." }` directory is shared and read-only; the runner never
populates it.

Child environments are rebuilt from the toolchain allowlist plus declared
values and a private `TMPDIR`. Stdin writing and output capture proceed
concurrently. Each process has a 60-second default timeout, and Linux timeouts
terminate the complete child process group. Stdout and stderr are each retained
up to 4 MiB while the reader continues draining; crossing the limit fails the
stage and reports the complete observed size rather than treating the retained
prefix as complete output. Generated assembly and each declared output-file
expectation or observation have a separate 32 MiB limit. Files exactly at the
limit remain valid, while an oversized file fails without loading its complete
contents. `serial = true` requests exclusive execution; equal names in
`resources = ["..."]` prevent only those nodes from overlapping.

Compiler output is captured before any portability adjustment. For a
compile-fail invocation whose resolved module or standard-library roots share
a fixture-owned parent, the runner removes every non-overlapping occurrence of
that absolute parent prefix from the stderr view used for expectations,
compiler determinism, and reports. It preserves all other bytes, including
non-UTF-8 data, and keeps the raw capture available to the runner API. Capture
overflow and pipe failures are based on the raw process and remain failures
even when retained diagnostic bytes are normalized.

The runtime is prepared once when a selection contains native tests.
Independent compiler, linker, and run nodes share the bounded worker pool.
Failed prerequisites cancel dependents without stopping unrelated work unless
`--fail-fast` is selected. Final reporting remains in canonical ID order.

## Selection and determinism

Canonical leaf IDs have the form
`<spec-without-.golden.toml>::<test>::<variant>::<run>`; compile-fail leaves end
in `::<compile>`. `--filter` and `--exclude` are repeatable, `*` stays within a
path or identity component, and `**` crosses components. `--exact` selects one
leaf, `--variant` restricts variants, and an empty selection is an error unless
`--allow-empty` is explicit.

Determinism defaults to `off`: each compiler and native process runs once.
`compile` repeats compiler processes and compares assembly or diagnostics.
`full` also repeats native processes and compares their complete observations.

Common commands from the repository root are:

```text
make golden-test
make golden-release-test
make golden-filter GOLDEN_FILTER='syntax/**'
make golden-exact GOLDEN_ID='primitive_strings/values::values::default::bytes_slices_and_concatenation'
make golden-determinism-test
scripts/golden.sh --list --filter 'modules/**'
scripts/golden.sh --explain '<canonical-leaf-id>'
scripts/golden.sh --determinism compile --filter 'declarations/**'
scripts/golden.sh --format json --filter 'runtime/**'
```

`--jobs 1` is useful for sequential debugging. `--show-output` includes passing
observations, `--slowest N` reports stable timings, and `--format json` or
`--format junit` emits machine-readable results. There is no blessing or
implicit expectation-update mode.

`--explain` renders matcher lists in declaration order as
`<stream>.matches[<index>]`, including an optional name, match mode, and the
canonical inline value or external path. Human reports use the same stable
index when a matcher has no name. With `--show-output`, passing observations
include every matcher status and offset as well as the captured stream once.

JSON stream objects retain the singular `policy` and `match_offset` fields for
compatibility. They also contain an ordered `matchers` array with each
matcher's index, optional name, policy, status, offset, expected-byte details,
and any load error. For a matcher collection, the legacy `policy` and
`match_offset` fields are `null`; the `matchers` array is authoritative. An
ignored stream has policy `ignore` and an empty matcher array. The captured
`length` and escaped bytes remain on the stream object rather than being
duplicated in every matcher result. JUnit emits one failure element per failed
matcher in stream and declaration order.

Passing run sandboxes are deleted unless `--keep-all-artifacts` is selected.
Build products and failed or incompletely prepared sandboxes remain under
`build/golden/` and are identified in failure reports. These artifacts are
disposable.

The standard math source consumers replay independent retained data through
direct and function-value calls in both MIR profiles and with reachability
disabled. Inverse-angle cases separately check principal ranges and atan2 sign
conventions, with context cases for argument order, static initialization and
managed cleanup. Hyperbolic consumers also check tiny inputs, huge inverse
arguments, domains/poles and result ranges. Error-function consumers retain
separate complementary tails, gradual underflow and the certified zero boundary. See the [math oracle workflow](oracles/standard_math/README.md)
for generation and supported-host qualification capture.

Integer-power consumers separately replay the exact specified binary64 sequence
for full-width exponents, with ordinary direct/function-value calls. Mathematical
real-power error observations remain separate from composition acceptance; see
[integer-power evidence](oracles/standard_math/POWI_COMPOSITION_EVIDENCE.md).

The complete scalar-math consumer checks every frozen signature/constant against
the common independent corpus in three profiles and both call forms, with
separate cross-family static/inline/cast compositions. The [per-entry audit](oracles/standard_math/COMPLETE_NUMERICAL_AUDIT.md)
retains native evidence; ordinary reference checks validate it without a compiler
or MPFR, while goldens replay current implementation behavior.

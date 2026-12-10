# Runtime ABI

Status: authoritative for the current compiler/runtime compatibility contract,
public C header, platform requirements, and runtime responsibility boundary.
Explicitly marked frozen additions confirm when a
selected future compiler feature leaves that boundary unchanged.
Source-visible external declarations are owned by
[Modules and Foreign Interoperation](../language/MODULES_AND_INTEROP.md), and
target calling conventions are owned by the
[Backend and Target Contract](BACKEND.md).

## Artifact and public surface

The runtime is a C11 static library built as
`build/runtime/libskald_runtime.a`. Its ABI contract is declared in
`runtime/include/skald_runtime.h` and the additive primitive math header
`runtime/include/skald_math.h`. The callable declarations are public ABI
entry points; the trace records and hidden TLS declaration in the same header
form a compiler/runtime-private data contract.

The build writes `build/runtime/build-config.txt` beside the archive. This
versioned record contains the selected C compiler, archiver, and effective C
flags, effective math flags and ordered math libraries. `CFLAGS` supplies the
caller-controlled prefix; the Makefile always appends its required C11, warning, and include flags. Every runtime object and
test harness depends on the record. An identical invocation preserves it and
stays incremental, while changing the compiler, archiver, or effective flags
replaces the record and invalidates all products built with the prior
configuration. `make clean` removes both the products and this record.

Optional values add no runtime entry point or ABI-version change. The
`(shared T)?` zero niche is handled entirely by generated branches; zero is
never passed to allocation, deallocation, finalization, or ordinary
shared-owner machinery.

The implemented [function-value compiler contract](FUNCTION_VALUES.md) likewise
adds no runtime entry point, environment, allocation, owner operation, public
symbol, panic reason, or compatibility change. Its non-null code
pointers and indirect calls are entirely compiler/backend-owned; runtime ABI
version 9 and `ska_rt_abi_v9` remain unchanged.

The implemented [static-field contract](../language/STATIC_FIELDS.md) likewise
adds no public symbol, runtime startup or shutdown service, root-registration
service, panic reason, or ABI-version change. Static slots, eager initializer
bodies, and the private program initializer and finalizer are
compiler/backend-owned. The generated process-entry wrapper calls the
initializer after the unchanged compatibility marker and before Skald entry,
then preserves the entry result across the finalizer on normal return. Abrupt
termination does not unwind static state. Runtime ABI version 9,
`skald_runtime.h`, and its marker remain unchanged. Static fields do not alter
instance object layouts, dispatch metadata, internal call classification, or
the primitive-only external ABI.

The implemented [process-argument contract](../language/PROCESS.md) also leaves
this surface unchanged. Its Linux implementation is ordinary Skald source
over `std::io::read_file`; runtime ABI version 9 and the parameterless process
wrapper remain current. It adds no C `argc`/`argv` capture, retained host
pointer, runtime global, public symbol, or compatibility-marker change.

Implemented
[structural indexing and slicing](INDEXING_AND_SLICING.md) likewise changes no
runtime boundary. Class and interface brackets become ordinary direct,
virtual, or witness calls before HIR; built-in arrays retain their existing
intrinsic pipeline. `Str` and `Vec<T>` protocols are ordinary standard-library
methods. There is no structural runtime symbol, descriptor, dispatch shape,
panic entry point, ABI-version change, or compatibility-marker change.

The current header contract is:

```c
#include <stdint.h>

#define SKALD_RUNTIME_ABI_VERSION UINT64_C(9)
#define SKALD_RUNTIME_ABI_MARKER ska_rt_abi_v9

typedef struct SkaRtTraceContext SkaRtTraceContext;
typedef struct SkaRtTraceLocation SkaRtTraceLocation;
typedef struct SkaRtTraceFrame SkaRtTraceFrame;

struct SkaRtTraceContext {
    const uint8_t* name;
    uint64_t name_length;
    const uint8_t* path;
    uint64_t path_length;
};

struct SkaRtTraceLocation {
    const SkaRtTraceContext* context;
    uint64_t line;
    uint64_t column;
};

struct SkaRtTraceFrame {
    SkaRtTraceFrame* previous;
    const SkaRtTraceLocation* location;
};

extern __attribute__((visibility("hidden")))
    _Thread_local SkaRtTraceFrame* ska_rt_trace_top;

void SKALD_RUNTIME_ABI_MARKER(void);
uint64_t ska_rt_abi_version(void);

void *ska_rt_alloc(uint64_t byte_count);
void ska_rt_free(void *allocation);

_Noreturn void ska_rt_panic(const uint8_t* bytes, uint64_t length);

int64_t ska_rt_io_standard_handle(uint8_t stream);
int64_t ska_rt_io_open(const uint8_t* path, uint64_t path_length, uint8_t mode);
int64_t ska_rt_io_read(int64_t handle, uint8_t* destination, uint64_t capacity);
int64_t ska_rt_io_write(int64_t handle, const uint8_t* source, uint64_t length);
int64_t ska_rt_io_close(int64_t handle);
```

Primitive formatting, parsing, and line output are ordinary standard-library
code over `Str` and the byte-I/O boundary. The runtime has no primitive text
conversion or scalar observation entry point.

## Primitive math adapters

The additive version-9 math surface is declared in `skald_math.h` and implemented
in the cohesive `runtime/src/math.c` owner:

```c
double ska_rt_math_fma(double x, double y, double z);
double ska_rt_math_rem_trunc(double x, double y);
double ska_rt_math_remainder_nearest(double x, double y);
double ska_rt_math_scale_pow2(double x, int64_t exponent);
double ska_rt_math_exp(double x);
double ska_rt_math_exp2(double x);
double ska_rt_math_exp_m1(double x);
double ska_rt_math_ln(double x);
double ska_rt_math_log2(double x);
double ska_rt_math_log10(double x);
double ska_rt_math_ln_1p(double x);
double ska_rt_math_cbrt(double x);
double ska_rt_math_hypot(double x, double y);
double ska_rt_math_pow(double base, double exponent);
double ska_rt_math_sin(double x);
double ska_rt_math_cos(double x);
double ska_rt_math_tan(double x);
double ska_rt_math_asin(double x);
double ska_rt_math_acos(double x);
double ska_rt_math_atan(double x);
double ska_rt_math_atan2(double y, double x);
double ska_rt_math_sinh(double x);
double ska_rt_math_cosh(double x);
double ska_rt_math_tanh(double x);
double ska_rt_math_asinh(double x);
double ska_rt_math_acosh(double x);
double ska_rt_math_atanh(double x);
double ska_rt_math_erf(double x);
double ska_rt_math_erfc(double x);
```

The adapters delegate single-rounding product-plus-sum to C `fma`, exact
truncated-quotient remainder to C `fmod`, and exact nearest/ties-even-quotient
remainder to C `remainder`. The remainder adapters preserve dividend zero signs
and subnormals, return a finite dividend unchanged for an infinite divisor, and
return numerical NaNs for infinite dividends, zero divisors or NaN inputs.
They do not form a rounded quotient. Scaling accepts a full-width signed exponent:
zeros/infinities retain their signs and NaNs remain numerical NaNs regardless of
exponent. For other inputs, exponents outside [-2098, 2098] produce signed zero
or infinity; only the bounded range is narrowed to C `int` and passed to `scalbn`.
Binary64's magnitude range proves the guards and the bounded conversion is safe
even for a minimum-width C `int`. `scalbn` supplies final-only rounding and gradual
underflow. Decomposition uses source bit logic and ordinary inline results, so
there is no C aggregate return or pointer-output export. Exponential/logarithmic adapters call C `exp`, `exp2`, `expm1`, `log`, `log2`,
`log10` and `log1p`, respectively. Domain/pole/overflow behavior follows the
[source numerical contract](../language/MATH.md#exponentials-logarithms-and-real-powers),
without a source-visible error code or numerical-domain report. The small-argument
operations use their dedicated libm functions. Cube root uses C `cbrt`, preserving
signed zero/infinity. The magnitude adapter handles infinity before NaN, then
uses C `hypot` to avoid premature intermediate square overflow/underflow.

Floating power resolves zero-exponent/+1 identities, -1/infinite-exponent
identity, NaNs, infinite exponents, zero/infinite bases and negative finite domains
in the specified order. A private finite-exponent classifier uses `memcpy` into
`uint64_t`, bounded exponent/significand shifts and no floating-to-integer cast.
Values at least `2^53` are even; remaining integer parity controls the result sign.
C `pow` evaluates the positive magnitude and the adapter applies that sign,
including for final zero/infinity results. These helpers are private to the C
math owner and add no exported bit-classification ABI. Forward trigonometric
adapters preserve sine/tangent zero signs, return one for cosine of either zero,
return numerical NaN for nonfinite inputs, and call C `sin`/`cos`/`tan` for finite
range reduction. There is no `sincos` dependency or paired C export: source code
constructs inline `SinCos` from two scalar calls. Angle conversions are ordinary
source multiplications with no runtime export. Inverse-angle adapters explicitly
classify NaNs/domains and preserve zero signs. They normalize asin/acos endpoints,
atan infinities and every zero/infinity atan2 quadrant using independently rounded
binary64 pi (`400921fb54442d18`), pi/2 (`3ff921fb54442d18`), pi/4
(`3fe921fb54442d18`) and 3*pi/4 (`4002d97c7f3321d2`). Ordinary finite cases
call C asin/acos/atan/atan2; atan2 receives y then x without an intermediate ratio.
Separate principal-range/sign checks accompany finite four-step qualification.
Hyperbolic adapters explicitly propagate NaNs, retain the odd-function zero
signs, return cosh's positive one/positive infinity and tanh's signed one at
infinity, reject acosh below one, return positive zero at acosh(1), and distinguish
atanh's signed-infinity poles at +/-1 from its NaN domain outside [-1,1]. Each
ordinary finite input uses its corresponding C sinh/cosh/tanh/asinh/acosh/atanh
algorithm, without an exp/log or squaring composition. Tiny results, legitimate
final overflow and huge finite inverse arguments follow the qualified contract.
Error-function adapters preserve erf's signed zeros, map infinities to signed
one, and return erfc's exact one/two/positive-zero endpoints; both propagate
NaN. Ordinary finite calls use separate native erf/erfc algorithms, without
subtractive complementary evaluation. A certified erfc cutoff at input bits
`403b39dc41e48bfd` returns positive zero at/above the first binary64 argument
whose mathematical result rounds to zero. Directed enclosures of that input
and its predecessor, together with decreasing erfc, justify the correction to
native tail double rounding. It introduces no extended-precision ABI or extra
native symbol. Remaining finite results follow independent four-step qualification.
All adapters use primitive
binary64 values only, with no Skald owner, aggregate result, allocation, report or
numerical-domain panic. The existing nearest/ties-even environment and gradual
underflow apply. NaN encodings and hidden host errno/floating status are not source
APIs. Compiler-known math calls have a checked pure service identity; a same-named
source extern does not acquire that identity or its effect contract.

`MATH_LIBM_FUNCTIONS` owns the explicit native-function list in the runtime
Makefile. Math compilation disables each listed function's builtin expansion
with `-fno-builtin-<name>` and adds `-ffp-contract=off`. Explicit math calls stay
libm calls on the baseline, and ordinary C arithmetic is not contracted.
The Makefile rejects requested fast/finite-only, zero-sign-discarding, associative,
reciprocal and unsafe-math optimization flags; the math header also rejects
incompatible effective compiler macros and non-binary64 `double` formats. These
checks apply when building rather than cleaning. `build-config.txt` records the
math compiler options and `-lm`, and changes invalidate the math object/test along
with the other products. The exact export inventory includes every adapter declared above.

The target owns its ordered runtime library dependencies. The shared Toolchain
links assembly, then the runtime archive, then `-lm`; the CLI and golden runner
need no user linker wrapper or manual flag. The marker remains `ska_rt_abi_v9`:
these are additive primitive exports, not layout or calling-convention changes.
A pre-math version-9 archive still links code requiring only its old surface, but
fails linking code referencing a missing math symbol. Link failure preserves
existing output artifacts and reports the missing symbol normally. Version-8 archives
remain incompatible through the unchanged version-9 marker check.

## Byte I/O ABI

ABI version 9 implements the five host operations over handles, scalars, and
byte pointer/length pairs shown in the public surface above. They form the
runtime half of the [standard I/O compiler and runtime contract](IO.md). The
compiler's canonical intrinsic identities, typed I/O HIR, verified
target-independent MIR, and x86-64 lowering are implemented. Generated calls
pass only fixed-width scalars and checked byte pointer/length pairs; array
descriptors and owners remain compiler-private.

`ska_rt_io_standard_handle` accepts selector `0` for stdin, `1` for stdout, or
`2` for stderr and returns the corresponding raw POSIX descriptor. Mode `0`
to `ska_rt_io_open` opens an existing raw byte path read-only and requests
close-on-exec. Open copies and terminates the counted path for the host call,
rejects embedded zero, frees the adaptation before returning, and retains no
path object.

Read and write perform at most one successful POSIX transfer. They retry
`EINTR` before progress, may return partial progress, and cap a request to
`SSIZE_MAX`. A zero-length transfer returns zero without dereferencing its
pointer or entering the host call. Close makes exactly one attempt and is not
blindly retried after `EINTR` because the descriptor state may already have
changed.

Non-negative open and standard-handle results are handles; non-negative read
and write results are transferred byte counts; read zero is EOF; and close
zero is success. An ordinary host failure is returned as negative `errno`.
Embedded-zero paths return `-EINVAL`, paths whose terminated representation
cannot be sized return `-ENAMETOOLONG`, and host allocation failure while
adapting a path returns `-ENOMEM`.

Invalid selectors, modes, negative or `int`-unrepresentable handles, and null
pointers paired with nonzero lengths are runtime contract defects and do not
return a host-style error. A nonnegative representable descriptor that the
host has closed or never assigned is structurally valid and ordinarily
returns `-EBADF` from read, write, or close.

This boundary exposes no `Str`, Skald array descriptor, shared owner, buffer
growth, whole-input loop, partial-write completion, public error message,
`FILE *` buffering, flushing, or standard-handle closure.

## Version and link compatibility

ABI version 9 uses the exported no-op marker `ska_rt_abi_v9`. Every generated
process entry wrapper calls that exact symbol before entering Skald code. A
version-8 or otherwise incompatible runtime archive therefore fails
normal linking with an undefined-symbol error rather than producing an
executable with mismatched compiler/runtime assumptions.

`ska_rt_abi_version()` returns `SKALD_RUNTIME_ABI_VERSION` for inspection and
direct runtime tests. It is not the compatibility guard because calling it
would already require a successful link.

An incompatible runtime change must update all of these together:

- the numeric version and version-specific marker in the public header;
- the marker exported by the runtime implementation;
- the marker referenced by every backend-generated process entry; and
- contract, link-mismatch, and native integration tests.

The marker name is deliberately version-specific. Keeping the old marker on an
incompatible runtime would defeat the link guard.

The runtime-trace state contract was the incompatible change that advanced the
current implementation to ABI version 9 with marker `ska_rt_abi_v9`. A
version-8 archive is intentionally incompatible. The numeric constant, marker
macro and definition, backend reference, link-mismatch test, and version
assertions move together for every future incompatible change.

## C platform requirements

The current runtime implementation requires:

- C11 compilation;
- POSIX descriptors, `open`, `read`, `write`, and `close`, including
  close-on-exec support;
- the standard-error descriptor for allocation-free panic records;
- eight-bit bytes (`CHAR_BIT == 8`);
- exact-width `int64_t`, `uint64_t`, and `uint8_t` types from `<stdint.h>`.

The implementation enforces the byte property at compile time. The direct
contract harness repeats the runtime's platform requirements independently so
a mismatch fails while building the runtime suite. The current compiler target
maps Skald primitive values to these C types as described in the
[external C ABI](BACKEND.md#external-c-abi).

## Allocation and deallocation

`ska_rt_alloc(byte_count)` requires a nonzero byte count representable by C
`size_t`. It converts the count exactly, calls `malloc`, and returns suitably
aligned non-null storage of at least the requested size. A zero count or a
count that cannot be represented by `size_t` is a runtime contract defect and
uses the private hard-failure path. Host allocation failure for a valid
request calls `ska_rt_panic` with the catalog message `memory allocation
failed`. None of these paths returns.

`ska_rt_free(allocation)` requires the exact non-null base pointer returned by
one successful `ska_rt_alloc` call that has not already been freed. It passes
that pointer to `free` exactly once. Violating this precondition is a
compiler/runtime defect.

These functions know only byte counts and allocation base pointers. They do
not know object layout, initialize reference counts, inspect metadata, invoke
finalizers, retain owners, or release owners. `malloc`, `free`, and the common
unrecoverable termination helper remain implementation details.

## Panic-reporting ABI

ABI version 9 exports this reporting entry point:

```c
_Noreturn void ska_rt_panic(const uint8_t* bytes, uint64_t length);
```

`ska_rt_panic` receives a length-delimited byte sequence. `bytes` may be null
only when `length` is zero; otherwise it points to at least `length` readable
bytes. The runtime does not receive or inspect a Skald `Str`, array
descriptor, ownership header, class layout, or terminating zero. Generated
code extracts the backing byte address and logical length from the already
validated `std::str::Str` descriptor before crossing this ABI.

For a valid call, the reporter writes these bytes to C `stderr`, in order:

1. the seven ASCII bytes `panic: `;
2. exactly `length` bytes beginning at `bytes`; and
3. one line feed (`0x0a`).

Embedded zero and newline bytes are payload data and are written unchanged.
The reporter performs no allocation. It uses retrying direct writes to the
standard-error file descriptor, including partial-write and interruption
handling, so no C stream buffer or separate flush participates. After the
complete record, it terminates through `_Exit(EXIT_FAILURE)`. The language
guarantees unsuccessful termination but does not expose the platform's exact
numeric status. No Skald code resumes and no Skald cleanup runs after
reporting begins.

If writing the record fails, the reporter immediately calls
`_Exit(EXIT_FAILURE)`. A prefix or other partial record may already be
visible. The failure path does not call `ska_rt_panic` recursively and does not
attempt a second diagnostic.

A nonzero length with a null pointer, an unreadable range, or another violated
reporter precondition is a compiler/runtime defect. The runtime uses a private
hard-failure path for preconditions it can check; it must not render such a
defect as a Skald `panic:` record. The exact hard-failure instruction or
signal is private, but normal return is forbidden.

The source-level API, flow behavior, and sole static-message catalog are owned
by the [language panic contract](../language/ERRORS.md#frozen-panic-design).
The version-9 reporter discovers an optional active trace through hidden TLS
while keeping this reporter signature. Enabled Linux x86-64 backend emission
publishes frames and precise source-call and central failure locations by
default. Exceptions remain deferred.

## Runtime trace ABI version 9

The runtime half of tracing is implemented in ABI version 9. Its
compiler/runtime-private record contract is:

```c
typedef struct SkaRtTraceContext SkaRtTraceContext;
typedef struct SkaRtTraceLocation SkaRtTraceLocation;
typedef struct SkaRtTraceFrame SkaRtTraceFrame;

struct SkaRtTraceContext {
    const uint8_t* name;
    uint64_t name_length;
    const uint8_t* path;
    uint64_t path_length;
};

struct SkaRtTraceLocation {
    const SkaRtTraceContext* context;
    uint64_t line;
    uint64_t column;
};

struct SkaRtTraceFrame {
    SkaRtTraceFrame* previous;
    const SkaRtTraceLocation* location;
};

extern _Thread_local SkaRtTraceFrame* ska_rt_trace_top;
```

On Linux x86-64 the records occupy 32, 24, and 16 bytes respectively. The
runtime defines `ska_rt_trace_top` as zero-initialized, hidden, and
non-preemptible; generated statically linked code accesses it directly with
the local-exec TLS model. The symbol is a versioned compiler/runtime
compatibility dependency, not a source-callable C entry point. The runtime
does not push, pop, replace, allocate, validate, or impose an execution-depth
limit. Generated code owns those operations and publishes only live native
frame records.

`SkaRtTraceContext` and `SkaRtTraceLocation` point only to immutable,
length-delimited compiler-emitted metadata. The stack record copies no name,
path, line, or column: it stores only its previous link and current location
pointer. One eight-byte TLS top pointer is the only per-thread runtime state.
The runtime interprets no Skald string, module, declaration identity,
`SourceId`, `Span`, MIR, or object layout.

The version-9 `ska_rt_panic(bytes, length)` signature and initial panic record
remain unchanged. After writing its line feed, a non-null trace top adds:

```text
stacktrace:
  at app::load (app/load.ska:18:9)
  at app::main (app/main.ska:7:5)
```

The reporter walks newest first, writes length-delimited context and path
bytes directly, and converts each `u64` line and column in fixed local buffers.
It allocates nothing and applies the existing retry, partial-write, immediate
write-failure exit, and final `_Exit(EXIT_FAILURE)` rules to the complete
output. It renders at most 256 frames; if another non-null link remains, it
writes `  ... outer frames omitted` plus one line feed without counting the
tail. A null top preserves the current single-line panic output.

Frame-chain corruption is a compiler/runtime defect. The renderer's fixed cap
prevents an unbounded cycle, but it does not attempt to validate arbitrary
non-null addresses or recover from an invalid link. Hard-failure paths remain
silent and never request trace rendering. Compile-time omission publishes no
frame, so a runtime containing this support still produces the current
single-line record for an omitted-trace program.

The checked x86-64 pipeline references the version-9 compatibility marker,
plans enabled trace data in its typed artifact catalog, and emits deterministic
retained context/location metadata only after exact program closure. LIR trace
actions and selected target operations maintain one linked frame for every
enabled source activation. The compiled code replaces
the active location at source/external calls, taken dynamic or static reporter
edges, source operations entering generated helpers or allocation, and taken
inline ownership-overflow edges. Omitted helpers inherit their caller's
location and never publish a frame. `--omit-runtime-trace` deliberately leaves
the trace top null, preserving the single-line output for that build. The
compiler contract remains described by
[Phases and IR](PHASES_AND_IR.md#runtime-trace-phase-boundary) and the
[backend contract](BACKEND.md#runtime-trace-target-boundary).

## Responsibility boundary

The current version-9 runtime owns its version/link guard, checked byte
allocation/deallocation, panic reporter, and five narrow handle/byte I/O
operations above. It has no public ABI for:

- shared ownership or reference counting;
- object, class, interface, or dynamic-type metadata;
- garbage collection, roots, tracing, safepoints, or write barriers;
- strings, array descriptors, source-level files/streams, or broader I/O;
- runtime-managed trace push, pop, location replacement, or metadata creation;
- recoverable or checked exceptions.

Produced exact-class objects passed to read-only class, interface, or `Obj`
aliases remain entirely compiler-owned. The caller materializes and destroys
the inline temporary, while the internal calling convention carries its
selected address, complete-object address, and metadata address. No runtime
allocation, lifetime service, object symbol, or ABI-version change is
involved; checked type operations may still use the existing generic panic
reporter on their ordinary failure path. The compatibility marker remains
`ska_rt_abi_v9`.

Future language designs may require more of these responsibilities, but they
do not exist merely because a runtime library is present.

The implemented
[array compiler contract](ARRAYS.md#internal-abi-and-runtime-boundary) requires
generated code to keep array length, element lifecycle, indexing, slicing,
backing anchors, shared counts, and finalization compiler-owned while reusing
the existing checked byte allocation and deallocation symbols. It therefore
adds no public C symbol or ABI-version change. Array construction and cleanup
exercise this boundary directly: nonempty inline arrays
use `ska_rt_alloc` and `ska_rt_free`, while empty arrays call neither. The
runtime remains unaware of descriptors, headers, lengths, element types, and
generated helper identities.

Shared ownership uses this minimal boundary as defined in the
[Shared-Ownership Compiler and Runtime Contract](SHARED_OWNERSHIP.md#minimal-c-runtime-abi).
Reference counting, metadata, anchors, and finalizer selection remain
compiler-owned.

The implemented
[optional-values compiler contract](OPTIONAL_VALUES.md#c-runtime-abi)
adds no public C symbol and requires no runtime ABI version change. Optional
state, presence guards, conditional lifecycle, and failure traps are
compiler-owned; an absent `(shared T)?` zero word never crosses into ordinary
shared-owner or allocator operations. Primitive and exact-class inline
optionals, including checked payload guard counts and failure traps, implement
this compiler-owned boundary without changing the runtime marker or adding a
runtime symbol.

The implemented
[compositional optional contract](OPTIONAL_VALUES.md#array-composition-and-runtime-boundary)
preserves that boundary for recursive tagged wrappers and optional inline
arrays across aggregate storage, internal dispatch, array elements, and
checked payload aliases. It reuses ordinary array backing allocation, anchors,
and cleanup and adds no C symbol or ABI-version change.

The implemented
[shared optional box contract](OPTIONAL_VALUES.md#shared-optional-box-representation)
adds no public C symbol or ABI-version change. Generated code uses
`ska_rt_alloc` for the checked header-plus-optional size and `ska_rt_free` for
the exact base after compiler-generated last-owner finalization. Primitive box
descriptors select distinct no-op finalizers; lifecycle-bearing payloads select
recursive compiler-generated finalizers without changing this runtime
boundary. The runtime does not know box descriptors,
optional targets, dynamic object classes, presence state, guards, owner views,
or finalizer identities. `shared P?` remains a nonzero one-word owner; an
absent outer `(shared P?)?` is branched around before any ordinary owner or
allocator operation. Runtime ABI version 9 and `ska_rt_abi_v9` remain
unchanged.

Final instance and static fields add no runtime state, write barrier, public
symbol, or service. Construction, verified complete-value assignment, eager
static publication, destruction, and primitive-box payload reads use existing
compiler-generated code and ordinary storage. Runtime ABI version 9 remains
unchanged.

The frozen [strings compiler contract](STRINGS.md) likewise adds no public C
symbol or ABI revision. Literal backing, array metadata relocations,
descriptor materialization, and immortal retain/release behavior are generated
compiler responsibilities; the runtime marker remains version 9.

Primitive integer comparisons likewise add no public C symbol or ABI revision.
The x86-64 backend selects signed or unsigned target conditions and
materializes canonical boolean results entirely in generated code; the runtime
marker remains version 9.

## Loop ABI boundary

The implemented `while`, `break`, and `continue`
[source contract](../language/FUNCTIONS_AND_CONTROL_FLOW.md#while-loops-and-loop-exits)
and [phase representation](PHASES_AND_IR.md#while-loop-representation)
add no public C symbol, runtime state, or ABI-version change. The runtime marker
remains `ska_rt_abi_v9`.

Loop execution is generated control flow. The runtime never receives or
interprets:

- source loop identities or labels;
- conditions, body blocks, latches, exits, or backedges;
- `break` or `continue` destinations;
- lexical scope or cleanup-depth metadata;
- MIR storage-lifetime epoch operations;
- loop-carried primitive values; or
- iteration counts or optimizer loop metadata.

The implemented [general-iteration contract](ITERATION.md) has the same boundary.
Its receiver, state, optional result, item, calls, and cleanup lower to
ordinary compiler-generated MIR and target code. It adds no runtime symbol,
iterator allocation service, metadata format, external calling convention, or
ABI-version change. The complete receiver and stored-value matrices preserve
this boundary.

Condition and body expressions may independently use existing runtime
allocation, deallocation, panic, or byte-I/O entry points under their ordinary
contracts. Deterministic destruction, shared retain/release, optional
state, array lifecycle, cleanup selection, and storage lifetime transitions
remain compiler-generated operations. Repetition does not create a runtime
loop service around those operations.

The loop feature adds no runtime-managed iterator, scheduler, safepoint, stack
growth, unwinding, tracing, or cancellation mechanism. A future iterator or
concurrency design may use ordinary Skald calls or may justify a separately
versioned runtime addition, but neither is implied by this loop contract.

Direct runtime ABI tests check the unchanged header, exact archive symbol set,
and version marker. Loop behavior, backward branches, and per-iteration cleanup
belong to compiler, backend, assembler, and native golden tests rather than a
new runtime harness.

## Explicit array element-list ABI boundary

The implemented
[explicit array element-list contract](../language/ARRAYS.md#explicit-element-list-construction)
adds no public C symbol, runtime-managed element operation, metadata format, or
ABI-version change. The runtime marker remains `ska_rt_abi_v9`.

Checked backing allocation and release continue through the existing raw byte
allocation boundary. Element expression evaluation, destination-typed
initialization, initialized-prefix tracking, publication, ownership,
lifecycle, and full-expression cleanup are compiler and backend operations.
The runtime never receives an array type, element count as a distinct service,
list expression, initialized prefix, or lifecycle identity.

Allocation failure continues to use the existing allocation and common panic
boundaries. Current non-unwinding termination adds no runtime partial-prefix
cleanup service. Direct runtime tests therefore keep validating the unchanged
allocator, reporter, header, symbol set, and version marker. Primitive,
exact-class, inline-optional, recursively nested inline-array, shared-owner,
and optional shared-owner element-list behavior is implemented entirely in
compiler, verifier, backend, and native execution tests. Class, nested-array,
and shared-owner cleanup reuse ordinary generated lifecycle and one-word
ownership operations.

## Indexed array construction ABI boundary

Indexed array construction adds no public C symbol,
runtime-managed generator, callback ABI, metadata format, or version change.
The marker remains `ska_rt_abi_v9`.

Checked backing allocation and release continue through the existing raw-byte
boundary. Length evaluation, dynamic initialized-prefix state, index binding,
element expression execution, destination-typed initialization, per-element
cleanup, completion proof, and publication remain compiler and backend
responsibilities. The runtime never receives an array type, source expression,
prefix, lifecycle operation, or `Vec` identity. Current non-unwinding failure
adds no runtime partial-prefix cleanup service.

The implemented primitive, exact-class, inline-optional, nested inline-array,
shared-owner, and optional shared-owner paths continue to call only
`ska_rt_alloc`, `ska_rt_free`, the existing panic reporter on failure edges,
and the unchanged `ska_rt_abi_v9` marker. The
requested lengths, initialized prefixes, index bindings, and completion proofs
are compiler-owned storage and emit no runtime metadata. Exact-class elements
reuse ordinary internal lifecycle conventions; optionals and nested arrays
reuse their existing layout, publication, transfer, copy, and destruction
conventions. Shared elements reuse existing one-word retain, transfer, and
release conventions; indexed construction adds no ownership runtime entry.

## Implemented primitive operator ABI boundary

The
[implemented primitive operator profile](../language/TYPES_AND_VALUES.md#implemented-primitive-operator-profile)
adds no public C symbol, runtime-managed value, or ABI-version change. The
runtime marker remains `ska_rt_abi_v9`.

Wrapping arithmetic, division and remainder, bitwise operations, shifts,
floating operations and comparisons, boolean operations, short-circuit
control flow, result canonicalization, and path-dependent cleanup are
compiler-generated. The runtime never receives an operator identity, operand
type, shift count, floating status, logical branch, or temporary-lifetime
state.

Integer division by zero, integer remainder by zero, and excessive shift count
reuse the existing `_Noreturn ska_rt_panic(bytes, length)` entry point. The
compiler supplies their exact static message bytes from the sole
[language catalog](../language/ERRORS.md#frozen-panic-design); the reporter
does not classify the reason. These added callers do not change the reporter
signature, output record, termination behavior, or compatibility marker.

Operator verification belongs to compiler, backend, assembler, and native
tests. Direct runtime tests continue covering the generic reporter rather than
gaining operator-specific ABI harnesses.

## Frozen operator-protocol ABI boundary

The frozen [operator-protocol lowering contract](OPERATOR_OVERLOADING.md)
adds no public C symbol, runtime-managed protocol value, primitive box,
dictionary, reflection record, witness service, allocation, or ABI-version
change. Class protocol operations become ordinary generated interface calls;
primitive specializations become existing generated primitive operations.
The implemented produced primitive read-only alias prerequisite uses
caller-owned scalar storage and the unchanged internal alias ABI.

The runtime never receives an operator spelling, canonical protocol identity,
candidate set, primitive implementation record, or temporary-lifetime plan.
Compiler, verifier, backend, linker-surface, and native tests own all eventual
implementation evidence. Those hardening tests now cover class and primitive
generic realizations, public-symbol absence, and runtime-reference snapshots.
The compatibility marker remains `ska_rt_abi_v9`.

Any future addition outside a separately frozen boundary must first have a
source-language contract, then define its runtime ownership, failure behavior,
ABI representation, version transition, and focused tests.

## Frozen complete primitive cast ABI boundary

The frozen
[complete explicit primitive cast matrix](../language/TYPES_AND_VALUES.md#frozen-complete-explicit-primitive-cast-matrix)
adds no public C symbol, runtime-managed value, or ABI-version change. All
twenty-two pure cells are generated inline and retain the existing
`ska_rt_abi_v9` marker. The compiler catalogs the checked conversion's
distinct termination reason and exact static message while preserving that
marker. x86-64 executes the checked diamond and reaches the existing
reporter on failure without adding a runtime symbol or conversion helper.

Identity, integer, boolean, and integer-to-`f64` conversions are entirely
compiler-generated. Checked `f64`-to-integer conversion also remains
compiler-generated: verified MIR and target lowering own its finite and range
checks, truncation, result carriage, and failure edge. No `u64`-to-floating or
floating-to-integer conversion helper is part of the Skald runtime surface.

An invalid `f64`-to-integer cast reuses the existing
`_Noreturn ska_rt_panic(bytes, length)` entry point with the exact static bytes
`floating-point cast out of range`. The reporter receives neither operand nor
source/target type identity and performs no conversion or classification.
Adding this compiler-generated caller does not change the reporter signature,
output record, termination behavior, or compatibility marker.

Primitive-cast verification belongs to compiler, backend, assembler, and
native tests. Direct runtime tests continue covering the generic reporter and
unchanged symbol/version surface rather than gaining conversion-specific C
harnesses.

## Implemented generic-class ABI boundary

The frozen [generic-class specialization contract](GENERIC_CLASSES.md) adds no
public C symbol, runtime-owned type argument, dictionary, reflection record,
allocation-header field, or ABI-version change. Every accepted application is
compiled as an ordinary exact class before HIR and MIR; its existing concrete
value, owner, array, optional, call, allocation, and lifecycle operations use
the same runtime boundary as equivalent hand-written types.

Specialized private symbols and code size are compiler/backend concerns. The
runtime receives neither a template identity nor an argument list. Existing
external-signature eligibility remains unchanged, and the compatibility
marker remains `ska_rt_abi_v9`.

This boundary is implemented without a runtime change. Direct runtime tests
gain no generic-specific harness; compiler, backend, linker-surface, and native
specialization tests provide the feature evidence while the existing runtime
contract suite continues to freeze the version-9 header and archive surface.

## Implemented generic-interface ABI boundary

The implemented
[generic-interface specialization contract](GENERIC_INTERFACES.md) adds no
public C symbol, allocation-header field, runtime-owned type argument,
dictionary, witness-construction service, reflection record, or ABI-version
change. Closed generic interfaces use the same compiler-emitted object metadata
and interface witness dispatch as ordinary interfaces.

Specialization identities, private symbols, and additional exact witness
entries are compiler/backend concerns. The runtime receives neither a template
identity nor an argument list. Existing external-signature eligibility remains
unchanged, and the compatibility marker remains `ska_rt_abi_v9`.

Compiler, backend, trace, linker, and native golden tests provide the feature
evidence. The direct runtime suite remains generic-agnostic because no runtime
service or public symbol was added.

## Produced exact-class receiver ABI boundary

The implemented
[produced exact-class method-receiver contract](../language/FUNCTIONS_AND_CONTROL_FLOW.md#produced-exact-class-method-receivers)
adds no public C symbol, allocation-header field, object-layout rule, panic
reason, or runtime-owned lifetime operation. The compiler and backend use
ordinary caller-owned temporary storage, the existing compiler-private
receiver convention, and ordinary generated cleanup. External object-bearing
signatures remain unsupported.

The compatibility marker remains `ska_rt_abi_v9`; the public header and
runtime ABI version 9 are unchanged. Runtime tests therefore gain no
receiver-specific harness. Compiler phase, verifier, backend, linker-surface,
and native tests own the implementation evidence. The current runtime
already supplies every service required by the frozen design. Backend surface
tests additionally audit the emitted runtime-call set, unchanged exact-class
layout, public header version, and compatibility marker for a produced-
receiver program; no receiver-named symbol or operation is emitted.

The implemented
[produced-object field-read contract](../language/FUNCTIONS_AND_CONTROL_FLOW.md#produced-object-field-reads)
does not change this boundary. Its hidden root uses compiler-owned exact-class
temporary storage, and its field consumers use existing loads, generated
lifecycle calls, shared retain/release, array allocation/copy operations,
guards, anchors, and panic paths. Result securing and root cleanup are explicit
verified MIR responsibilities rather than runtime lifetime services.

Implementation therefore adds no public C symbol, header field, layout rule,
panic reason, field descriptor, cleanup callback, or compatibility marker.
The runtime ABI remains version 9 and `ska_rt_abi_v9` remains unchanged. The
resolver retains the source form without changing the runtime
boundary. Compiler, verifier, backend, and native tests own its typed and
executable implementation evidence, while runtime surface tests only confirm
that no ABI addition occurred.

Implemented private cell fields likewise use no runtime service. Whole-field
replacement reuses ordinary generated assignment and the existing optional,
shared-owner, and array lifetime protocols. There is no runtime cell wrapper,
borrow state, atomic or synchronization operation, descriptor flag, public
symbol, header change, or ABI-version change.

## Verification

`make runtime-test` explicitly depends on the runtime archive and then builds
seven directly linked C harnesses:

- the contract harness checks the marker, numeric version, and platform
  requirements;
- the successful-allocation harness checks non-null suitably aligned writable
  storage across representative sizes and exact-base deallocation;
- the allocation-failure harness uses child processes to require unsuccessful
  termination for zero, host-unrepresentable sizes when applicable, and
  allocator failure;
- the successful I/O harness uses temporary files and pipes to check exact
  standard handles, close-on-exec read-only open, empty and binary transfers,
  partial progress, EOF, ordinary negative failures, normal close, and
  post-close failure;
- the I/O-defect harness uses child processes to keep invalid selectors,
  modes, handles, and pointer/length pairs on the private hard-failure path;
- the panic harness captures exact stderr for empty, ordinary, embedded-zero,
  and embedded-newline messages; single, nested, replaced, capped, over-cap,
  and cyclic traces; injected reporter-output failure after trace output has
  begun; and invalid reporter input on a silent private hard-failure path; and
- the panic-allocation harness link-wraps heap operations so any allocation
  attempted while rendering a valid trace hard-fails the test process.

[Driver tests](DRIVER_AND_ARTIFACTS.md#verification) prove that a stale
version-8 archive fails the version-9 link guard without replacing an existing
output artifact. Native golden programs exercise public standard-I/O functions
over private intrinsic lowering through the real archive, including checked
ranges, ordinary negative host failures, and exact stdout expectations.

`std::math::powi` is implemented entirely in ordinary source arithmetic/control
flow and adds no runtime export, dependency or version change. It can execute
against a version-9 archive without the additive math object. The driver
compatibility test executes integer power against that archive before verifying
that native math leaves fail linking without replacing the existing output.

The [complete math audit](../../tests/golden/oracles/standard_math/COMPLETE_NUMERICAL_AUDIT.md)
reconciles all 29 primitive math exports with C declarations/definitions, the
exact symbol inventory and source signatures. Current source-level observations
retain the actual strict runtime build configuration alongside compiler/libc
provenance. Numerical qualification changes no ABI version, effect contract or
exception policy, and does not replace the strict C/build/symbol tests.

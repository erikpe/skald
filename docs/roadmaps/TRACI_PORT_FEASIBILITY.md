# Traci in Skald: port feasibility

Status: actionable investigation; no implementation roadmap started.
Assessed: 2026-12-07, against Skald `27383e9c`, Traci `f78b44c`, and
Niflheim `3dcd543` plus their current local working trees.
Next step: port the numeric types and a tiny headless renderer alongside the
existing frontend, using the delivered scalar math library and normal linkage.

The assessment below records the original baseline. The scalar-math gap is now
resolved by the [implemented math library](../language/MATH.md), with independent
numerical qualification and retained performance evidence. Renderer throughput
and the remaining port adaptations still need application-level validation.

## Assessment

**A headless, single-threaded Traci port is feasible with Skald's implemented
language.** It needs library work and a deliberate ownership adaptation, but
does not need new core language features to produce useful rendered images.
Full Java application parity adds separate image-codec, mesh, display, and
concurrency work. Those should not be prerequisites for the proof of concept.

The recommended source split is:

- Reuse Niflheim's handwritten frontend, explicit object registry, evaluator,
  scene-construction model, diagnostics, and golden corpus as design and
  behavioral references.
- Port intersection, ray-interval CSG, camera sampling, shading, and image
  sampling algorithms from Java. These are not implemented by the Niflheim
  scene-construction port.
- Use Skald inline values for numeric aggregates, explicit shared owners for
  polymorphic scene objects, and call-scoped aliases for hot read-only inputs.

The largest immediate missing library is **scalar floating-point math**.
The largest porting hazard is assuming Niflheim class assignment, nullable
references, collection passing, or casts retain their meaning in Skald.
The largest unmeasured risk is render throughput under the current compiler.

## Evidence and scope

The investigation inspected the actual sibling `../traci` repository and
`../niflheim/proj/traci_nif`, rather than treating Niflheim's untracked
`proj/traci_java` mirror as the Java authority. Java currently has local edits
to `scenes/lego/airplane.traci` and `util/Log.java`; this is an assessment of
the inspected sources, not a claim that all sibling checkouts are pristine.
No sibling files were changed.

Source paths below are relative to these roots:

| Label | Root |
| --- | --- |
| Java | `../traci/src/se/ejp/traci/` |
| Java tests | `../traci/test/se/ejp/traci/` |
| Niflheim port | `../niflheim/proj/traci_nif/` |
| Niflheim goldens | `../niflheim/tests/golden/traci/` |

Physical source counts include comments and blank lines; they indicate scope,
not an effort estimate or the proportion that can be mechanically translated.

| Source group | Files | Lines |
| --- | ---: | ---: |
| Java math | 9 | 1,118 |
| Java model, including primitives, CSG, pigments, and mesh | 37 | 3,387 |
| Java render | 6 | 1,131 |
| Java language implementation, excluding generated `TraciLexer`, `TraciParser`, and `TraciTreeWalker` Java files | 39 | 3,148 |
| Niflheim port, all `.nif` modules | 85 | 8,839 |
| Niflheim language implementation within that total | 44 | 6,571 |

The Java grammar files are additional inputs, not included in the Java language
line count. The renderer is substantial: Java math/model/render alone comprise
5,636 lines. Existing Niflheim code reduces frontend design work much more than
it reduces the remaining rendering work.

Current Skald support was checked against the [status matrix](../language/STATUS.md),
focused language documents, standard-library source, golden examples, and
compiler link construction. Two retained [feasibility probes](../../tests/measurements/traci_port/feasibility_27383e9c/README.md)
were compiled with a freshly checked `golden` build and executed. They establish
specific ABI, ownership, collection, and output behaviors; they are not a
renderer benchmark. The sibling Java and Niflheim test suites were inspected,
not rerun, and no existing image-parity claim is made.

## What Traci contains, and what Niflheim actually ports

Java's pipeline is preprocessing, ANTLR lexing/parsing/tree walking, scene
evaluation, optional scene optimization, and tiled rendering. The model supports
box, sphere, plane, cylinder, cone, torus, mesh, union/difference/intersection,
explicit bounding boxes, transformed materials, solid/checker/image pigments,
point/ambient lights, camera and skybox. Rendering adds shadows, diffuse and
specular lighting, reflection, refraction/Fresnel terms, interior attenuation,
grid antialiasing and sampled focal blur. Swing and PNG are output adapters.

Principal Java owners are `render/Ray.java`, `render/Raytrace.java`,
`render/Renderer.java`, `model/Camera.java`, `model/shape/primitive/Primitive.java`,
`math/PolynomSolver.java`, and `model/material/pigment/FileImage.java`.

The Niflheim port goes considerably beyond tokenizing a few examples:

| Area | Inspected Niflheim state | Reuse boundary |
| --- | --- | --- |
| CLI and preprocessing | Includes, macro definitions/conditionals, source locations, phase stops and dump outputs | Adapt `main/Main.nif`, `lang/preprocessor/*`; preserve the supported corpus subset rather than expand to full CPP |
| Lexer, parser and tree walker | Handwritten modules, syntax objects, evaluator nodes and deterministic dumps | Reuse their grammar and error behavior; ANTLR is unnecessary |
| Evaluation | Functions, recursion, globals/locals, loops, branches, dynamic values, object/block application, structured runtime errors | Reuse evaluator semantics and explicit dispatch |
| Scene construction | Primitive and CSG builders, transforms, materials, lights, camera, image/skybox descriptors, explicit copying | Reuse construction semantics, adapting storage and mutation |
| Actual rendering | No `render/` directory; `Shape` has construction methods but no ray-intersection contract | Port algorithms from Java and add a render-facing contract |
| Torus | Radius/transform/material construction exists | Quartic intersections and polynomial solving still need implementation |
| File images and skybox | File names, projection/repeat policy, colors and transforms are recorded | Image decoding and color sampling still need implementation |
| Mesh | Explicitly deferred by `ObjectRegistry._is_deferred_object` | New PLY loading and mesh traversal work |

`main/Main.nif::run_with_details` ends after interpretation/scene dumping.
Successful execution of this entry point does not mean an image was rendered.
Likewise, `UserFunction.invoke` contains an unimplemented fallback, but ordinary
user calls are handled by `Interpreter.invoke_user_function`; that fallback
does not establish that recursive functions are missing.

There are **18 golden specification files with 114 named run cases**. Coverage
includes preprocessing and malformed directives, lexing, parsing, tree walking,
value copying, contexts/functions, builtins, registry validation, entity
application, arithmetic/transforms, scene dumps, main-pipeline errors and corpus
evaluation. The corpus includes Fibonacci, nested functions, a controlled Lego
scene and the full Lego airplane scene. The airplane expected observation is
a scene summary (`root_shapes=1`, two point lights, ambient light, camera and
skybox), not an image or exhaustive proof that every scene field matches Java.

Niflheim's older `docs/TRACI_PORT_FEASIBILITY_ANALYSIS.md` and subsequent frontend
and scene-construction plans explain the history. Some prerequisites in those
documents landed in Niflheim (`std.math`, file writes, RNG); that does not make
them available in Skald.

## Required capabilities and current gaps

This matrix separates features needed by the application from features needed
only for a literal translation. Proposed APIs below are recommendations, not
claims about the installed library.

| Capability | Current Skald support / gap | Practical port strategy |
| --- | --- | --- |
| Binary64 arithmetic, comparisons, casts and bit access | Implemented `f64`, explicit casts and `std::f64` bit conversions; no implicit promotion | Translate `double` to `f64`; make mixed integer arithmetic explicit |
| Scalar math | No installed `std::math`; `std::f64` supplies bit conversion and boxing, not transcendental functions | Add a small math library over libm/runtime wrappers; existing scalar extern ABI suffices |
| Vectors, colors, matrices and transforms | Inline exact class values, methods, constructors, results and operator protocols work | Keep small aggregates inline; use `ref` for read-only arguments |
| Heterogeneous shapes, pigments, values and AST nodes | Interfaces, inheritance, shared polymorphic owners, `is` and checked casts work | Use `shared Shape`, `shared Pigment`, `shared TraciValue` or appropriately typed node interfaces |
| Null and recursive graphs | No implicit nullable object references or recursive inline containment; explicit optionals/shared ownership work | Use `T?`, `(shared T)?` and shared edges; design the graph to avoid strong cycles |
| Growable sequences, lookup and sorting | `Vec<T>`, `Map<K,V>` and sorting work | Replace erased `Vec`/`Map` and boxed `Obj` plumbing with exact element types |
| Strings and numeric conversions | Byte strings, builders, slicing, integer/f64 parsing and formatting work | Use these for lexing and diagnostics; Unicode is unnecessary for the existing ASCII scene grammar |
| File input | Whole-file reads work; errors panic | Sufficient for valid scenes at known paths; recoverable open/read is needed to preserve include-search and missing-file diagnostics |
| File output | Exact stdout/stderr writes work; no public arbitrary file-write API | Emit PPM to stdout and redirect in the shell; add whole-file output for native `-o` and phase dumps |
| Seeded randomness | No installed random module | Port Niflheim's small Java-compatible generator into the application first |
| Exceptions and nonlocal returns | Exceptions are absent; panic does not unwind or allow recovery | Reuse Niflheim `ValueResult`/`ExecResult`/`RuntimeError` records and explicit propagation |
| Enums and sum types | No dedicated enum/tagged-union syntax in the implemented grammar | Use named integer tags, interfaces, optionals and result records; exhaustive variants would improve maintenance |
| Abstract classes, reflection and method overloads | Abstract members, reflection and general method/function overloading are absent; initializer overloads work | Use interfaces and composition, explicit constructor registry, and names such as `mul_scalar`/`mul_color` |
| Nested Traci functions | Host closures/nested function declarations are not required to interpret them | Keep functions as AST/data plus explicit function scopes, as Niflheim does |
| Weak references/interning | Weak owners and general dynamic cloning are absent | Omit weak interning; implement polymorphic `copy_shape()` explicitly |
| Threads and synchronization | No supported threading/atomic sharing contract | Render one thread initially; parallel parity needs a separate runtime/language design |
| PNG/JPEG, PLY and GUI | No equivalent standard libraries | PPM first; codecs/mesh/display are later application or native-library boundaries |

The existing [interoperation contract](../language/MODULES_AND_INTEROP.md#external-function-declarations)
accepts by-value primitive arguments/results. Strings, arrays, aliases, shared
owners and function callbacks cannot cross it. This is enough for scalar math,
but importing a C image library or GUI directly is not a one-line extern change.

## Math library: the highest-value addition

The [frozen standard math design](../archive/STANDARD_MATH_DESIGN_PROPOSAL.md) owns the
accepted general-purpose library direction. The inventory below records Traci's
requirements; it does not define or limit that library's API or semantics.

The complete `Math.*` symbol inventory in the Java sources is `PI`, `abs`,
`acos`, `cos`, `exp`, `floor`, `log`, `max`, `min`, `pow`, `round`, `sin`, `sqrt`
and `tan`. A useful library should make its numerical contract explicit rather
than merely re-export host names.

| Surface | Traci consumer / priority |
| --- | --- |
| `sqrt`, `abs`, `min`, `max` | Normalization, basic intersections and shading; first renderer |
| `sin`, `cos`, `tan`, pi constant | Rotations, camera field of view and focal sampling; first general camera/scene |
| `pow` | Specular highlights and cubic/quartic solving; needed for Java-like shading and torus |
| `log`, `exp` | Colored interior attenuation; needed for transparent material parity |
| `acos` | Cubic solver and cylindrical projection; needed for torus and cylindrical image textures |
| `floor`, rounding with a documented tie rule | Checker pigment, texture wrapping and interpolation |
| `is_nan`, `is_finite`, infinity helpers | Useful for validating numeric inputs, roots and pixel conversion; not new primitives |
| Later `atan2`, `cbrt`, `hypot`, `ceil`, `trunc` | Useful general-library extensions; not all are required by the inspected Java implementation |

Keep `Vec3`, `Color`, matrices and polynomial solvers in the Traci project
initially. A general linear-algebra library is not a prerequisite for scalar
`std::math`, and its design would otherwise expand the first task considerably.

### Existing ABI works; link support is missing

The retained math probe declares nine ordinary scalar externs: `sqrt`, `sin`,
`cos`, `tan`, `acos`, `pow`, `exp`, `log` and `floor`. It emits assembly with the
current compiler. The normal executable link fails with undefined references
to all nine functions. Manually linking the emitted assembly with the runtime
archive and `-lm` succeeds and produces the expected nine numeric results.

The current driver constructs `cc -x assembler - -x none <runtime.a> -o ...`;
it does not add `-lm` or expose arbitrary link-input flags. `CC` is one executable
path, not a shell command accepting embedded flags. Options for a real library:

- Add target-owned math linkage and ordinary public wrappers, optionally over
  prefixed runtime symbols to keep source names independent of C symbols.
- Alternatively, establish a supported library/link-input mechanism. This
  helps later native adapters too, but is a larger design than math alone.
- For an initial application spike, emit assembly and link explicitly as the
  probe does. That is already usable and needs no new language feature.

Adding libm-backed wrappers to a static runtime archive alone is insufficient:
their external libm references still need resolution at final link time.
An optional direct square-root lowering could later reduce call overhead;
it is not needed to make the library work.

### Compatibility and numerical tests

Preserve NaNs, signed zero, infinities and domain behavior intentionally. For
example, a comparison-only `abs` can leave negative zero negative, and C
`fmin`/`fmax` behavior cannot simply be assumed to match Java `Math.min/max`
for NaNs and signed zero. Bit operations already permit classification and
small exact helpers without new syntax.

There is a concrete discrepancy in the predecessor port: Niflheim's
`runtime/src/math.c::rt_math_round` calls C `round`, and its checker pigment
uses that wrapper. A local host probe observed Java `Math.round(-0.5) == 0`,
whereas libm `round(-0.5) == -1.0`. Java's result is an integer; libm's is a
floating result. Preserve Java's tie rule at the Traci compatibility layer,
including negative coordinates, rather than silently copying this discrepancy.

Also audit Java floating-to-integer conversions: Java converts NaN to zero and
saturates infinities/out-of-range values; Skald's checked conversion panics.
Clamp and validate pixels/indices explicitly. A Java-compatible conversion
helper belongs in the application if exact exceptional-value behavior is needed.
Java signed integer division/remainder and Skald floor division/remainder also
differ for negative inputs; review translated algorithms rather than replacing
operators mechanically.

Traci's `for (i in a .. b)` is inclusive and uses floating-point counters in
both inspected evaluators. Skald's native `..` ranges are half-open and do not
provide that dynamic-number loop contract. Preserve the evaluator's explicit
`while counter <= end` and `counter = counter + 1.0` implementation; translating
the spelling into a native range would change scene construction.

Test ordinary function values, domains, zeros, nonfinite results, negative
halfway rounding and conversion boundaries. For vector/transform/root tests,
compare using an explicit absolute-plus-relative tolerance. Exact `assert_eq_f64`
alone is insufficient for most numerical parity tests. Different libm results
can move a nearly tangent root across a tolerance or a final channel across an
integer boundary; full images should not initially require byte identity with
HotSpot.

## Ownership and representation decisions

### Numeric values should stay inline

Java `Vector` and `Color` return new immutable objects from arithmetic. Skald
can express the same operations as inline class results, avoiding an explicit
shared allocation for each temporary. The probe verifies an operator-producing
`Vec3` and its inline containment in a shape. This resolves the *language*
gap described as a future value-aggregate requirement in Niflheim's old report.
It does not prove that copies, call frames or generated arithmetic are cheap.

A matrix needs more care: the Niflheim `Matrix` in `math/Transformation.nif`
contains `double[]`. Skald owning arrays copy their backing on named copies;
the word "inline" in `T[]` does not mean a fixed-size inline array embedded in
the object. For a fixed 4×4 matrix, sixteen scalar fields are a practical first
representation. An immutable shared array is another tradeoff, with allocation,
retains and checked indexing. Do not copy entire matrix arrays for every ray
transform merely to preserve a Java class shape.

See [arrays](../language/ARRAYS.md), [class lifecycle](../language/CLASSES_AND_LIFECYCLE.md)
and [aliases](../language/ALIASES_AND_OWNERSHIP.md) for the actual contracts.

### Prototype reads must explicitly clone mutable scene objects

Java `Context.getValue` calls `TraciValue.clone`. Mutable shapes, bounding
boxes, lights and cameras are cloned; immutable math/material values may be
reused. Niflheim expresses this through `ReadableValue.copy_for_read` and
`Shape.copy_shape`; CSG copying recursively copies its children.

Retain this observable behavior. A `shared Shape` copy only retains an owner
of the same allocation. It does not duplicate the shape, and
`new Base(copy source)` copies the named exact base class rather than magically
preserving an unknown derived class. Implement `copy_shape() -> shared Shape`
on each shape, with recursive CSG copying and deliberate immutable material
sharing. Apply it on Traci variable reads where the original semantics clone.
The retained probe verifies independent prototype/clone mutation and also
verifies that copying a `Vec<shared Shape>` retains the same child objects.

Do not blindly remove weak caches while keeping identity-sensitive code.
Java `Raytrace` and `Interior` compare against the interned `Interior.OPAQUE`
sentinel. Replace that test with an explicit opacity property or stable semantic
tag before dropping interning. Ordinary value equality and primitive floating
equality also differ from Java's boxed-Double equality at NaNs and signed zero;
choose the intended equality/hash rule if retaining material deduplication.

### Contexts and collections need intentional sharing

Niflheim contexts share global/local maps between entity blocks; new function
calls get fresh locals while retaining globals. Passing Skald maps/vectors by
value would copy owning container storage and can change those semantics.
Use a shared state class for shared environment maps, fresh owned state for
function locals, and `ref`/`mut ref` where access is bounded by a call.
`Map<Str, shared TraciValue>` and `Vec<shared Shape>` are already expressible.

Use a small interface hierarchy for interpreter values, keeping boxed dynamic
evaluation in scene loading. Render code should consume typed scene objects,
not repeatedly unbox numbers from `Obj`. Null becomes explicit absence,
including absent errors/results, optional camera/skybox, no hit and optional
precomputed normals. A `RaySample` class replaces Java's `Pair<Vector,Vector>`.

Audit ownership edges before copying the AST/context design. Parent/back links
or functions capturing owning contexts can create reference-count cycles;
strong cycles leak and weak ownership is unavailable. An acyclic AST plus
explicit scope stacks or integer IDs avoids requiring a garbage collector.
Traci recursion and nested function definitions can be evaluated as data and do
not require Skald closures.

### Ray intervals are the performance-sensitive allocation boundary

Java `Ray` stores ordered `Point` events with ENTER/LEAVE/INTERSECT tags,
primitive identity and an optional normal. CSG merges these streams; difference
inverts events. Keep those tie, ordering, normal and primitive-provenance rules,
including the positive-distance threshold used by `Ray.first()`.

Preserve transform composition order, inverse-transformed ray directions and
inverse-transpose normal handling. In particular, normalizing a transformed
ray direction without adjusting distances can break nonuniformly scaled shapes
and cross-shape CSG ordering. Exercise those cases before relying on a correct
looking sphere image.

An inline `Hit` plus `Vec<Hit>` is a straightforward correct first form. It can
still allocate and copy heavily for every primary, shadow, reflected and
refracted ray. Pass buffers by alias, preallocate capacity, reuse scratch with
recursion-depth separation, and retain scene-owned primitive IDs where that
avoids per-event shared-owner traffic. A flat render scene with indexed nodes
is a later alternative if measurements justify the larger rewrite.

Skald lacks local stored borrows and borrowed collection element getters;
`Vec<T>[i]` returns a value. Direct built-in array element aliases and small
helper calls can avoid some copies, while shared elements preserve identity.
Borrowed collection access would help this workload, but its lifetime contract
should not block a working renderer. Prefer immutable render-facing traversal
methods and keep builder mutation methods explicitly `mut`.

## I/O, images and application parity

**First image:** write binary P6 PPM to stdout, send all progress/diagnostics to
stderr, and redirect stdout to a file. Existing `Str` I/O is byte-preserving,
including NUL and non-UTF-8 bytes. The probe emitted and checked a one-pixel
red P6 image exactly. Batch rows/tiles rather than make a host write per channel.
The current `Str.from_bytes`/write path copies, so avoid rebuilding a whole
image string for every row. No general native buffer bridge is needed for this
milestone.

**Practical CLI:** add whole-file byte output and recoverable file operations.
The former restores `-o` and intermediate dumps. The latter matters even before
fancy error handling: an include search must try candidate paths without the
first missing file terminating the process. Niflheim's structured preprocessor
error goldens cannot be faithfully reproduced with only Skald's all-or-panic
`read_file`. A port may temporarily restrict valid include locations, but should
state that reduced contract. A path-joining helper is useful; filesystem
enumeration is unnecessary for the inspected include mechanism.

**Image parity:** Java `FileImage` uses `ImageIO`, wrapping/projection, nearest
and bilinear interpolation; skybox samples six images. The airplane references
`images/wood.jpg` and six `images/stormydays/*.jpg` files. PNG *output* alone
therefore does not restore airplane parity: JPEG decoding or preconverted
assets are also needed. Converting assets offline to a simple documented RGB
format is a useful proof-of-concept workaround; preserving original scene asset
paths needs a codec adapter or decoder implementation. Verify whether paths
resolve relative to the invocation directory or source file before changing
them.

A pure Skald PPM reader/writer is small. PNG encoding and JPEG decoding are
separate, larger pieces of work. Either use external conversion around the
program or design a native codec adapter with explicit data transfer. The
proposed shared-array bridge in the [Doom feasibility assessment](DOOM_PORT_FEASIBILITY.md)
could also serve codecs/display, but remains a proposal. Scalar opaque handles
and per-pixel getters are possible with today's ABI; their call and ownership
costs make them a fallback rather than a desirable bulk interface.

**Mesh:** port `MeshReader`, its PLY data conversion, triangulation and BSP
construction/traversal separately. Offline conversion of known PLY assets to
a documented simpler format can postpone broad PLY compatibility. The existing
mesh-reader Java tests and Niflheim PLY fixtures are reusable data, not evidence
that Niflheim already renders meshes.

**Parallel rendering/display:** keep the deterministic tile layout even while
executing tiles serially. Java uses `Random(0)` to generate a seed per tile, then
a separate random source inside each tile. Preserving focal-blur parity needs
the same seed derivation, draw order and Java-compatible `nextLong`, as well as
the `next_double`/bounded-int operations already present in Niflheim's
`util/Random.nif`. A generic deterministic generator with different bits changes
the scene. Do not call Skald code on foreign worker threads without an explicit
contract for callbacks, reference counts, shared mutation, startup and cleanup.
A native preview is a separate adapter after headless rendering works.

## Changes that would help, ranked

These are candidates for separate work, not an instruction to start all of them.

| Priority | Candidate | Why it matters / workaround |
| --- | --- | --- |
| First | Scalar `std::math` and target/link support | Removes the main recurring numerical gap; explicit assembly-plus-libm linking works for a spike |
| Early | Recoverable whole-file input and whole-file byte output | Preserves include search/diagnostics and normal output filenames; valid-only input plus stdout redirection is sufficient initially |
| Early | Application Java-compatible RNG and approximate assertion helpers | Enables scene and numerical parity; both can be ordinary Skald source |
| After first image | Byte-buffer I/O with fewer copies and native bulk-buffer interop | Helps output and later codecs/display; row-sized byte strings work today |
| After profiling | Borrowed collection access, reusable scratch patterns, small aggregate copy/call improvements | Targets interval buffers, matrix access and hot vector calls; aliases, shared objects and IDs offer current workarounds |
| After profiling | Inlining, scalar promotion, bounds-check reduction and storage reuse | Likely useful for numeric methods and traversal; select from the existing [optimization catalog](OPTIMIZATION_CANDIDATE_CATALOG.md) using renderer measurements |
| Helpful language design | Exhaustive enums/sum types and reusable result abstraction | Simplifies AST/value/return/error dispatch; interfaces/tags/result records are sufficient |
| Later parity | Codec adapter, mesh import, monotonic timing/progress, display services | Useful application services; not a new floating-point or OO type-system requirement |
| Later parity | Threads and synchronization | Restores Java's parallel throughput; needs a separate design, not just a thread-spawn extern |
| Low priority for this port | General method overloading, reflection, weak caches, host exceptions, closures, SIMD | Each is avoidable for the first implementation; some may be broadly valuable independently |

Inline numeric values, operator overloading, generic collections, optional shared
owners, dynamic dispatch, binary64 text conversion, process arguments and sorting
are already implemented. They should not be proposed as prerequisites anew.
Neither i32/f32 nor a general unsafe pointer facility is required for the initial
renderer. Java RNG's narrower arithmetic can be reproduced with masks and
explicit conversions using existing primitives.

## Suggested port sequence and decision gates

This is a feasibility sequence, not a committed PR-sized roadmap. Once scope is
selected, use an implementation roadmap to split the larger stages by owner.

| Stage | Deliverable | Evidence required to proceed |
| --- | --- | --- |
| 1. Numerical foundation | Small math surface/link policy; inline vectors/colors/matrices/transforms; parity RNG | Scalar edge cases, Java math/transformation fixtures and known RNG sequences; no image library dependency |
| 2. First rendered image | Hardcoded scene, camera, sphere and plane, ambient/point lighting; serial PPM output | Small finite pixel buffer, selected ray/hit observations and a reference image within defined tolerances |
| 3. Scene frontend | Adapt Niflheim preprocessing, parser/tree walker, evaluator, registry, typed builders and errors | Migrate the 114-run corpus by category, retaining source locations and clone-on-read semantics; compare meaningful scene fields |
| 4. Core Traci renderer | Box/cylinder/cone, ray events, CSG, bounding boxes, transformed pigments/materials, checker, specular/reflection/refraction/attenuation and grid AA | Port Java ray union/intersection/difference and polynomial tests; render controlled scenes exercising each feature |
| 5. Lego/extended parity | Torus, image sampling/JPEG assets, skybox, deterministic focal blur and the selected airplane configuration | Quartic root residuals, event ordering, asset samples and small airplane renders; full-scene timing/RSS before larger renders |
| 6. Optional application parity | PLY/mesh, PNG CLI, native preview and eventually parallel workers | Separate acceptance corpus and measurements for each; no assumption that these must land together |

Stages 2 and 3 can advance independently after the numeric/model boundaries are
agreed. Stage 2 deliberately proves rendering before committing to the complete
frontend translation. Stage 3 should borrow Niflheim's existing semantics rather
than design another parser from scratch. The airplane can be a frontend
acceptance fixture before it is a renderer acceptance fixture. `FAST_LEGO` or
an edited asset-free scene can be a useful intermediate test, but it does not
establish unmodified-airplane parity.

The most useful regression sources are Java `math/*Test.java`,
`render/Ray{Union,Intersection,Difference}Test.java`, `render/RayTest.java`,
interpreter/object tests, and mesh-reader fixtures, together with all Niflheim
golden categories above. Convert expectations into Skald golden conventions;
do not copy Niflheim YAML specs or paths unchanged. Scene count summaries need
supplementing with transforms, material parameters, bounds and representative
intersection/shading observations.

Measure frontend compile time, generated code size, render time, peak RSS,
allocations/copies in numeric and interval paths, shared-owner traffic, and stack
usage at controlled recursion depths. Keep image size, tile dimensions, AA,
focal samples, depth, seed, assets and feature selection fixed. Compare Skald
against Java on the same scenes with Java warmup accounted for; compare pixels
before drawing performance conclusions. Avoid a speed forecast until this
evidence exists. Existing backend optimization investigations do not establish
raytracer throughput.

The first decision is therefore whether to accept the bounded headless scope
and settle the math/I/O contracts. A useful Traci proof of concept can proceed
without waiting for new core syntax, general native interop, or concurrency.

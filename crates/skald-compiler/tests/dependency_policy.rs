//! Maintained exact dependency and supported-toolchain contracts.

const COMPILER_MANIFEST: &str = include_str!("../Cargo.toml");
const COMPILER_NOTICE: &str = include_str!("../THIRD_PARTY.md");
const WORKSPACE_MANIFEST: &str = include_str!("../../../Cargo.toml");

#[test]
fn allocator_dependency_is_exact_and_licensed() {
    assert!(COMPILER_MANIFEST
        .contains("regalloc2 = { version = \"=0.15.2\", features = [\"checker\"] }"));
    assert!(COMPILER_NOTICE.contains("Package release: `0.15.2`"));
    assert!(COMPILER_NOTICE.contains("https://crates.io/crates/regalloc2/0.15.2"));
    assert!(COMPILER_NOTICE.contains("License: Apache-2.0 WITH LLVM-exception"));
}

#[test]
fn workspace_declares_the_allocator_compatible_toolchain_floor() {
    assert!(WORKSPACE_MANIFEST.contains("rust-version = \"1.85.0\""));
}

const NATIVE_ORCHESTRATION: &str =
    include_str!("../src/backend/x86_64_sysv/native/pipeline/orchestrate.rs");
const REPOSITORY_MAKEFILE: &str = include_str!("../../../Makefile");
const ALLOCATION_FACADE: &str = include_str!("../src/backend/allocation/mod.rs");
const PLACEMENT_FACADE: &str = include_str!("../src/backend/placement/mod.rs");
const NATIVE_PLACEMENT: &str = include_str!("../src/backend/x86_64_sysv/native/placement.rs");

#[test]
fn production_native_pipeline_has_one_checked_allocation_producer() {
    assert!(NATIVE_ORCHESTRATION.contains("produce_native_allocation("));
    assert!(NATIVE_ORCHESTRATION.contains("check_native_allocation(allocation)"));
    for obsolete in [
        "NativePlacementPolicy",
        "place_native_baseline",
        "compile_native_pipeline_allocation_pilot",
    ] {
        assert!(
            !NATIVE_ORCHESTRATION.contains(obsolete),
            "obsolete production selector remains: {obsolete}"
        );
    }
    assert!(!COMPILER_MANIFEST.contains("register-allocation-pilot"));
    assert!(!REPOSITORY_MAKEFILE.contains("register-allocation-pilot"));
    for (owner, source) in [
        ("allocation facade", ALLOCATION_FACADE),
        ("placement facade", PLACEMENT_FACADE),
        ("native placement", NATIVE_PLACEMENT),
    ] {
        for obsolete in ["pilot", "Pilot", "place_baseline", "produce_baseline"] {
            assert!(
                !source.contains(obsolete),
                "obsolete allocation transition artifact remains in {owner}: {obsolete}"
            );
        }
    }
}

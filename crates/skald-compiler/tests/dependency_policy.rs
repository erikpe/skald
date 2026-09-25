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

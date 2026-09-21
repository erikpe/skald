use crate::{
    backend::Target, driver::pipeline::compile_source_to_assembly_with_candidate_backend,
    test_support::run_native_assembly,
};

#[test]
fn function_values_compile_through_the_public_driver() {
    let artifact = compile_source_to_assembly_with_candidate_backend(
        "function-values.ska",
        concat!(
            "fn identity(value: i64) -> i64 { return value; }\n",
            "fn main() -> i64 { var callback: fn(i64) -> i64 = identity; return callback(42); }\n",
        ),
        Target::X86_64SysV,
    )
    .expect("function-value source must compile through native realization");

    assert!(artifact.report.diagnostics.is_empty());
    assert_eq!(run_native_assembly(&artifact.assembly).code(), Some(42));
}

#[test]
fn composes_the_complete_frontend_and_backend_pipeline() {
    let artifact = compile_source_to_assembly_with_candidate_backend(
        "complete.ska",
        "fn double(x: i64) -> i64 { return x * 2; }\n\
         fn main() -> i64 { return double(21); }",
        Target::X86_64SysV,
    )
    .unwrap();

    assert!(artifact.report.diagnostics.is_empty());
    assert_eq!(run_native_assembly(&artifact.assembly).code(), Some(42));
}

#[test]
fn typed_alias_syntax_reaches_the_backend_pipeline() {
    let artifact = compile_source_to_assembly_with_candidate_backend(
        "alias-syntax.ska",
        concat!(
            "class Dog { init() {} }\n",
            "fn inspect(ref dog: Dog) -> unit {}\n",
            "fn main() -> i64 { var dog: Dog = Dog(); inspect(dog); return 0; }\n",
        ),
        Target::X86_64SysV,
    )
    .unwrap();

    assert!(artifact.report.diagnostics.is_empty());
    assert_eq!(run_native_assembly(&artifact.assembly).code(), Some(0));
}

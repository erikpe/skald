use std::{ffi::OsStr, process::Command};

use super::*;

#[cfg(unix)]
mod process;

#[test]
fn standard_library_installation_is_explicitly_injectable() {
    let toolchain =
        Toolchain::new("cc", "runtime.a").with_standard_library_root("/test/install/std");

    assert_eq!(
        toolchain.standard_library_root(),
        Path::new("/test/install/std")
    );
}

#[test]
fn injected_executor_preserves_toolchain_command_and_atomic_publication() {
    let directory = TemporaryDirectory::new("driver-injected-toolchain").unwrap();
    let runtime = directory.join("runtime.a");
    let output = directory.join("program");
    fs::write(&runtime, "runtime").unwrap();

    Toolchain::new("test-cc", &runtime)
        .link_assembly_with("assembly\n", &output, |invocation| {
            assert_eq!(invocation.program(), OsStr::new("test-cc"));
            assert_eq!(invocation.stdin(), b"assembly\n");
            assert_eq!(
                invocation.arguments()[..6],
                [
                    "-x",
                    "assembler",
                    "-",
                    "-x",
                    "none",
                    runtime.to_str().unwrap(),
                ]
            );
            assert_eq!(invocation.arguments()[6], "-lm");
            assert_eq!(invocation.arguments()[7], "-o");
            fs::write(&invocation.arguments()[8], "linked executable").unwrap();
            Ok(LinkObservation::new(Some(0), Vec::new(), Vec::new()))
        })
        .unwrap();

    assert_eq!(fs::read_to_string(&output).unwrap(), "linked executable");
    assert!(temporary_artifacts(directory.path()).is_empty());
}

#[test]
fn linker_failure_is_a_driver_error_not_a_panic() {
    let directory = TemporaryDirectory::new("driver-toolchain-failure").unwrap();
    let input = directory.join("valid.ska");
    let output = directory.join("valid");
    fs::write(&input, "fn main() -> i64 { return 0; }").unwrap();
    fs::write(&output, "previous executable").unwrap();
    let runtime_placeholder = directory.join("runtime.a");
    fs::write(&runtime_placeholder, "placeholder").unwrap();
    let args = [
        OsString::from("skac"),
        input.into_os_string(),
        OsString::from("-o"),
        output.clone().into_os_string(),
    ];
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let status = run_cli_with_context(
        args,
        &mut stdout,
        &mut stderr,
        &Toolchain::new("false", runtime_placeholder),
    )
    .unwrap();

    assert_eq!(status, EXIT_COMPILE_ERROR);
    assert!(stdout.is_empty());
    assert_eq!(
        String::from_utf8(stderr).unwrap(),
        "skac: toolchain `false` failed with exit status 1\n"
    );
    assert_eq!(fs::read_to_string(output).unwrap(), "previous executable");
    assert!(temporary_artifacts(directory.path()).is_empty());
}

#[test]
fn unresolved_source_external_is_reported_as_a_toolchain_failure() {
    let directory = TemporaryDirectory::new("driver-unresolved-external").unwrap();
    let input = directory.join("unresolved.ska");
    let output = directory.join("unresolved");
    fs::write(
        &input,
        concat!(
            "extern fn definitely_missing_skald_test_symbol() -> unit;\n",
            "fn main() -> i64 { definitely_missing_skald_test_symbol(); return 0; }\n",
        ),
    )
    .unwrap();
    let empty_archive = directory.join("empty-runtime.a");
    fs::write(&empty_archive, b"!<arch>\n").unwrap();
    let args = [
        OsString::from("skac"),
        input.into_os_string(),
        OsString::from("-o"),
        output.clone().into_os_string(),
    ];
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let status = run_cli_with_context(
        args,
        &mut stdout,
        &mut stderr,
        &Toolchain::new("cc", empty_archive),
    )
    .unwrap();

    assert_eq!(status, EXIT_COMPILE_ERROR);
    assert!(stdout.is_empty());
    assert!(String::from_utf8(stderr)
        .unwrap()
        .contains("skac: toolchain `cc` failed with exit status"));
    assert!(!output.exists());
}

#[test]
fn runtime_version_8_archive_is_a_toolchain_failure() {
    let directory = TemporaryDirectory::new("driver-runtime-abi-mismatch").unwrap();
    let output = directory.join("program");
    fs::write(&output, "previous executable").unwrap();
    let incompatible_archive = directory.join("libskald_runtime.a");
    let stale_source = directory.join("runtime_v8.c");
    let stale_object = directory.join("runtime_v8.o");
    fs::write(&stale_source, "void ska_rt_abi_v8(void) {}\n").unwrap();
    assert!(Command::new("cc")
        .args(["-std=c11", "-c"])
        .arg(&stale_source)
        .arg("-o")
        .arg(&stale_object)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("ar")
        .arg("rcs")
        .arg(&incompatible_archive)
        .arg(&stale_object)
        .status()
        .unwrap()
        .success());
    let assembly = compile_source_to_assembly(
        "compatible-source.ska",
        "fn main() -> i64 { return 0; }",
        Target::X86_64SysV,
    )
    .unwrap()
    .assembly;

    let error = Toolchain::new("cc", incompatible_archive)
        .link_assembly(&assembly, &output)
        .unwrap_err();

    let ToolchainError::Failed {
        tool,
        exit_code,
        details,
    } = error
    else {
        panic!("expected a structured linker failure, got {error:?}");
    };
    assert_eq!(tool, OsString::from("cc"));
    assert!(exit_code.is_some());
    assert!(
        details.contains("ska_rt_abi_v9"),
        "linker did not identify the missing ABI marker: {details}"
    );
    assert_eq!(fs::read_to_string(output).unwrap(), "previous executable");
    assert!(temporary_artifacts(directory.path()).is_empty());
}

#[test]
fn missing_runtime_is_reported_before_spawning_the_toolchain() {
    let toolchain = Toolchain::new("does-not-exist", "does-not-exist.a");
    let error = toolchain
        .link_assembly("", Path::new("unused-output"))
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "Skald runtime archive is unavailable; run `make runtime` or set SKALD_RUNTIME_ARCHIVE"
    );
}

#[test]
fn subprocess_failure_includes_the_tool_and_status() {
    let runtime_placeholder = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let toolchain = Toolchain::new("false", runtime_placeholder);
    let error = toolchain
        .link_assembly("", Path::new("unused-output"))
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "toolchain `false` failed with exit status 1"
    );
}

#[test]
fn subprocess_failure_precedes_an_early_closed_stdin_pipe() {
    let directory = TemporaryDirectory::new("driver-closed-toolchain-stdin").unwrap();
    let runtime_placeholder = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let toolchain = Toolchain::new("false", runtime_placeholder);
    let assembly = "x".repeat(1024 * 1024);
    for _ in 0..16 {
        let error = toolchain
            .link_assembly(&assembly, &directory.join("output"))
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "toolchain `false` failed with exit status 1"
        );
    }
    assert!(temporary_artifacts(directory.path()).is_empty());
}

#[test]
fn process_start_failure_is_structured() {
    let runtime_placeholder = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let toolchain = Toolchain::new("skald-test-tool-that-does-not-exist", runtime_placeholder);
    let error = toolchain
        .link_assembly("", Path::new("unused-output"))
        .unwrap_err();

    assert!(error
        .to_string()
        .starts_with("could not start toolchain `skald-test-tool-that-does-not-exist`:"));
}

#[test]
fn pre_math_version_9_archive_accepts_old_code_and_rejects_missing_math_without_replacing_output() {
    let directory = TemporaryDirectory::new("driver-pre-math-runtime").unwrap();
    let runtime = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime");
    let archive = directory.join("runtime_v9.a");
    // These are the three unchanged pre-math owners. Exclude the additive
    // math object while retaining the actual version-9 ABI and trace state.
    let mut objects = Vec::new();
    for name in ["skald_runtime", "panic", "io"] {
        let object = directory.join(format!("{name}.o"));
        assert!(Command::new("cc")
            .args(["-std=c11", "-O2", "-I"])
            .arg(runtime.join("include"))
            .arg("-c")
            .arg(runtime.join(format!("src/{name}.c")))
            .arg("-o")
            .arg(&object)
            .status()
            .unwrap()
            .success());
        objects.push(object);
    }
    assert!(Command::new("ar")
        .arg("rcs")
        .arg(&archive)
        .args(&objects)
        .status()
        .unwrap()
        .success());
    let toolchain = Toolchain::new("cc", archive);
    let source = directory.join("app.ska");
    let output = directory.join("app");
    // Source-only integer power must also work without any math runtime object.
    fs::write(
        &source,
        r#"
        import std::math as m;
        import std::f64 as f;
        fn main() -> i64 {
            if (f::to_bits(m::powi(-1.0, -9223372036854775808)) != f::to_bits(1.0)) {
                return 1;
            }
            if (f::to_bits(m::powi(2.0, -3)) != f::to_bits(0.125)) { return 2; }
            return 0;
        }
    "#,
    )
    .unwrap();
    let invoke = || {
        let args = [
            OsString::from("skac"),
            source.as_os_str().to_owned(),
            OsString::from("-o"),
            output.as_os_str().to_owned(),
        ];
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let status = run_cli_with_context(args, &mut stdout, &mut stderr, &toolchain).unwrap();
        (status, stdout, stderr)
    };
    assert_eq!(invoke().0, 0);
    assert!(Command::new(&output).status().unwrap().success());
    let previous = fs::read(&output).unwrap();
    let cases = [
        ("sin", "0.0", "0u"),
        ("cos", "0.0", "0x3ff0000000000000u"),
        ("tan", "0.0", "0u"),
        ("asin", "0.0", "0u"),
        ("acos", "1.0", "0u"),
        ("atan", "0.0", "0u"),
        ("sinh", "0.0", "0u"),
        ("erf", "0.0", "0u"),
        ("erfc", "0.0", "0x3ff0000000000000u"),
        ("cosh", "0.0", "0x3ff0000000000000u"),
        ("tanh", "0.0", "0u"),
        ("asinh", "0.0", "0u"),
        ("acosh", "1.0", "0u"),
        ("atanh", "0.0", "0u"),
        ("atan2", "0.0, 1.0", "0u"),
        ("cbrt", "8.0", "0x4000000000000000u"),
        ("hypot", "3.0, 4.0", "0x4014000000000000u"),
        ("pow", "2.0, 3.0", "0x4020000000000000u"),
        ("exp", "0.0", "0x3ff0000000000000u"),
        ("exp2", "0.0", "0x3ff0000000000000u"),
        ("exp_m1", "0.0", "0u"),
        ("ln", "1.0", "0u"),
        ("log2", "1.0", "0u"),
        ("log10", "1.0", "0u"),
        ("ln_1p", "0.0", "0u"),
        ("scale_pow2", "1.5, 3", "0x4028000000000000u"),
        ("fma", "2.0, 3.0, 4.0", "0x4024000000000000u"),
        ("rem_trunc", "7.0, 3.0", "0x3ff0000000000000u"),
        ("remainder_nearest", "7.0, 4.0", "0xbff0000000000000u"),
    ];
    // Compile one program using every additive adapter. This keeps coverage
    // independent of the growing library's number of compiler invocations.
    let mut program = String::from("import std::math; import std::f64; fn main()->i64 {\n");
    for (name, arguments, expected) in cases {
        program.push_str(&format!(
            "if (std::f64::to_bits(std::math::{name}({arguments})) != {expected}) {{ return 1; }}\n"
        ));
    }
    program.push_str("return 0; }\n");
    fs::write(&source, program).unwrap();
    let (status, stdout, stderr) = invoke();
    assert_eq!(status, EXIT_COMPILE_ERROR);
    assert!(stdout.is_empty());
    let message = String::from_utf8(stderr).unwrap();
    for (name, _, _) in cases {
        assert!(
            message.contains(&format!("ska_rt_math_{name}")),
            "{message}"
        );
    }
    assert!(
        !message.contains("undefined reference to `ska_rt_abi_v9"),
        "{message}"
    );
    assert_eq!(fs::read(&output).unwrap(), previous);
    assert!(temporary_artifacts(directory.path()).is_empty());
}

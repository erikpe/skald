use super::*;
use crate::typeck::NO_MATCHING_INITIALIZER;

fn assert_valid(source: &str) {
    let output = check_text(source);
    assert!(
        output.diagnostics.is_empty(),
        "{source}\n{:?}",
        output.diagnostics
    );
    assert!(output.hir.is_some());
}

fn alias_consumer(mode: &str, body: &str) -> String {
    format!(
        "class Reader {{ value: i64; init({mode} values: i64[]) {{ self.value = (i64) values.len(); }} }}\n{body}"
    )
}

#[test]
fn array_initializer_aliases_accept_named_fields_static_fields_and_forwarding() {
    for mode in ["ref", "mut ref"] {
        let source = alias_consumer(mode, &format!(
            "class Holder {{ values: i64[]; static data: i64[] = i64[]{{9}}; init() {{ self.values = i64[]{{1}}; }} }}\n\
             fn forward({mode} values: i64[]) -> unit {{ var r: Reader = Reader((values)); }}\n\
             fn main() -> i64 {{ var a: i64[] = i64[]{{1}}; var h: Holder = Holder();\n\
               var first: Reader = Reader(a); var second: Reader = Reader(h.values);\n\
               var third: Reader = Reader(Holder.data); forward(a); return 0; }}"
        ));
        assert_valid(&source);
    }
}

#[test]
fn array_initializer_aliases_accept_nested_elements_and_shared_pointees() {
    for mode in ["ref", "mut ref"] {
        assert_valid(&alias_consumer(
            mode,
            "\
            fn make() -> shared i64[] { return new i64[]{3}; }\n\
            fn main() -> i64 {\n\
              var rows: i64[][] = i64[][]{i64[]{1}};\n\
              var shared: shared i64[][] = new i64[][]{i64[]{2}};\n\
              var a: Reader = Reader(rows[0]);\n\
              var b: Reader = Reader(shared->[0]);\n\
              var c: Reader = Reader(*make()); return 0;\n\
            }",
        ));
    }
}

#[test]
fn array_initializer_aliases_accept_optional_payload_places() {
    for mode in ["ref", "mut ref"] {
        assert_valid(&alias_consumer(
            mode,
            &format!(
            "fn forward({mode} values: i64[]?) -> unit {{ var r: Reader = Reader(values!); }}\n\
             fn main() -> i64 {{ var optional: i64[]? = some(i64[]{{4}});\n\
               var r: Reader = Reader((optional!)); forward(optional); return 0; }}"
        ),
        ));
    }
}

#[test]
fn array_initializer_aliases_use_the_same_source_rules_as_functions() {
    // Copied outer arrays produce independent rows; whole copied arrays remain
    // ineligible. An element's backing is anchored for the duration of a call.
    for (mode, expression) in [
        ("ref", "rows[:][0]"),
        ("ref", "make()[0]"),
        ("mut ref", "(rows)[0]"),
    ] {
        assert_valid(&alias_consumer(
            "mut ref",
            &format!(
                "fn make() -> i64[][] {{ return i64[][]{{i64[]{{2}}}}; }}\n\
             fn observe(mut ref values: i64[]) -> unit {{}}\n\
             fn compare({mode} rows: i64[][]) -> unit {{\n\
               observe({expression}); var r: Reader = Reader({expression});\n\
             }}\nfn main() -> i64 {{ return 0; }}"
            ),
        ));
    }
}

#[test]
fn array_initializer_aliases_reject_values_slices_wrong_types_and_implicit_shared_access() {
    for expression in [
        "make()",
        "i64[]{1}",
        "values[:]",
        "owner",
        "other",
        "some(values)",
    ] {
        let output = check_text(&alias_consumer(
            "ref",
            &format!(
                "fn make() -> i64[] {{ return i64[]{{2}}; }}\n\
             fn main() -> i64 {{ var values: i64[] = i64[]{{1}};\n\
               var other: u64[] = u64[]{{1u}}; var owner: shared i64[] = new i64[]{{1}};\n\
               var r: Reader = Reader({expression}); return 0; }}"
            ),
        ));
        assert!(
            output
                .diagnostics
                .iter()
                .any(|d| d.code == NO_MATCHING_INITIALIZER),
            "{expression}: {:?}",
            output.diagnostics
        );
    }
}

#[test]
fn mutable_array_initializer_aliases_preserve_readonly_access() {
    for (parameter, expression) in [
        ("ref values: i64[]", "values"),
        ("ref values: i64[][]", "values[0]"),
        ("ref values: i64[]?", "values!"),
        ("ref values: shared i64[]", "*values"),
    ] {
        let output = check_text(&alias_consumer("mut ref", &format!(
            "fn reject({parameter}) -> unit {{ var r: Reader = Reader({expression}); }}\nfn main() -> i64 {{ return 0; }}"
        )));
        assert!(
            output
                .diagnostics
                .iter()
                .any(|d| d.code == NO_MATCHING_INITIALIZER),
            "{parameter}: {:?}",
            output.diagnostics
        );
        assert_valid(&alias_consumer("ref", &format!(
            "fn accept({parameter}) -> unit {{ var r: Reader = Reader({expression}); }}\nfn main() -> i64 {{ return 0; }}"
        )));
    }
}

#[test]
fn array_initializer_aliases_select_exact_types_without_new_mode_overloading() {
    assert_valid(
        "\
        class Reader { init(ref values: i64[]) {} init(mut ref values: u64[]) {} }\n\
        fn main() -> i64 { var a: i64[] = i64[]{1}; var b: u64[] = u64[]{2u};\n\
          var first: Reader = Reader(a); var second: Reader = Reader(b); return 0; }\n",
    );
    let source = "class Reader { init(ref values: i64[]) {} init(mut ref values: i64[]) {} }";
    let resolved = crate::test_support::resolve_source(source);
    assert!(resolved.diagnostics.iter().any(|d| d
        .message
        .contains("duplicate ordinary initializer signature")));
}

#[test]
fn array_initializer_aliases_compose_with_allocation_base_calls_and_specialization() {
    assert_valid(
        "\
        class Base { value: i64; init(ref values: i64[]) { self.value = values[0]; } }\n\
        class Child extends Base { init(ref values: i64[]) { super(values); } }\n\
        fn main() -> i64 { var values: i64[] = i64[]{42};\n\
          var child: Child = Child(values); var owner: shared Base = new Base(values);\n\
          return child.value + owner->value; }\n",
    );
    let source = "\
        class Snapshot<T> { values: T[]; init(ref values: T[]) { self.values = values; } }\n\
        fn main() -> i64 { var values: i64[] = i64[]{42};\n\
          var snap: Snapshot<i64> = Snapshot<i64>(values); return snap.values[0]; }\n";
    let hir = check_generic_source(source);
    verify_mir(&lower_hir(&hir)).unwrap();
}

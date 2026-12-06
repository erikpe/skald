use super::*;

#[test]
fn relative_targets_follow_logical_directory_at_different_root_depths() {
    let workspace = directory("relative-relocation");
    let root = workspace.join("modules");
    source(&root, "year/all.ska", "import .::day::solver;\n");
    source(
        &root,
        "year/day/solver.ska",
        "from .::helper import value;\n",
    );
    source(
        &root,
        "year/day/helper.ska",
        "public fn value() -> i64 { return 1; }\n",
    );
    for (provider, entry, prefix) in [
        (root.clone(), "year::all", "year::"),
        (root.join("year"), "all", ""),
    ] {
        let graph = load(
            EntrySelector::Module(entry.parse().unwrap()),
            workspace.path(),
            &[provider],
        )
        .unwrap();
        assert_eq!(graph.modules().len(), 3);
        for suffix in ["all", "day::solver", "day::helper"] {
            assert!(graph
                .find(&format!("{prefix}{suffix}").parse().unwrap())
                .is_some());
        }
    }
}

#[test]
fn absolute_and_relative_imports_share_one_target_and_preserve_all_evidence() {
    let workspace = directory("relative-identities");
    let root = workspace.join("modules");
    source(
        &root,
        "app/main.ska",
        "import .::dep as local;\nfrom app::dep import value;\n",
    );
    source(
        &root,
        "app/dep.ska",
        "public fn value() -> i64 { return 1; }\n",
    );
    let graph = load(
        EntrySelector::Module("app::main".parse().unwrap()),
        workspace.path(),
        &[root],
    )
    .unwrap();
    let imports = graph.module(graph.entry()).unwrap().imports();
    assert_eq!(graph.modules().len(), 2);
    assert_eq!(imports.len(), 1);
    assert_eq!(imports[0].import_spans().len(), 2);
    assert_eq!(imports[0].target().index(), module_id(&graph, "app::dep"));
}

#[test]
fn relative_lookup_uses_the_provider_union_without_local_provider_precedence() {
    let workspace = directory("relative-providers");
    let first = workspace.join("first");
    let second = workspace.join("second");
    source(&first, "app/main.ska", "import .::dep;\n");
    source(
        &second,
        "app/dep.ska",
        "public fn value() -> i64 { return 1; }\n",
    );
    let entry = EntrySelector::Module("app::main".parse().unwrap());
    assert!(load(
        entry.clone(),
        workspace.path(),
        &[first.clone(), second.clone()]
    )
    .is_ok());
    source(
        &first,
        "app/dep.ska",
        "public fn value() -> i64 { return 2; }\n",
    );
    for roots in [
        [first.clone(), second.clone()],
        [second.clone(), first.clone()],
    ] {
        let failure = load(entry.clone(), workspace.path(), &roots).unwrap_err();
        assert_eq!(codes(&failure), [AMBIGUOUS_MODULE]);
    }
}

#[test]
fn missing_relative_import_does_not_fall_back_to_absolute_or_child_modules() {
    let workspace = directory("relative-no-fallback");
    let root = workspace.join("modules");
    source(&root, "app/main.ska", "import .::dep;\n");
    source(&root, "dep.ska", "fn value() -> i64 { return 1; }\n");
    source(
        &root,
        "app/main/dep.ska",
        "fn value() -> i64 { return 2; }\n",
    );
    let failure = load(
        EntrySelector::Module("app::main".parse().unwrap()),
        workspace.path(),
        &[root],
    )
    .unwrap_err();
    assert_eq!(codes(&failure), [MISSING_MODULE]);
    assert!(failure
        .diagnostics()
        .iter()
        .any(|d| d.message.contains("app::dep")));
}

#[test]
fn outside_root_singletons_do_not_discover_physical_siblings() {
    let workspace = directory("relative-singleton");
    source(workspace.path(), "main.ska", "import .::dep;\n");
    source(
        workspace.path(),
        "dep.ska",
        "fn value() -> i64 { return 1; }\n",
    );
    let failure = load(
        EntrySelector::File(workspace.join("main.ska")),
        workspace.path(),
        &[],
    )
    .unwrap_err();
    assert_eq!(codes(&failure), [MISSING_MODULE]);
}

#[test]
fn relative_self_imports_are_rejected_after_normalization() {
    for import in ["import .::main;", "from .::main import value;"] {
        let workspace = directory("relative-self");
        let root = workspace.join("modules");
        source(&root, "app/main.ska", import);
        let failure = load(
            EntrySelector::Module("app::main".parse().unwrap()),
            workspace.path(),
            &[root],
        )
        .unwrap_err();
        assert_eq!(codes(&failure), [SELF_IMPORT]);
    }
}

#[test]
fn relative_cycles_keep_canonical_order_and_entry_identity() {
    let workspace = directory("relative-cycle");
    let root = workspace.join("modules");
    source(&root, "app/main.ska", "import .::dep;\n");
    source(&root, "app/dep.ska", "import .::main;\n");
    let logical = load(
        EntrySelector::Module("app::main".parse().unwrap()),
        workspace.path(),
        std::slice::from_ref(&root),
    )
    .unwrap();
    let positional = load(
        EntrySelector::File(root.join("app/main.ska")),
        workspace.path(),
        &[root],
    )
    .unwrap();
    assert_eq!(logical.modules().len(), 2);
    // Positional entries deliberately retain a different display spelling.
    assert_eq!(logical.entry(), positional.entry());
    for (left, right) in logical.modules().iter().zip(positional.modules()) {
        assert_eq!(
            left.provenance().module_path(),
            right.provenance().module_path()
        );
        assert_eq!(
            left.provenance().module_id(),
            right.provenance().module_id()
        );
        assert_eq!(left.imports(), right.imports());
    }
}

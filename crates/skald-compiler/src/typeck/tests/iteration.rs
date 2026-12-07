use super::*;
use crate::{
    diagnostics::LabelStyle,
    hir::{
        HirAccess, HirIterationReceiverCarrier, HirIterationReceiverLifetime,
        HirIterationValueCopy, HirOptionalPresenceTestPlan, HirOptionalUnwrapPlan, HirStatement,
        HirViewSource, Type,
    },
    resolve::{resolve_module_graph, ResolveOutput},
    test_support::{
        load_module_sources, load_module_sources_with_standard_library, lower_hir_to_final_mir,
        CANONICAL_ITER_SOURCE,
    },
    typeck::{type_check, COPY_OPERATION_UNAVAILABLE, GENERAL_ITERATION_UNSUPPORTED},
};

fn source_slice(source: &str, span: crate::source::Span) -> &str {
    &source[span.range().start()..span.range().end()]
}

const COUNTER: &str = concat!(
    "from std::iter import Iterable;\n",
    "class Counter implements Iterable<i64, u64> {\n",
    "  init() {}\n",
    "  fn iter_state() -> u64 { return 0u; }\n",
    "  fn iter_next(mut ref state: u64) -> i64? { return none; }\n",
    "}\n",
);

fn resolve_iteration(source: &str) -> ResolveOutput {
    let (_workspace, graph) = load_module_sources(
        "app",
        &[("app.ska", source), ("std/iter.ska", CANONICAL_ITER_SOURCE)],
    );
    resolve_module_graph(&graph)
}

fn check_iteration(source: &str) -> crate::hir::HirProgram {
    let resolved = resolve_iteration(source);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let checked = type_check(&resolved.program);
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    checked.hir.expect("core iteration source must produce HIR")
}

fn first_for_in(hir: &crate::hir::HirProgram) -> &crate::hir::HirForIn {
    let definition = hir
        .definitions
        .iter()
        .find(|definition| {
            matches!(
                definition.body.statements.first(),
                Some(HirStatement::ForIn(_))
            )
        })
        .expect("fixture must contain an iteration function");
    let HirStatement::ForIn(statement) = &definition.body.statements[0] else {
        unreachable!()
    };
    statement
}

fn receiver_view(loop_: &crate::hir::HirForIn) -> &crate::hir::HirObjectView {
    match &loop_
        .protocol_plan()
        .expect("general-iteration fixture requires a protocol plan")
        .receiver
        .carrier
    {
        HirIterationReceiverCarrier::View(view) => view,
        HirIterationReceiverCarrier::Checked(view) => &view.view,
    }
}

#[test]
fn primitive_iteration_retains_exact_dispatch_receiver_and_lifecycle_plans() {
    let hir = check_iteration(&format!(
        "{COUNTER}fn scan(values: Counter) -> unit {{ for (item: i64 in values) {{ var seen: i64 = item; }} }}\nfn main() -> i64 {{ return 0; }}\n"
    ));
    let loop_ = first_for_in(&hir);

    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .item,
        Type::I64
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .state,
        Type::U64
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .iter_state
            .interface(),
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .interface
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .iter_next
            .interface(),
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .interface
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .receiver
            .lifetime,
        HirIterationReceiverLifetime::LoopDuration
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .receiver
            .carrier
            .access(),
        HirAccess::ReadOnly
    );
    assert!(matches!(
        receiver_view(loop_).source,
        HirViewSource::Place(_)
    ));
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .state
            .advance
            .state_alias
            .access,
        HirAccess::Mutable
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .state
            .advance
            .state_alias
            .ty,
        Type::U64
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .result
            .presence,
        HirOptionalPresenceTestPlan::OuterTag
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .result
            .unwrap,
        HirOptionalUnwrapPlan::ExtractScalar
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .result
            .payload,
        Type::I64
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .item
            .access,
        HirAccess::ReadOnly
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .item
            .binding,
        loop_.binding
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .item
            .value
            .copy,
        Some(HirIterationValueCopy::Trivial)
    );

    let dump = dump_hir(&hir);
    assert_eq!(dump, dump_hir(&hir));
    assert!(dump.contains("ForIn"), "{dump}");
    assert!(dump.contains("Requirements iter_state="), "{dump}");
    assert!(dump.contains("lifetime=LoopDuration"), "{dump}");
    assert!(dump.contains("state-alias=mutable u64"), "{dump}");
    assert!(
        dump.contains("presence=OuterTag unwrap=ExtractScalar"),
        "{dump}"
    );
}

#[test]
fn exact_interface_views_and_bound_specializations_keep_selected_dispatch() {
    let viewed = check_iteration(&format!(
        "{COUNTER}fn scan(ref values: Iterable<i64, u64>) -> unit {{ for (item in values) {{}} }}\nfn main() -> i64 {{ return 0; }}\n"
    ));
    let viewed_loop = first_for_in(&viewed);
    assert!(matches!(
        receiver_view(viewed_loop).source,
        HirViewSource::Forwarded { .. }
    ));
    assert_eq!(
        viewed_loop
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .receiver
            .iterable,
        Type::Interface(
            viewed_loop
                .protocol_plan()
                .expect("fixture requires a protocol plan")
                .protocol
                .interface
        )
    );

    let bound = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Concrete implements Iterable<i64, u64> {\n",
        "  init() {}\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> i64? { return none; }\n",
        "}\n",
        "class Scanner<T> where T: Iterable<i64, u64> {\n",
        "  init() {}\n",
        "  fn scan(ref values: T) -> unit { for (item in values) {} }\n",
        "}\n",
        "fn use(ref scanner: Scanner<Concrete>) -> unit {}\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    let loop_ = bound
        .class_definitions
        .iter()
        .flat_map(|class| &class.methods)
        .find_map(|method| match method.body.statements.first() {
            Some(HirStatement::ForIn(loop_)) => Some(loop_),
            _ => None,
        })
        .expect("specialized bound body must retain structured iteration");
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .item,
        Type::I64
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .state,
        Type::U64
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .iter_next
            .interface(),
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .protocol
            .interface
    );
}

#[test]
fn trivial_exact_class_items_select_copy_and_one_layer_optional_plans() {
    let hir = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Item { value: i64; init(value: i64) { self.value = value; } }\n",
        "class Items implements Iterable<Item, u64> {\n",
        "  init() {}\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> Item? { return none; }\n",
        "}\n",
        "fn scan(values: Items) -> unit { for (item in values) {} }\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    let loop_ = first_for_in(&hir);
    let Type::Class(item) = loop_
        .protocol_plan()
        .expect("fixture requires a protocol plan")
        .protocol
        .item
    else {
        panic!("expected exact class item")
    };
    assert!(matches!(
        loop_.protocol_plan().expect("fixture requires a protocol plan").item.value.copy,
        Some(HirIterationValueCopy::Class { class, .. }) if class == item
    ));
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .result
            .payload,
        Type::Class(item)
    );
    assert_eq!(
        loop_
            .protocol_plan()
            .expect("fixture requires a protocol plan")
            .result
            .unwrap,
        HirOptionalUnwrapPlan::CheckedInlineClass(item)
    );
}

#[test]
fn class_state_is_supported_and_unavailable_item_copy_is_diagnosed() {
    let state = resolve_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class State { init() {} }\n",
        "class Values implements Iterable<i64, State> {\n",
        "  init() {}\n",
        "  fn iter_state() -> State { return State(); }\n",
        "  fn iter_next(mut ref state: State) -> i64? { return none; }\n",
        "}\n",
        "fn scan(values: Values) -> unit { for (item in values) {} }\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    assert!(state.diagnostics.is_empty(), "{:?}", state.diagnostics);
    let checked = type_check(&state.program);
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    let hir = checked.hir.expect("exact-class state must be supported");
    crate::mir::verify_mir(&crate::mir::lower_hir(&hir))
        .expect("exact-class iteration state must lower through ordinary MIR");

    let unavailable_source = concat!(
        "from std::iter import Iterable;\n",
        "class Item { init() {} }\n",
        "class Values implements Iterable<Item, u64> {\n",
        "  init() {}\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> Item? { return none; }\n",
        "}\n",
        "fn scan(values: Values) -> unit { for (item in values) {} }\n",
        "fn main() -> i64 { return 0; }\n",
    );
    let mut unavailable = resolve_iteration(unavailable_source);
    assert!(
        unavailable.diagnostics.is_empty(),
        "{:?}",
        unavailable.diagnostics
    );
    let item = unavailable
        .program
        .classes
        .iter()
        .find(|class| class.name == "Item")
        .unwrap()
        .id;
    unavailable.program.classes.entries_mut_for_test()[item.index()].copy_constructor =
        crate::resolve::ResolvedCopyOperation::Unavailable;
    let checked = type_check(&unavailable.program);
    assert!(checked.hir.is_none());
    let diagnostic = checked
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == COPY_OPERATION_UNAVAILABLE)
        .expect("unavailable item copy must be diagnosed");
    assert_eq!(diagnostic.labels.len(), 1);
    assert_eq!(diagnostic.labels[0].style, LabelStyle::Primary);
    assert_eq!(
        source_slice(unavailable_source, diagnostic.labels[0].span),
        "item"
    );
}

#[test]
fn stored_value_state_and_item_families_lower_through_their_ordinary_lifecycles() {
    let families = [
        (
            "ClassState",
            "Iterable<i64, Value>",
            "Value",
            "Value(0)",
            "i64?",
        ),
        (
            "ArrayState",
            "Iterable<i64, i64[]>",
            "i64[]",
            "i64[]{0}",
            "i64?",
        ),
        (
            "OptionalState",
            "Iterable<i64, i64?>",
            "i64?",
            "none",
            "i64?",
        ),
        (
            "SharedState",
            "Iterable<i64, shared Value>",
            "shared Value",
            "new Value(0)",
            "i64?",
        ),
        (
            "OptionalBoxState",
            "Iterable<i64, shared Value?>",
            "shared Value?",
            "new Value?()",
            "i64?",
        ),
        (
            "OptionalOwnerState",
            "Iterable<i64, (shared Value)?>",
            "(shared Value)?",
            "none",
            "i64?",
        ),
        (
            "OptionalBoxOwnerState",
            "Iterable<i64, (shared Value?)?>",
            "(shared Value?)?",
            "none",
            "i64?",
        ),
        ("ClassItems", "Iterable<Value, u64>", "u64", "0u", "Value?"),
        ("ArrayItems", "Iterable<i64[], u64>", "u64", "0u", "i64[]?"),
        ("OptionalItems", "Iterable<i64?, u64>", "u64", "0u", "i64??"),
        (
            "DeepOptionalItems",
            "Iterable<i64??, u64>",
            "u64",
            "0u",
            "i64???",
        ),
        (
            "SharedItems",
            "Iterable<shared Value, u64>",
            "u64",
            "0u",
            "(shared Value)?",
        ),
        (
            "OptionalBoxItems",
            "Iterable<shared Value?, u64>",
            "u64",
            "0u",
            "(shared Value?)?",
        ),
        (
            "OptionalOwnerItems",
            "Iterable<(shared Value)?, u64>",
            "u64",
            "0u",
            "(shared Value)??",
        ),
        (
            "OptionalBoxOwnerItems",
            "Iterable<(shared Value?)?, u64>",
            "u64",
            "0u",
            "(shared Value?)??",
        ),
    ];
    let mut dumps = String::new();
    for (name, application, state, initial, result) in families {
        let source = format!(
            "from std::iter import Iterable;\nclass Value {{ marker: i64; init(marker: i64) {{ self.marker = marker; }} }}\nclass {name} implements {application} {{ init() {{}} fn iter_state() -> {state} {{ return {initial}; }} fn iter_next(mut ref state: {state}) -> {result} {{ return none; }} }}\nfn scan() -> unit {{ for (item in {name}()) {{}} }}\nfn main() -> i64 {{ return 0; }}\n"
        );
        let hir = check_iteration(&source);
        let mir = std::panic::catch_unwind(|| crate::mir::lower_hir(&hir))
            .unwrap_or_else(|_| panic!("{name} lowering must satisfy MIR invariants"));
        crate::mir::verify_mir(&mir)
            .unwrap_or_else(|errors| panic!("{name} must verify: {errors}"));
        dumps.push_str(&crate::mir::dump_mir(&mir));
    }
    assert!(dumps.contains("array-adopt"), "{dumps}");
    assert!(dumps.contains("optional-shared-unwrap"), "{dumps}");
    assert!(dumps.contains("aggregate-optional-initialize"), "{dumps}");
}

#[test]
fn terminating_optional_shared_attempt_closes_its_full_expression() {
    let hir = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Items implements Iterable<shared i64?, u64> {\n",
        "  init() {}\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> (shared i64?)? { return none; }\n",
        "}\n",
        "fn scan(ref values: Items) -> i64 { for (item in values) {} return 0; }\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    let mir = lower_hir_to_final_mir(&hir);
    crate::mir::verify_mir(&mir)
        .expect("a terminating optional-shared attempt must close its ownership expression");
    let dump = crate::mir::dump_mir(&mir);
    assert!(dump.contains("optional-shared-cleanup"), "{dump}");
    assert!(dump.contains("end-full-expression"), "{dump}");
}

#[test]
fn standard_vec_iteration_uses_ordinary_dispatch_without_iterator_allocation() {
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[(
            "app.ska",
            concat!(
                "from std::vec import Vec;\n",
                "fn scan(ref values: Vec<i64>) -> i64 {\n",
                "  var result: i64 = 0;\n",
                "  for (item in values) { result = result + item; }\n",
                "  return result;\n",
                "}\n",
                "fn main() -> i64 { return 0; }\n",
            ),
        )],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let mir = lower_hir_to_final_mir(&checked.hir.expect("Vec loop must produce HIR"));
    crate::mir::verify_mir(&mir).expect("ordinary Vec iteration MIR must verify");

    let scan = mir
        .declarations
        .iter()
        .find(|declaration| declaration.name == "scan")
        .and_then(|declaration| mir.definitions.get(declaration.id))
        .expect("fixture scan definition must exist");
    assert!(scan.body.blocks.iter().all(|block| {
        block.instructions.iter().all(|instruction| {
            !matches!(
                instruction,
                crate::mir::MirInstruction::SharedAllocate(_)
                    | crate::mir::MirInstruction::Array(
                        crate::mir::MirArrayInstruction::Allocate { .. }
                            | crate::mir::MirArrayInstruction::AllocateElements { .. }
                    )
            )
        })
    }));
    assert!(scan
        .storage
        .iter()
        .all(|storage| !storage.name.contains("iterator")));
    let dump = crate::mir::dump_mir(&mir);
    assert!(dump.contains("call interface"), "{dump}");
}

#[test]
fn yielded_arrays_and_optionals_preserve_underlying_copy_failures() {
    for (item_type, result_type, expected_code) in [
        (
            "Item[]",
            "Item[]?",
            crate::typeck::ARRAY_CAPABILITY_UNAVAILABLE,
        ),
        ("Item?", "Item??", COPY_OPERATION_UNAVAILABLE),
    ] {
        let source = format!(
            "from std::iter import Iterable;\nclass Item {{ init() {{}} }}\nclass Items implements Iterable<{item_type}, u64> {{ init() {{}} fn iter_state() -> u64 {{ return 0u; }} fn iter_next(mut ref state: u64) -> {result_type} {{ return none; }} }}\nfn scan(values: Items) -> unit {{ for (item in values) {{}} }}\nfn main() -> i64 {{ return 0; }}\n"
        );
        let mut resolved = resolve_iteration(&source);
        assert!(
            resolved.diagnostics.is_empty(),
            "{:?}",
            resolved.diagnostics
        );
        let item = resolved
            .program
            .classes
            .iter()
            .find(|class| class.name == "Item")
            .expect("fixture item class must resolve")
            .id;
        resolved.program.classes.entries_mut_for_test()[item.index()].copy_constructor =
            crate::resolve::ResolvedCopyOperation::Unavailable;
        let checked = type_check(&resolved.program);
        assert!(checked.hir.is_none());
        assert!(checked
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == expected_code));
    }
}

#[test]
fn item_is_immutable_and_loop_effects_keep_termination_fallthrough() {
    let invalid = resolve_iteration(&format!(
        "{COUNTER}fn touch(mut ref value: i64) -> unit {{}}\nfn scan(values: Counter) -> unit {{ for (item in values) {{ item = 1; touch(item); }} }}\nfn main() -> i64 {{ return 0; }}\n"
    ));
    assert!(invalid.diagnostics.is_empty(), "{:?}", invalid.diagnostics);
    let checked = type_check(&invalid.program);
    assert!(checked.hir.is_none());
    assert!(checked
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == crate::typeck::READ_ONLY_RECEIVER));
    assert!(checked
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == crate::typeck::INSUFFICIENT_ALIAS_ACCESS));

    let hir = check_iteration(&format!(
        "{COUNTER}fn scan(values: Counter) -> i64 {{ for (item in values) {{ return item; }} return 0; }}\nfn main() -> i64 {{ return 0; }}\n"
    ));
    let loop_ = first_for_in(&hir);
    assert!(loop_.effects.can_fall_through());
    assert!(loop_.effects.can_exit_function());
    assert!(!loop_.effects.can_break_to(loop_.loop_id));
    assert!(!loop_.effects.can_continue_to(loop_.loop_id));

    // The recursive HIR consumer must descend through the new statement.
    assert!(crate::hir::collect_cell_writes(&hir).is_empty());
}

#[test]
fn exhaustive_hir_consumers_descend_into_iteration_bodies() {
    let hir = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Scanner implements Iterable<i64, u64> {\n",
        "  private cell observed: i64;\n",
        "  init() { self.observed = 0; }\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> i64? { return none; }\n",
        "  fn scan() -> unit { for (item in self) { self.observed = item; } }\n",
        "}\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    let writes = crate::hir::collect_cell_writes(&hir);
    assert_eq!(writes.len(), 1, "the nested loop-body write must be found");

    let dump = dump_hir(&hir);
    assert!(dump.contains("ForIn"), "{dump}");
    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("exhaustively consumed iteration must still verify");
}

#[test]
fn manually_rebuilt_hir_enforces_identity_invariants_and_dumps_deterministically() {
    let hir = check_iteration(&format!(
        "{COUNTER}fn scan(values: Counter) -> unit {{ for (item in values) {{}} }}\nfn main() -> i64 {{ return 0; }}\n"
    ));
    let original = first_for_in(&hir).clone();
    let original_plan = original
        .protocol_plan()
        .expect("general-iteration fixture requires a protocol plan")
        .clone();
    let rebuilt = crate::hir::HirForIn::new(
        original.loop_id,
        original.binding,
        original_plan.protocol,
        original_plan.receiver.clone(),
        original_plan.state.clone(),
        original_plan.result,
        original_plan.item,
        original.body.clone(),
        original.spans,
    );
    assert_eq!(rebuilt, original);
    assert_eq!(dump_hir(&hir), dump_hir(&hir));

    let assert_rejected = |name: &str, mutate: fn(&mut crate::hir::HirProtocolIterationPlan)| {
        let mut candidate = original_plan.clone();
        mutate(&mut candidate);
        let rejected = std::panic::catch_unwind(|| {
            crate::hir::HirForIn::new(
                original.loop_id,
                original.binding,
                candidate.protocol,
                candidate.receiver,
                candidate.state,
                candidate.result,
                candidate.item,
                original.body.clone(),
                original.spans,
            )
        });
        assert!(rejected.is_err(), "{name} must be rejected before MIR");
    };
    assert_rejected("mismatched iter_next identity", |candidate| {
        candidate.state.advance.target.requirement = candidate.protocol.iter_state;
    });
    assert_rejected("foreign requirement owner", |candidate| {
        candidate.protocol.iter_next = crate::identity::InterfaceRequirementId::new(
            crate::identity::InterfaceId::new(usize::MAX),
            0,
        );
        candidate.state.advance.target.requirement = candidate.protocol.iter_next;
    });
    assert_rejected("read-only state alias", |candidate| {
        candidate.state.advance.state_alias.access = HirAccess::ReadOnly;
    });
    assert_rejected("mismatched item type", |candidate| {
        candidate.item.value.ty = Type::U8;
    });
    assert_rejected("mismatched result payload", |candidate| {
        candidate.result.payload = Type::U8;
    });
    assert_rejected("mutable protocol receiver", |candidate| {
        candidate.state.advance.receiver_access = HirAccess::Mutable;
    });
}

#[test]
fn mixed_nested_loops_preserve_only_outer_effects() {
    let hir = check_iteration(&format!(
        "{COUNTER}fn scan(values: Counter) -> unit {{\n  while (true) {{\n    for (item in values) {{ while (true) {{ break; }} continue; }}\n    break;\n  }}\n}}\nfn main() -> i64 {{ return 0; }}\n"
    ));
    let scan = hir
        .definitions
        .iter()
        .find(|definition| {
            matches!(
                definition.body.statements.first(),
                Some(HirStatement::While(_))
            )
        })
        .unwrap();
    let HirStatement::While(outer) = &scan.body.statements[0] else {
        unreachable!()
    };
    let HirStatement::ForIn(iteration) = &outer.body.statements[0] else {
        panic!("expected nested general iteration")
    };
    let HirStatement::While(inner) = &iteration.body.statements[0] else {
        panic!("expected innermost while")
    };
    assert!(inner.effects.can_fall_through());
    assert!(!inner.effects.can_break_to(inner.loop_id));
    assert!(iteration.effects.can_fall_through());
    assert!(!iteration.effects.can_continue_to(iteration.loop_id));
    assert!(outer.effects.can_fall_through());
    assert!(!outer.effects.can_break_to(outer.loop_id));

    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("mixed nested loop MIR must verify");
}

#[test]
fn loop_duration_receivers_cover_produced_shared_optional_and_array_sources() {
    let hir = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Counter implements Iterable<i64, u64> {\n",
        "  value: i64; init(value: i64) { self.value = value; }\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> i64? { return none; }\n",
        "}\n",
        "fn receivers() -> unit {\n",
        "  for (item in Counter(1)) {}\n",
        "  var owner: shared Counter = new Counter(2);\n",
        "  for (item in *owner) { owner = new Counter(3); break; }\n",
        "  for (item in *(new Counter(8))) { var independent: i64 = item; }\n",
        "  var maybe: Counter? = Counter(4);\n",
        "  for (item in maybe!) { var independent: i64 = item; }\n",
        "  var box: shared Counter? = new Counter?(Counter(11));\n",
        "  for (item in (*box)!) { box = new Counter?(Counter(12)); break; }\n",
        "  var values: Counter[] = Counter[]{Counter(5)};\n",
        "  for (item in values[0]) { values = Counter[]{Counter(6)}; break; }\n",
        "  var shared_values: shared Counter[] = new Counter[]{Counter(9)};\n",
        "  for (item in (*shared_values)[0]) { var independent: i64 = item; }\n",
        "  var maybe_values: Counter[]? = Counter[]{Counter(10)};\n",
        "  for (item in maybe_values![0]) { var independent: i64 = item; }\n",
        "}\n",
        "fn main() -> i64 { return 0; }\n",
    ));

    let receivers = hir
        .definitions
        .iter()
        .find(|definition| {
            definition
                .body
                .statements
                .iter()
                .any(|statement| matches!(statement, HirStatement::ForIn(_)))
        })
        .expect("receiver fixture must retain its loops");
    let sources: Vec<_> = receivers
        .body
        .statements
        .iter()
        .filter_map(|statement| match statement {
            HirStatement::ForIn(loop_) => Some(&receiver_view(loop_).source),
            _ => None,
        })
        .collect();
    assert!(matches!(sources[0], HirViewSource::Produced { .. }));
    assert!(matches!(sources[1], HirViewSource::AnchoredShared { .. }));
    assert!(matches!(sources[2], HirViewSource::AnchoredShared { .. }));
    assert!(matches!(sources[3], HirViewSource::OptionalPayload { .. }));
    assert!(matches!(
        sources[4],
        HirViewSource::OptionalBoxPayload { .. }
    ));
    assert!(matches!(sources[5], HirViewSource::ArrayElement { .. }));
    assert!(matches!(sources[6], HirViewSource::ArrayElement { .. }));
    assert!(matches!(sources[7], HirViewSource::ArrayElement { .. }));

    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("all retained receiver families must verify");
}

#[test]
fn checked_cast_iteration_retains_cast_and_owner_carriers() {
    let hir = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Base { init() {} }\n",
        "class Derived extends Base implements Iterable<i64, u64> {\n",
        "  init() { super(); }\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> i64? { return none; }\n",
        "}\n",
        "fn scan(owner: shared Base) -> unit {\n",
        "  for (item in (Derived) *owner) { var independent: i64 = item; }\n",
        "}\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    let loop_ = first_for_in(&hir);
    let HirIterationReceiverCarrier::Checked(checked) = &loop_
        .protocol_plan()
        .expect("fixture requires a protocol plan")
        .receiver
        .carrier
    else {
        panic!("cast receiver must retain its checked carrier")
    };
    assert!(matches!(
        checked.view.source,
        HirViewSource::AnchoredShared { .. }
    ));
    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("loop-duration checked cast must verify");
    let dump = crate::mir::dump_mir(&mir);
    assert!(dump.contains("checked-cast"), "{dump}");
    assert!(dump.contains("terminate object-cast-failure"), "{dump}");
    assert!(dump.contains("end-checked-view"), "{dump}");
    assert!(dump.contains("shared-release"), "{dump}");
}

#[test]
fn inherited_iterable_view_preserves_complete_exact_origin() {
    let hir = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Base implements Iterable<i64, u64> {\n",
        "  init() {}\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> i64? { return none; }\n",
        "}\n",
        "class Derived extends Base { init() { super(); } }\n",
        "fn scan(value: Derived) -> unit { for (item in value) {} }\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    let loop_ = first_for_in(&hir);
    let view = receiver_view(loop_);
    assert!(matches!(
        view.origin.as_ref(),
        crate::hir::HirObjectOrigin::Exact { dynamic_class, .. }
            if Type::Class(*dynamic_class) == loop_.protocol_plan().expect("fixture requires a protocol plan").receiver.iterable
    ));
    assert_eq!(
        view.target,
        crate::hir::HirViewTarget::Interface(
            loop_
                .protocol_plan()
                .expect("fixture requires a protocol plan")
                .protocol
                .interface
        )
    );
    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("inherited iterable dispatch must verify");
}

#[test]
fn rejects_body_write_that_invalidates_guarded_optional_receiver() {
    let resolved = resolve_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Counter implements Iterable<i64, u64> {\n",
        "  init() {}\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> i64? { return none; }\n",
        "}\n",
        "fn scan() -> unit {\n",
        "  var maybe: Counter? = Counter();\n",
        "  for (item in maybe!) { maybe = Counter(); }\n",
        "}\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let checked = type_check(&resolved.program);
    assert!(checked.hir.is_none());
    let diagnostic = checked
        .diagnostics
        .iter()
        .find(|diagnostic| {
            diagnostic.code == GENERAL_ITERATION_UNSUPPORTED
                && diagnostic.message.contains("guarded optional")
        })
        .expect("unsafe optional replacement must be diagnosed");
    assert_eq!(diagnostic.labels.len(), 2);
    assert_eq!(diagnostic.labels[0].style, LabelStyle::Primary);
    assert_eq!(diagnostic.labels[1].style, LabelStyle::Secondary);
}

#[test]
fn core_iteration_lowers_to_verified_deterministic_ordinary_mir() {
    let hir = check_iteration(&format!(
        "{COUNTER}fn scan(values: Counter) -> unit {{ for (item in values) {{}} }}\nfn main() -> i64 {{ return 0; }}\n"
    ));
    let iteration = first_for_in(&hir);
    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("core iteration MIR must verify");
    let crate::identity::CallableId::Function(function) = iteration.loop_id.callable() else {
        panic!("fixture iteration must belong to a function")
    };
    let definition = mir.definitions.get(function).unwrap();
    let calls = definition
        .body
        .blocks
        .iter()
        .flat_map(|block| &block.instructions)
        .filter_map(|instruction| match instruction {
            crate::mir::MirInstruction::Call(call) => Some(&call.target),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        calls
            .iter()
            .filter(|target| matches!(
                target,
                crate::mir::MirCallTarget::Interface(target)
                    if target.requirement == iteration.protocol_plan().expect("fixture requires a protocol plan").protocol.iter_state
            ))
            .count(),
        1
    );
    assert_eq!(
        calls
            .iter()
            .filter(|target| matches!(
                target,
                crate::mir::MirCallTarget::Interface(target)
                    if target.requirement == iteration.protocol_plan().expect("fixture requires a protocol plan").protocol.iter_next
            ))
            .count(),
        1
    );
    let dump = crate::mir::dump_mir(&mir);
    assert_eq!(dump, crate::mir::dump_mir(&crate::mir::lower_hir(&hir)));
    assert!(dump.contains("call interface"), "{dump}");
    assert!(dump.contains("optional-presence"), "{dump}");
    assert!(!dump.contains("ForIn"), "{dump}");
}

#[test]
fn class_items_and_mixed_loop_exits_lower_to_verified_mir() {
    let hir = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Item { value: i64; init(value: i64) { self.value = value; } }\n",
        "class Items implements Iterable<Item, u64> {\n",
        "  init() {}\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> Item? { return none; }\n",
        "}\n",
        "fn scan(values: Items) -> i64 {\n",
        "  for (item in values) {\n",
        "    while (false) { continue; }\n",
        "    if (item.value == 1) { continue; }\n",
        "    if (item.value == 2) { break; }\n",
        "    return item.value;\n",
        "  }\n",
        "  return 0;\n",
        "}\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("class-item iteration MIR must verify");
    let dump = crate::mir::dump_mir(&mir);
    assert!(dump.contains("begin-optional-view"), "{dump}");
    assert!(dump.contains("copy-construct"), "{dump}");
}

#[test]
fn produced_receiver_cleanup_follows_state_on_every_outer_exit() {
    let hir = check_iteration(concat!(
        "from std::iter import Iterable;\n",
        "class Counter implements Iterable<i64, u64> {\n",
        "  init() {}\n",
        "  fn iter_state() -> u64 { return 0u; }\n",
        "  fn iter_next(mut ref state: u64) -> i64? { return none; }\n",
        "}\n",
        "fn scan() -> i64 {\n",
        "  for (item in Counter()) {\n",
        "    if (item == 1) { break; }\n",
        "    if (item == 2) { return item; }\n",
        "  }\n",
        "  return 0;\n",
        "}\n",
        "fn main() -> i64 { return 0; }\n",
    ));
    let loop_ = first_for_in(&hir);
    let crate::identity::CallableId::Function(function) = loop_.loop_id.callable() else {
        unreachable!()
    };
    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("produced receiver exit matrix must verify");
    let definition = mir.definitions.get(function).unwrap();
    let mir_dump = crate::mir::dump_mir(&mir);
    let receiver = definition
        .storage
        .iter()
        .find(|storage| storage.name.starts_with("temporary"))
        .expect("produced receiver needs one owning temporary")
        .id;
    let state = definition
        .storage
        .iter()
        .find(|storage| storage.name.starts_with("iteration-state"))
        .expect("iteration needs retained state storage")
        .id;
    let mut receiver_cleanups = 0;
    for block in &definition.body.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            let crate::mir::MirInstruction::Cleanup(cleanup) = instruction else {
                continue;
            };
            if cleanup.destination.base.local_storage() != Some(receiver) {
                continue;
            }
            receiver_cleanups += 1;
            assert!(
                block.instructions[..index].iter().any(|instruction| {
                    matches!(
                        instruction,
                        crate::mir::MirInstruction::StorageDead(dead) if dead.storage == state
                    )
                }),
                "{mir_dump}"
            );
            assert!(block.instructions[index + 1..].iter().any(|instruction| {
                matches!(
                    instruction,
                    crate::mir::MirInstruction::StorageDead(dead) if dead.storage == receiver
                )
            }));
        }
    }
    assert_eq!(
        receiver_cleanups, 3,
        "exhaustion, break, and return each need cleanup"
    );
}

#[test]
fn array_field_iteration_retains_field_identity_access_and_loop_lifetime() {
    for (mode, expected_access) in [
        ("ref", HirAccess::ReadOnly),
        ("mut ref", HirAccess::Mutable),
    ] {
        let hir = check_iteration(&format!(
            "{COUNTER}class Holder {{ prefix: i64; values: Counter; init() {{ self.prefix = 99; self.values = Counter(); }} }}\nfn scan({mode} holders: Holder[]) -> unit {{ for (item in holders[0].values) {{}} }}\nfn main() -> i64 {{ return 0; }}"
        ));
        let loop_ = first_for_in(&hir);
        let receiver = &loop_.protocol_plan().unwrap().receiver;
        let view = receiver_view(loop_);
        let HirViewSource::ArrayElement {
            element,
            projections,
        } = &view.source
        else {
            panic!("expected indexed field view");
        };
        assert_eq!(element.receiver.access, expected_access);
        assert_eq!(projections.len(), 1);
        assert!(matches!(
            projections[0],
            crate::object_path::ObjectProjection::Field(_)
        ));
        assert_eq!(view.access, HirAccess::ReadOnly);
        assert!(
            matches!(view.origin.as_ref(), crate::hir::HirObjectOrigin::Produced { dynamic_class, .. } if *dynamic_class != match element.element { Type::Class(c) => c, _ => unreachable!() })
        );
        assert_eq!(
            receiver.lifetime,
            HirIterationReceiverLifetime::LoopDuration
        );
        let mir = lower_hir_to_final_mir(&hir);
        assert!(crate::mir::verify_mir(&mir).is_ok());
    }
}

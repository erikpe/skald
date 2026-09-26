use super::*;
use crate::backend::allocation::{checked_summary, view_matches};

fn fixture<'p>(
    context: &'p SelectionContext<'p>,
    body: &lir::VerifiedCallable<'p>,
    views: &[ViewId],
) -> VerifiedSelectedCallable<'p, Node> {
    let (mut builder, entry, _) = begin(context, body);
    ret(&mut builder, entry, vec![], vec![], views);
    checked(builder, Shape::Three)
}

#[test]
fn straight_line_view_imports_inputs_and_passes_the_upstream_checker() {
    let plan = CheckedPlan::check(supplied(Shape::Three)).unwrap();
    let (program, bodies) = inventory(&plan);
    let extension = lir::TargetDeclarations::new(program.parent())
        .freeze()
        .unwrap();
    let (resources, views, _) = resources();
    let context = context(&extension, resources, vec![repr(); 2]);
    let product = fixture(&context, &bodies[0], &views);

    let mut before = String::new();
    product.dump(&mut before).unwrap();
    let summary = checked_summary(&product).unwrap();
    let mut after = String::new();
    product.dump(&mut after).unwrap();
    assert_eq!(before, after);
    assert_eq!(summary.selected_values, vec![(0, "int"), (1, "int")]);
    assert_eq!(summary.selected_blocks, vec![1]);
    assert_eq!(summary.blocks[0].origin, "entry");
    assert_eq!(summary.blocks[0].successors, vec![1]);
    assert_eq!(summary.blocks[1].predecessors, vec![0]);
    assert_eq!(
        summary
            .instructions
            .iter()
            .map(|instruction| instruction.origin.as_str())
            .collect::<Vec<_>>(),
        vec![
            "entry-import:0:0",
            "entry-import:1:1",
            "entry-route:0",
            "terminal:0"
        ]
    );
}

#[test]
fn critical_edges_have_stable_blocks_mapped_to_the_selected_edge() {
    let plan = CheckedPlan::check(supplied(Shape::Three)).unwrap();
    let (program, bodies) = inventory(&plan);
    let extension = lir::TargetDeclarations::new(program.parent())
        .freeze()
        .unwrap();
    let (resources, views, _) = resources();
    let context = context(&extension, resources, vec![repr(); 2]);
    let (mut builder, entry, inputs) = begin(&context, &bodies[0]);
    let join_value = builder.value(repr(), None).unwrap();
    let tail = builder.block(&[], None).unwrap();
    let join = builder.block(&[join_value], None).unwrap();
    builder
        .terminate(
            entry,
            Node::new(
                Op::Branch {
                    condition: vf(inputs[0], repr()),
                    successors: 2,
                },
                &views,
            ),
            &[(join, vec![inputs[1]]), (tail, vec![])],
        )
        .unwrap();
    builder
        .terminate(
            tail,
            Node::new(Op::Jump, &views),
            &[(join, vec![inputs[0]])],
        )
        .unwrap();
    ret(&mut builder, join, vec![], vec![], &views);
    let product = checked(builder, Shape::Three);

    let first = checked_summary(&product).unwrap();
    let second = checked_summary(&product).unwrap();
    assert_eq!(first, second);
    let edge_blocks = first
        .blocks
        .iter()
        .filter(|block| block.origin.starts_with("edge:"))
        .collect::<Vec<_>>();
    assert_eq!(edge_blocks.len(), 1);
    assert_eq!(edge_blocks[0].origin, "edge:0:0:2");
    assert_eq!(edge_blocks[0].arguments, vec![vec![1]]);
    assert!(first
        .instructions
        .iter()
        .any(|instruction| instruction.origin == "edge:0:0:2" && instruction.branch));
    let branch = first
        .instructions
        .iter()
        .find(|instruction| instruction.origin == "terminal:0")
        .unwrap();
    assert_eq!(
        branch.operand_origins,
        vec!["Selected { block: 0, instruction: None, slot: 0 }"]
    );
}

#[test]
fn loop_parameters_and_parallel_edges_keep_distinct_stable_coordinates() {
    let plan = CheckedPlan::check(supplied(Shape::Three)).unwrap();
    let (program, bodies) = inventory(&plan);
    let extension = lir::TargetDeclarations::new(program.parent())
        .freeze()
        .unwrap();
    let (resources, views, _) = resources();
    let context = context(&extension, resources, vec![repr(); 2]);
    let (mut builder, entry, inputs) = begin(&context, &bodies[0]);
    let left = builder.value(repr(), None).unwrap();
    let right = builder.value(repr(), None).unwrap();
    let header = builder.block(&[left, right], None).unwrap();
    let exit = builder.block(&[], None).unwrap();
    builder
        .terminate(entry, Node::new(Op::Jump, &views), &[(header, inputs)])
        .unwrap();
    builder
        .terminate(
            header,
            Node::new(
                Op::Branch {
                    condition: vf(left, repr()),
                    successors: 3,
                },
                &views,
            ),
            &[
                (header, vec![right, left]),
                (header, vec![left, right]),
                (exit, vec![]),
            ],
        )
        .unwrap();
    ret(&mut builder, exit, vec![], vec![], &views);
    let summary = checked_summary(&checked(builder, Shape::Three)).unwrap();

    let edges = summary
        .blocks
        .iter()
        .filter(|block| block.origin.starts_with("edge:1:"))
        .map(|block| block.origin.as_str())
        .collect::<Vec<_>>();
    assert_eq!(edges, vec!["edge:1:0:1", "edge:1:1:1"]);
}

#[test]
fn unreachable_parameter_cycles_receive_private_entry_routing_values() {
    let plan = CheckedPlan::check(supplied(Shape::Three)).unwrap();
    let (program, bodies) = inventory(&plan);
    let extension = lir::TargetDeclarations::new(program.parent())
        .freeze()
        .unwrap();
    let (resources, views, _) = resources();
    let context = context(&extension, resources, vec![repr(); 2]);
    let (mut builder, entry, _) = begin(&context, &bodies[0]);
    let dead_value = builder.value(repr(), None).unwrap();
    let dead = builder.block(&[dead_value], None).unwrap();
    ret(&mut builder, entry, vec![], vec![], &views);
    builder
        .terminate(
            dead,
            Node::new(Op::Jump, &views),
            &[(dead, vec![dead_value])],
        )
        .unwrap();
    let summary = checked_summary(&checked(builder, Shape::Three)).unwrap();

    let route = summary
        .blocks
        .iter()
        .find(|block| block.origin == "entry-route:1")
        .unwrap();
    assert_eq!(route.arguments.len(), 1);
    assert_eq!(route.arguments[0].len(), 1);
    assert_eq!(summary.vregs, 4);
    assert!(summary
        .instructions
        .iter()
        .any(|instruction| instruction.origin == "entry-route-value:1:0"));
}

#[test]
fn multiple_returns_and_large_signatures_are_valid_allocation_views() {
    let mut facts = supplied(Shape::Three);
    facts.signatures[0].inputs = (0..128)
        .map(|index| Component {
            ty: if index % 2 == 0 {
                ScalarType::I64
            } else {
                ScalarType::F64
            },
            role: ComponentRole::Parameter(index),
        })
        .collect();
    facts.callables[1].signature = facts.callables[0].signature;
    let plan = CheckedPlan::check(facts).unwrap();
    let (program, bodies) = inventory(&plan);
    let extension = lir::TargetDeclarations::new(program.parent())
        .freeze()
        .unwrap();
    let representations = (0..128)
        .map(|index| {
            if index % 2 == 0 {
                repr()
            } else {
                Representation::new(RepresentationKind::Float, 64).unwrap()
            }
        })
        .collect();
    let (resources, views, _) = resources();
    let context = context(&extension, resources, representations);
    let (mut builder, entry, inputs) = begin(&context, &bodies[0]);
    let left = builder.block(&[], None).unwrap();
    let right = builder.block(&[], None).unwrap();
    builder
        .terminate(
            entry,
            Node::new(
                Op::Branch {
                    condition: vf(inputs[0], repr()),
                    successors: 2,
                },
                &views,
            ),
            &[(left, vec![]), (right, vec![])],
        )
        .unwrap();
    ret(&mut builder, left, vec![], vec![], &views);
    ret(&mut builder, right, vec![], vec![], &views);
    let summary = checked_summary(&checked(builder, Shape::Three)).unwrap();

    assert_eq!(summary.selected_values.len(), 128);
    assert_eq!(
        summary
            .selected_values
            .iter()
            .filter(|(_, class)| *class == "float")
            .count(),
        64
    );
    assert_eq!(
        summary
            .instructions
            .iter()
            .filter(|instruction| instruction.ret)
            .count(),
        2
    );
}

#[test]
fn allocation_view_receipts_reject_foreign_selected_snapshots() {
    let plan = CheckedPlan::check(supplied(Shape::Three)).unwrap();
    let (program, bodies) = inventory(&plan);
    let extension = lir::TargetDeclarations::new(program.parent())
        .freeze()
        .unwrap();
    let (resources, views, _) = resources();
    let context = context(&extension, resources, vec![repr(); 2]);
    let first = fixture(&context, &bodies[0], &views);
    let second = fixture(&context, &bodies[0], &views);

    assert!(view_matches(&first, &first).unwrap());
    assert!(!view_matches(&first, &second).unwrap());
}

fn construction_order_summary(reverse: bool) -> crate::backend::allocation::ViewSummary {
    let plan = CheckedPlan::check(supplied(Shape::Three)).unwrap();
    let (program, bodies) = inventory(&plan);
    let extension = lir::TargetDeclarations::new(program.parent())
        .freeze()
        .unwrap();
    let (resources, views, _) = resources();
    let context = context(&extension, resources, vec![repr(); 2]);
    let (mut builder, entry, inputs) = begin(&context, &bodies[0]);
    let left = builder.block(&[], None).unwrap();
    let right = builder.block(&[], None).unwrap();
    builder
        .terminate(
            entry,
            Node::new(
                Op::Branch {
                    condition: vf(inputs[0], repr()),
                    successors: 2,
                },
                &views,
            ),
            &[(left, vec![]), (right, vec![])],
        )
        .unwrap();
    if reverse {
        ret(&mut builder, right, vec![], vec![], &views);
        ret(&mut builder, left, vec![], vec![], &views);
    } else {
        ret(&mut builder, left, vec![], vec![], &views);
        ret(&mut builder, right, vec![], vec![], &views);
    }
    checked_summary(&checked(builder, Shape::Three)).unwrap()
}

#[test]
fn mapping_ignores_nonsemantic_builder_mutation_order() {
    assert_eq!(
        construction_order_summary(false),
        construction_order_summary(true)
    );
}

fn determinism_summary() -> String {
    format!("{:#?}", construction_order_summary(false))
}

#[test]
fn allocation_mapping_is_stable_across_processes() {
    const OUTPUT: &str = "SKALD_ALLOCATION_MAPPING_OUTPUT";
    if let Some(path) = std::env::var_os(OUTPUT) {
        std::fs::write(path, determinism_summary()).unwrap();
        return;
    }

    const TEST: &str =
        "backend::selected::tests::verification::allocation::allocation_mapping_is_stable_across_processes";
    let mut outputs = Vec::new();
    for run in 0..2 {
        let path = std::env::temp_dir().join(format!(
            "skald-ra02-mapping-{}-{run}.txt",
            std::process::id()
        ));
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", TEST, "--nocapture"])
            .env(OUTPUT, &path)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        outputs.push(std::fs::read(&path).unwrap());
        std::fs::remove_file(path).unwrap();
    }
    assert_eq!(outputs[0], outputs[1]);
}

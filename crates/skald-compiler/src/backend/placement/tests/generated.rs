//! Bounded deterministic checker regressions over genuine selected graphs.
use super::{super::*, fixtures::*};
use crate::backend::selected::*;

#[test]
fn empty_token_graph_reaches_successors_when_first_propagation_is_top() {
    fixture(false, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let exit = builder.block(&[], None).unwrap();
        builder
            .terminate(entry, Node::new(Op::Jump(1), target), &[(exit, vec![])])
            .unwrap();
        builder
            .terminate(exit, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).ok().unwrap();

        for _ in 0..2 {
            assert!(check_placement(PlacementDraft::new(&selected), target).is_ok());
        }
    });
}

#[test]
fn long_forward_cfg_visits_each_block_once_in_selected_order() {
    const BLOCKS: usize = 64;

    fixture(false, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let mut blocks = vec![entry];
        for _ in 1..BLOCKS {
            blocks.push(builder.block(&[], None).unwrap());
        }
        let value = builder.value(bits(), None).unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(value, bits())), target))
            .unwrap();
        for pair in blocks.windows(2) {
            builder
                .terminate(
                    pair[0],
                    Node::new(Op::Jump(1), target),
                    &[(pair[1], vec![])],
                )
                .unwrap();
        }
        let exit = *blocks.last().unwrap();
        builder
            .append(exit, Node::new(Op::Read(val(value, bits())), target))
            .unwrap();
        builder
            .terminate(exit, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).ok().unwrap();
        let mut draft = PlacementDraft::new(&selected);
        operand(&mut draft, entry, 0, 0, target.ints[0]);
        operand(&mut draft, exit, 0, 0, target.ints[0]);

        let (_, metrics) = check_placement_profiled(draft, target).unwrap();
        assert_eq!(metrics.reachable_blocks, BLOCKS);
        assert_eq!(metrics.block_visits, BLOCKS);
        assert_eq!(metrics.edge_visits, BLOCKS - 1);
        assert_eq!(metrics.state_updates, BLOCKS - 1);
        assert_eq!(metrics.peak_pending_blocks, 1);
    });
}

#[test]
fn unreachable_blocks_grant_no_facts() {
    fixture(false, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let exit = builder.block(&[], None).unwrap();
        let unreachable = builder.block(&[], None).unwrap();
        let value = builder.value(bits(), None).unwrap();
        let dead = builder.value(bits(), None).unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(value, bits())), target))
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Jump(1), target), &[(exit, vec![])])
            .unwrap();
        builder
            .append(exit, Node::new(Op::Read(val(value, bits())), target))
            .unwrap();
        builder
            .terminate(exit, Node::new(Op::Return, target), &[])
            .unwrap();
        builder
            .append(
                unreachable,
                Node::new(Op::Constant(val(dead, bits())), target),
            )
            .unwrap();
        builder
            .append(unreachable, Node::new(Op::Read(val(dead, bits())), target))
            .unwrap();
        builder
            .terminate(unreachable, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).ok().unwrap();
        let placement = || {
            let mut draft = PlacementDraft::new(&selected);
            operand(&mut draft, entry, 0, 0, target.ints[0]);
            operand(&mut draft, exit, 0, 0, target.ints[0]);
            operand(&mut draft, unreachable, 0, 0, target.ints[1]);
            operand(&mut draft, unreachable, 1, 0, target.ints[1]);
            draft
        };
        assert!(check_placement(placement(), target).is_ok());
    });
}

#[test]
fn bounded_generated_diamonds_are_deterministic() {
    fixture(false, |context, lower, target| {
        for seed in 0..32usize {
            let (mut builder, entry) = begin(context, lower);
            let left = builder.block(&[], None).unwrap();
            let right = builder.block(&[], None).unwrap();
            let join = builder.block(&[], None).unwrap();
            let value = builder.value(bits(), None).unwrap();
            let branch_value = builder.value(bits(), None).unwrap();
            builder
                .append(entry, Node::new(Op::Constant(val(value, bits())), target))
                .unwrap();
            builder
                .terminate(
                    entry,
                    Node::new(Op::Jump(2), target),
                    &[(left, vec![]), (right, vec![])],
                )
                .unwrap();
            builder
                .append(
                    left,
                    Node::new(Op::Constant(val(branch_value, bits())), target),
                )
                .unwrap();
            builder
                .terminate(left, Node::new(Op::Jump(1), target), &[(join, vec![])])
                .unwrap();
            builder
                .terminate(right, Node::new(Op::Jump(1), target), &[(join, vec![])])
                .unwrap();
            builder
                .append(join, Node::new(Op::Read(val(value, bits())), target))
                .unwrap();
            builder
                .terminate(join, Node::new(Op::Return, target), &[])
                .unwrap();
            let selected = verify_selected(builder.finish(), target).ok().unwrap();
            let clobbers_value = seed % 3 == 0;

            let placement = || {
                let mut draft = PlacementDraft::new(&selected);
                operand(&mut draft, entry, 0, 0, target.ints[0]);
                operand(
                    &mut draft,
                    left,
                    0,
                    0,
                    target.ints[usize::from(!clobbers_value)],
                );
                operand(&mut draft, join, 0, 0, target.ints[0]);
                draft
            };
            let first = check_placement(placement(), target).map(|_| ());
            let second = check_placement(placement(), target).map(|_| ());
            assert_eq!(first, second, "seed {seed} was nondeterministic");
            assert_eq!(first.is_err(), clobbers_value, "seed {seed}");
        }
    });
}

use crate::backend::{
    graph::{SelectedBlockId, SelectedValueId},
    placement::Site,
    plan::SignatureId,
    selected::{
        AbiArea, Bundle, Constraint, OperandRole, Payload, Representation, SelectedFact,
        VerifiedSelectedCallable,
    },
};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) struct OperandFact {
    pub(super) value: SelectedValueId,
    pub(super) representation: Representation,
    pub(super) role: OperandRole,
    pub(super) abi_slot: Option<(AbiArea, usize)>,
}

#[derive(Clone, Copy)]
pub(super) struct ScratchFact {
    pub(super) group: usize,
    pub(super) slot: usize,
    pub(super) representation: Representation,
}

pub(super) struct NodeFacts {
    pub(super) signature: SignatureId,
    pub(super) operands: Vec<OperandFact>,
    pub(super) scratches: Vec<ScratchFact>,
}

pub(super) struct Facts {
    pub(super) values: Vec<(SelectedValueId, Representation)>,
    pub(super) blocks: Vec<SelectedBlockId>,
    pub(super) inputs: Vec<SelectedValueId>,
    pub(super) parameters: Vec<Vec<SelectedValueId>>,
    pub(super) edges: Vec<Vec<Vec<SelectedValueId>>>,
    pub(super) nodes: BTreeMap<Site, NodeFacts>,
}

impl Facts {
    pub(super) fn collect<P: Payload>(selected: &VerifiedSelectedCallable<'_, P>) -> Self {
        let callable_signature = selected
            .draft()
            .context()
            .binding(selected.receipt().key())
            .expect("verified selected owner")
            .signature_id();
        let mut facts = Self {
            values: vec![],
            blocks: vec![],
            inputs: vec![],
            parameters: vec![],
            edges: vec![],
            nodes: BTreeMap::new(),
        };
        selected
            .visit::<()>(|fact| {
                match fact {
                    SelectedFact::Entry { inputs, .. } => facts.inputs = inputs.to_vec(),
                    SelectedFact::Value {
                        id, representation, ..
                    } => facts.values.push((id, representation)),
                    SelectedFact::Block { id, parameters, .. } => {
                        facts.blocks.push(id);
                        facts.parameters.push(parameters.to_vec());
                        facts.edges.push(vec![]);
                    }
                    SelectedFact::Instruction {
                        block,
                        ordinal,
                        payload,
                    } => {
                        facts.nodes.insert(
                            Site::Instruction { block, ordinal },
                            node_facts(payload, callable_signature),
                        );
                    }
                    SelectedFact::Terminal {
                        block,
                        payload: Some(payload),
                        edges,
                    } => {
                        facts.nodes.insert(
                            Site::Terminal(block),
                            node_facts(payload, callable_signature),
                        );
                        facts.edges[block.index()] = edges
                            .iter()
                            .map(|(_, arguments)| arguments.clone())
                            .collect();
                    }
                    SelectedFact::Terminal {
                        block,
                        payload: None,
                        edges,
                    } => {
                        facts.edges[block.index()] = edges
                            .iter()
                            .map(|(_, arguments)| arguments.clone())
                            .collect();
                    }
                    _ => {}
                }
                Ok(())
            })
            .expect("infallible selected visitor");
        facts
    }
}

fn node_facts<P: Payload>(payload: &P, callable_signature: SignatureId) -> NodeFacts {
    let description = payload.describe();
    let operands = description
        .operands
        .iter()
        .map(|operand| OperandFact {
            value: operand.value,
            representation: operand.representation,
            role: operand.role,
            abi_slot: match operand.constraint {
                Constraint::AbiSlot { area, index } => Some((area, index)),
                _ => None,
            },
        })
        .collect();
    let mut scratches = Vec::new();
    if let Some(Bundle::Bounded { scratch, .. }) = description.bundle {
        for (group, request) in scratch.iter().enumerate() {
            for slot in 0..usize::from(request.count.get()) {
                scratches.push(ScratchFact {
                    group,
                    slot,
                    representation: request.representation,
                });
            }
        }
    }
    NodeFacts {
        signature: description.call_signature.unwrap_or(callable_signature),
        operands,
        scratches,
    }
}

use crate::backend::{
    graph::{SelectedBlockId, SelectedValueId},
    selected::{Representation, SelectedFact, VerifiedSelectedCallable},
};

pub(super) struct Facts {
    pub(super) values: Vec<(SelectedValueId, Representation)>,
    pub(super) blocks: Vec<SelectedBlockId>,
    pub(super) inputs: Vec<SelectedValueId>,
    pub(super) parameters: Vec<Vec<SelectedValueId>>,
    pub(super) edges: Vec<Vec<Vec<SelectedValueId>>>,
}

impl Facts {
    pub(super) fn collect<P>(selected: &VerifiedSelectedCallable<'_, P>) -> Self {
        let mut facts = Self {
            values: vec![],
            blocks: vec![],
            inputs: vec![],
            parameters: vec![],
            edges: vec![],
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
                    SelectedFact::Terminal { block, edges, .. } => {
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

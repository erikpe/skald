//! Sparse must-contents lattice and transfer semantics. No producer maps enter here.
use super::{model::*, requirements::*};
use crate::backend::selected::{BankKind, Payload, Representation, RepresentationKind};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// The deterministic mapping from semantic identities to checker-private bits.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct TokenLayout {
    tokens: Vec<TransferValue>,
    bits: BTreeMap<TransferValue, usize>,
}

impl TokenLayout {
    pub fn new(mut tokens: Vec<TransferValue>) -> Arc<Self> {
        tokens.sort_unstable();
        tokens.dedup();
        let bits = tokens
            .iter()
            .copied()
            .enumerate()
            .map(|(bit, token)| (token, bit))
            .collect();
        Arc::new(Self { tokens, bits })
    }

    pub fn tokens(&self) -> &[TransferValue] {
        &self.tokens
    }

    fn bit(&self, token: TransferValue) -> usize {
        self.bits[&token]
    }
}

#[derive(Clone, Debug)]
pub(super) struct State {
    layout: Arc<TokenLayout>,
    locations: usize,
    contents: BTreeMap<usize, Vec<usize>>,
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        (Arc::ptr_eq(&self.layout, &other.layout) || self.layout == other.layout)
            && self.locations == other.locations
            && self.contents == other.contents
    }
}

impl Eq for State {}

impl State {
    pub fn empty(locations: usize, layout: &Arc<TokenLayout>) -> Option<Self> {
        locations.checked_mul(layout.tokens.len())?;
        Some(Self {
            layout: Arc::clone(layout),
            locations,
            contents: BTreeMap::new(),
        })
    }

    pub fn contains(&self, location: usize, token: TransferValue) -> bool {
        self.contents
            .get(&location)
            .is_some_and(|tokens| tokens.binary_search(&self.layout.bit(token)).is_ok())
    }

    pub fn capture(
        &self,
        location: usize,
        mut include: impl FnMut(TransferValue) -> bool,
    ) -> BTreeSet<TransferValue> {
        self.contents
            .get(&location)
            .into_iter()
            .flatten()
            .map(|&bit| self.layout.tokens[bit])
            .filter(|&token| include(token))
            .collect()
    }

    pub fn clear(&mut self, location: usize) {
        debug_assert!(location < self.locations);
        self.contents.remove(&location);
    }

    pub fn replace(&mut self, location: usize, tokens: BTreeSet<TransferValue>) {
        self.clear(location);
        for token in tokens {
            self.insert(location, token);
        }
    }

    pub fn insert(&mut self, location: usize, token: TransferValue) {
        debug_assert!(location < self.locations);
        let bit = self.layout.bit(token);
        let tokens = self.contents.entry(location).or_default();
        if let Err(index) = tokens.binary_search(&bit) {
            tokens.insert(index, bit);
        }
    }

    pub fn intersect(&mut self, other: &Self) -> usize {
        debug_assert!(Arc::ptr_eq(&self.layout, &other.layout) || self.layout == other.layout);
        debug_assert_eq!(self.locations, other.locations);
        let mut removed = 0;
        self.contents.retain(|location, tokens| {
            let Some(right) = other.contents.get(location) else {
                removed += tokens.len();
                return false;
            };
            let before = tokens.len();
            tokens.retain(|token| right.binary_search(token).is_ok());
            removed += before - tokens.len();
            !tokens.is_empty()
        });
        removed
    }

    pub fn forget(&mut self, token: TransferValue) {
        let bit = self.layout.bit(token);
        self.contents.retain(|_, tokens| {
            if let Ok(index) = tokens.binary_search(&bit) {
                tokens.remove(index);
            }
            !tokens.is_empty()
        });
    }
}

impl<P: Payload> Requirements<'_, P> {
    pub fn index(&self, location: Location) -> usize {
        self.locations
            .binary_search(&location)
            .expect("structurally checked location")
    }
    pub fn aliases(&self, draft: &PlacementDraft<'_, '_, P>, a: Location, b: Location) -> bool {
        match (a, b) {
            (Location::Resource(a), Location::Resource(b)) => draft
                .selected
                .draft()
                .context()
                .resources
                .overlaps(a, b)
                .expect("checked views"),
            (Location::Spill(a), Location::Spill(b)) => a.slot == b.slot,
            (Location::Abi { area: a_area, .. }, Location::Abi { area: b_area, .. })
                if a_area == b_area =>
            {
                let a = self.footprints[&a];
                let b = self.footprints[&b];
                a.offset < b.offset + b.bytes && b.offset < a.offset + a.bytes
            }
            _ => a == b,
        }
    }
    pub fn has(&self, state: &State, location: Location, token: TransferValue) -> bool {
        state.contains(self.index(location), token)
    }
    pub fn capture(
        &self,
        state: &State,
        location: Location,
        include: impl FnMut(TransferValue) -> bool,
    ) -> BTreeSet<TransferValue> {
        state.capture(self.index(location), include)
    }
    pub fn write(&self, state: &mut State, location: Location, tokens: BTreeSet<TransferValue>) {
        let location = self.index(location);
        state.clear(location);
        for &index in &self.alias_indices[location] {
            state.clear(index);
        }
        state.replace(location, tokens);
    }
    pub fn kill_unit(&self, state: &mut State, unit: crate::backend::selected::UnitId) {
        if let Some(locations) = self.unit_locations.get(&unit) {
            for &index in locations {
                state.clear(index);
            }
        }
    }
    pub fn expire(&self, state: &mut State, point: TransferPoint) {
        if let Some(locations) = self.expiring_locations.get(&point) {
            for &index in locations {
                state.clear(index);
            }
        }
    }
    pub fn token_representation(
        &self,
        draft: &PlacementDraft<'_, '_, P>,
        token: TransferValue,
    ) -> Representation {
        match token {
            TransferValue::Selected(value) => self.values[&value],
            TransferValue::Preserved(view) => {
                let resources = &draft.selected.draft().context().resources;
                let resource = resources
                    .views()
                    .find(|(id, _)| *id == view)
                    .expect("checked preserved view")
                    .1;
                let bank = resources
                    .banks()
                    .find(|(id, _)| *id == resource.bank)
                    .expect("checked bank")
                    .1;
                Representation::new(
                    if bank == BankKind::Float {
                        RepresentationKind::Float
                    } else {
                        RepresentationKind::Bits
                    },
                    resource.bits,
                )
                .expect("checked width")
            }
        }
    }
    pub fn transfers(
        &self,
        draft: &PlacementDraft<'_, '_, P>,
        state: &mut State,
        point: TransferPoint,
        strict: bool,
    ) -> Result<(), CheckFailure> {
        self.expire(state, point);
        if let Some(transfers) = draft.transfers.get(&point) {
            for (index, transfer) in transfers.iter().enumerate() {
                let available = self.has(state, transfer.source, transfer.value);
                if strict && !available {
                    return Err(self.failure(
                        CheckLocation::Transfer { point, index },
                        CheckReason::MissingValue,
                    ));
                }
                let captured = if available {
                    self.capture(state, transfer.source, |token| {
                        transfer_compatible(
                            self.token_representation(draft, token),
                            transfer.source_representation,
                        )
                    })
                } else {
                    BTreeSet::new()
                };
                for &unit in &self.move_kills[&point][index] {
                    self.kill_unit(state, unit);
                }
                self.write(state, transfer.destination, captured);
            }
        }
        self.expire(state, point);
        Ok(())
    }
    pub fn seed(&mut self, draft: &PlacementDraft<'_, '_, P>) -> Result<(), CheckFailure> {
        for (slot, &value) in self.inputs.iter().enumerate() {
            let location = draft.assignments[&Assignment::Input(slot)];
            for earlier in 0..slot {
                if self.aliases(
                    draft,
                    location,
                    draft.assignments[&Assignment::Input(earlier)],
                ) {
                    return Err(self.failure(
                        CheckLocation::Assignment(Assignment::Input(slot)),
                        CheckReason::Abi,
                    ));
                }
            }
            let index = self.index(location);
            self.seed.insert(index, TransferValue::Selected(value));
        }
        for &view in &self.preserved {
            let index = self.index(Location::Resource(view));
            self.seed.insert(index, TransferValue::Preserved(view));
        }
        let mut seed = self.seed.clone();
        self.transfers(draft, &mut seed, TransferPoint::Entry, true)?;
        self.seed = seed;
        Ok(())
    }
    pub fn kill_call_slots(&self, state: &mut State) {
        for &index in &self.call_slot_locations {
            state.clear(index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{State, TokenLayout};
    use crate::backend::{
        placement::TransferValue,
        selected::{BankKind, ResourceCatalog},
    };

    fn tokens() -> (TransferValue, TransferValue) {
        let mut resources = ResourceCatalog::default();
        let bank = resources.bank(BankKind::Integer);
        let first_unit = resources.unit().unwrap();
        let second_unit = resources.unit().unwrap();
        let first = resources.view(bank, 64, &[first_unit], false).unwrap();
        let second = resources.view(bank, 64, &[second_unit], false).unwrap();
        (
            TransferValue::Preserved(first),
            TransferValue::Preserved(second),
        )
    }

    #[test]
    fn sparse_states_intersect_capture_forget_and_clear_exact_facts() {
        let (first, second) = tokens();
        let layout = TokenLayout::new(vec![second, first]);
        let mut left = State::empty(3, &layout).unwrap();
        left.insert(0, second);
        left.insert(0, first);
        left.insert(2, first);
        assert!(left.contains(0, first));
        assert_eq!(
            left.capture(0, |_| true),
            [first, second].into_iter().collect()
        );

        let mut right = State::empty(3, &layout).unwrap();
        right.insert(0, first);
        assert_eq!(left.intersect(&right), 2);
        assert!(left.contains(0, first));
        assert!(!left.contains(0, second));
        assert!(!left.contains(2, first));

        left.forget(first);
        assert!(!left.contains(0, first));
        left.insert(1, second);
        left.clear(1);
        assert!(!left.contains(1, second));
    }

    #[test]
    fn logical_state_dimensions_are_checked_before_sparse_allocation() {
        let (first, second) = tokens();
        let layout = TokenLayout::new(vec![first, second]);
        assert!(State::empty(usize::MAX, &layout).is_none());
    }
}

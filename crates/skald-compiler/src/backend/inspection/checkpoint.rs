//! Borrowed render-only views of verified low-level checkpoints.

use std::{
    cell::Cell,
    fmt::{self, Write},
};

/// A selectable family of low-level compiler checkpoints.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LowLevelInspectionStage {
    Lowered,
    Selected,
    Allocation,
    Placement,
    Frame,
    Physical,
}

/// Stable identity of one streamed low-level checkpoint.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LowLevelCheckpointLabel {
    LoweredCallable,
    LoweredProgram,
    SelectedCallable,
    SelectedProgram,
    Allocation,
    Placement,
    Frame,
    Physical,
}

impl LowLevelCheckpointLabel {
    pub const fn stage(self) -> LowLevelInspectionStage {
        match self {
            Self::LoweredCallable | Self::LoweredProgram => LowLevelInspectionStage::Lowered,
            Self::SelectedCallable | Self::SelectedProgram => LowLevelInspectionStage::Selected,
            Self::Allocation => LowLevelInspectionStage::Allocation,
            Self::Placement => LowLevelInspectionStage::Placement,
            Self::Frame => LowLevelInspectionStage::Frame,
            Self::Physical => LowLevelInspectionStage::Physical,
        }
    }
}

impl fmt::Display for LowLevelCheckpointLabel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::LoweredCallable => "lowered-callable",
            Self::LoweredProgram => "lowered-program",
            Self::SelectedCallable => "selected-callable",
            Self::SelectedProgram => "selected-program",
            Self::Allocation => "allocation",
            Self::Placement => "placement",
            Self::Frame => "frame",
            Self::Physical => "physical",
        })
    }
}

/// Explicit selection for a request-local low-level inspection stream.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LowLevelInspectionSelection(u8);

impl LowLevelInspectionSelection {
    const LOWERED: u8 = 1 << 0;
    const SELECTED: u8 = 1 << 1;
    const PLACEMENT: u8 = 1 << 2;
    const ALLOCATION: u8 = 1 << 3;
    const FRAME: u8 = 1 << 4;
    const PHYSICAL: u8 = 1 << 5;

    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn all() -> Self {
        Self(
            Self::LOWERED
                | Self::SELECTED
                | Self::ALLOCATION
                | Self::PLACEMENT
                | Self::FRAME
                | Self::PHYSICAL,
        )
    }

    pub const fn with_lowered(self) -> Self {
        Self(self.0 | Self::LOWERED)
    }

    pub const fn with_selected(self) -> Self {
        Self(self.0 | Self::SELECTED)
    }

    pub const fn with_allocation(self) -> Self {
        Self(self.0 | Self::ALLOCATION)
    }

    pub const fn with_placement(self) -> Self {
        Self(self.0 | Self::PLACEMENT)
    }

    pub const fn with_frame(self) -> Self {
        Self(self.0 | Self::FRAME)
    }

    pub const fn with_physical(self) -> Self {
        Self(self.0 | Self::PHYSICAL)
    }

    pub const fn contains(self, stage: LowLevelInspectionStage) -> bool {
        let mask = match stage {
            LowLevelInspectionStage::Lowered => Self::LOWERED,
            LowLevelInspectionStage::Selected => Self::SELECTED,
            LowLevelInspectionStage::Allocation => Self::ALLOCATION,
            LowLevelInspectionStage::Placement => Self::PLACEMENT,
            LowLevelInspectionStage::Frame => Self::FRAME,
            LowLevelInspectionStage::Physical => Self::PHYSICAL,
        };
        self.0 & mask != 0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

trait CheckpointRenderer {
    fn render(&self, out: &mut dyn Write) -> fmt::Result;
}

struct RenderWith<F> {
    render: F,
    rendered: Cell<bool>,
}

impl<F> CheckpointRenderer for RenderWith<F>
where
    F: Fn(&mut dyn Write) -> fmt::Result,
{
    fn render(&self, out: &mut dyn Write) -> fmt::Result {
        self.rendered.set(true);
        (self.render)(out)
    }
}

/// Closed borrowed view of one verified low-level checkpoint.
///
/// The view exposes only its stable label and deterministic text rendering. It
/// cannot mutate, certify, or retain the underlying phase product.
pub struct LowLevelCheckpoint<'a> {
    label: LowLevelCheckpointLabel,
    renderer: &'a dyn CheckpointRenderer,
}

impl LowLevelCheckpoint<'_> {
    pub const fn label(&self) -> LowLevelCheckpointLabel {
        self.label
    }

    pub fn write_to(&self, out: &mut dyn Write) -> fmt::Result {
        self.renderer.render(out)
    }
}

impl fmt::Debug for LowLevelCheckpoint<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LowLevelCheckpoint")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

/// Fallible request-local consumer of borrowed low-level checkpoints.
pub trait LowLevelInspector {
    fn inspect(&mut self, checkpoint: LowLevelCheckpoint<'_>) -> fmt::Result;
}

impl<F> LowLevelInspector for F
where
    F: for<'a> FnMut(LowLevelCheckpoint<'a>) -> fmt::Result,
{
    fn inspect(&mut self, checkpoint: LowLevelCheckpoint<'_>) -> fmt::Result {
        self(checkpoint)
    }
}

pub(crate) struct LowLevelInspectionRequest<'a> {
    selection: LowLevelInspectionSelection,
    inspector: &'a mut dyn LowLevelInspector,
}

impl<'a> LowLevelInspectionRequest<'a> {
    pub(crate) fn new(
        selection: LowLevelInspectionSelection,
        inspector: &'a mut dyn LowLevelInspector,
    ) -> Self {
        Self {
            selection,
            inspector,
        }
    }
}

pub(crate) struct LowLevelInspectionSession<'a> {
    request: LowLevelInspectionRequest<'a>,
    emitted_context: [bool; 6],
}

impl<'a> LowLevelInspectionSession<'a> {
    pub(crate) fn new(request: LowLevelInspectionRequest<'a>) -> Self {
        Self {
            request,
            emitted_context: [false; 6],
        }
    }

    pub(crate) fn requests(&self, stage: LowLevelInspectionStage) -> bool {
        self.request.selection.contains(stage)
    }

    pub(crate) fn inspect<F>(&mut self, label: LowLevelCheckpointLabel, render: F) -> fmt::Result
    where
        F: Fn(&mut dyn Write, bool) -> fmt::Result,
    {
        let stage = label.stage();
        if !self.request.selection.contains(stage) {
            return Ok(());
        }
        let index = stage_index(stage);
        let include_context = !self.emitted_context[index];
        let renderer = RenderWith {
            render: |out: &mut dyn Write| render(out, include_context),
            rendered: Cell::new(false),
        };
        let result = self.request.inspector.inspect(LowLevelCheckpoint {
            label,
            renderer: &renderer,
        });
        if renderer.rendered.get() {
            self.emitted_context[index] = true;
        }
        result
    }
}

const fn stage_index(stage: LowLevelInspectionStage) -> usize {
    match stage {
        LowLevelInspectionStage::Lowered => 0,
        LowLevelInspectionStage::Selected => 1,
        LowLevelInspectionStage::Allocation => 2,
        LowLevelInspectionStage::Placement => 3,
        LowLevelInspectionStage::Frame => 4,
        LowLevelInspectionStage::Physical => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoint_labels_have_stable_semantic_text_and_stage_ownership() {
        for (label, text, stage) in [
            (
                LowLevelCheckpointLabel::LoweredCallable,
                "lowered-callable",
                LowLevelInspectionStage::Lowered,
            ),
            (
                LowLevelCheckpointLabel::LoweredProgram,
                "lowered-program",
                LowLevelInspectionStage::Lowered,
            ),
            (
                LowLevelCheckpointLabel::SelectedCallable,
                "selected-callable",
                LowLevelInspectionStage::Selected,
            ),
            (
                LowLevelCheckpointLabel::SelectedProgram,
                "selected-program",
                LowLevelInspectionStage::Selected,
            ),
            (
                LowLevelCheckpointLabel::Placement,
                "placement",
                LowLevelInspectionStage::Placement,
            ),
            (
                LowLevelCheckpointLabel::Frame,
                "frame",
                LowLevelInspectionStage::Frame,
            ),
            (
                LowLevelCheckpointLabel::Physical,
                "physical",
                LowLevelInspectionStage::Physical,
            ),
        ] {
            assert_eq!(label.to_string(), text);
            assert_eq!(label.stage(), stage);
        }
    }

    #[test]
    fn context_is_retained_until_the_inspector_renders_a_checkpoint() {
        let mut calls = 0;
        let mut text = String::new();
        let mut inspector = |checkpoint: LowLevelCheckpoint<'_>| {
            calls += 1;
            if calls == 2 {
                checkpoint.write_to(&mut text)?;
            }
            Ok(())
        };
        let request = LowLevelInspectionRequest::new(
            LowLevelInspectionSelection::new().with_lowered(),
            &mut inspector,
        );
        let mut session = LowLevelInspectionSession::new(request);
        for _ in 0..2 {
            session
                .inspect(LowLevelCheckpointLabel::LoweredCallable, |out, context| {
                    if context {
                        out.write_str("context\n")?;
                    }
                    out.write_str("body\n")
                })
                .unwrap();
        }
        assert_eq!(text, "context\nbody\n");
    }
}

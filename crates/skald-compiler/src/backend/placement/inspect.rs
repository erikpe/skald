//! Deterministic presentation of independently checked placement.

use std::fmt::{self, Write};

use super::CheckedPlacement;

impl<P> CheckedPlacement<'_, '_, P> {
    pub(in crate::backend) fn dump_presentation(
        &self,
        out: &mut dyn Write,
        include_context: bool,
    ) -> fmt::Result {
        writeln!(
            out,
            "skald-lir schema=1 stage=placement status=verified callable={:?}",
            self.selected().receipt().key()
        )?;
        if include_context {
            let plan = self.selected().draft().context().catalog().plan();
            writeln!(
                out,
                "profile {:?} trace={:?} artifacts={:?}",
                plan.profile(),
                plan.runtime_trace(),
                plan.artifact_policy()
            )?;
        }
        for (id, spill) in self.spill_slots() {
            writeln!(
                out,
                "spill-slot {} bytes={} alignment={} views={:?} contributors={:?}",
                id.index(),
                spill.bytes,
                spill.alignment,
                spill.admitted_views,
                spill.contributors
            )?;
        }
        for (assignment, location) in self.assignments() {
            writeln!(out, "assignment {assignment:?} {location:?}")?;
        }
        for point in self.transfer_points() {
            for (index, transfer) in self.transfers(point).iter().enumerate() {
                writeln!(out, "transfer {point:?} {index} {transfer:?}")?;
            }
        }
        Ok(())
    }
}

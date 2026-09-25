//! Deterministic presentation of one checked symbolic frame plan.

use std::fmt::{self, Write};

use super::FramePlan;

impl<P> FramePlan<'_, '_, '_, P> {
    pub(in crate::backend) fn dump_presentation(
        &self,
        out: &mut dyn Write,
        include_context: bool,
    ) -> fmt::Result {
        let placement = self.checked_placement();
        writeln!(
            out,
            "skald-lir schema=1 stage=frame status=verified callable={:?}",
            placement.selected().receipt().key()
        )?;
        if include_context {
            let plan = placement.selected().draft().context().catalog().plan();
            writeln!(
                out,
                "profile {:?} trace={:?} artifacts={:?}",
                plan.profile(),
                plan.runtime_trace(),
                plan.artifact_policy()
            )?;
        }
        writeln!(
            out,
            "frame bytes={} outgoing={} policy={:?}",
            self.bytes(),
            self.outgoing_bytes(),
            self.policy()
        )?;
        placement.selected().visit::<fmt::Error>(|fact| {
            if let crate::backend::selected::SelectedFact::Object { id, .. } = fact {
                writeln!(out, "object {id:?} {:?}", self.object(id))?;
            }
            Ok(())
        })?;
        for (id, spill) in placement.spill_slots() {
            writeln!(
                out,
                "spill-slot {} bytes={} alignment={} views={:?} contributors={:?} region={:?}",
                id.index(),
                spill.bytes,
                spill.alignment,
                spill.admitted_views,
                spill.contributors,
                self.spill_slot(id)
            )?;
        }
        for (id, storage) in placement.storages() {
            writeln!(
                out,
                "storage {} {storage:?} region={:?}",
                id.index(),
                self.storage(id)
            )?;
        }
        for ((site, slot), access) in &self.frame_accesses {
            writeln!(
                out,
                "access {site:?} slot={slot} symbolic={:?} region={:?} recipe={:?}",
                access.symbolic, access.region, access.recipe
            )?;
        }
        Ok(())
    }
}

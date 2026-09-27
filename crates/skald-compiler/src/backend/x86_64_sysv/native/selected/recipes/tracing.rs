//! Two pointer words: previous TLS head and current source location. Every TLS
//! access and record mutation is an ordinary explicit native memory event.
use super::super::model::TraceRecordField;
use super::*;
use crate::backend::{graph::SelectedObjectId, lir::TraceAction, plan::ArtifactId};
impl<'p> Recipes<'_, 'p> {
    pub(in crate::backend::x86_64_sysv::native::selected) fn trace(
        &mut self,
        block: Block<'p>,
        action: &TraceAction<SelectedObjectId>,
        initial: Option<ArtifactId>,
    ) -> Result<()> {
        let record = match *action {
            TraceAction::PushFrame { record }
            | TraceAction::PopFrame { record }
            | TraceAction::ReplaceLocation { record, .. } => record,
        };
        match *action {
            TraceAction::PushFrame { .. } => {
                let previous = self.value(ScalarType::DataAddress)?;
                self.emit(block, Opcode::TraceTlsLoad { out: previous })?;
                self.emit(
                    block,
                    Opcode::TraceRecordStore {
                        record,
                        field: TraceRecordField::Previous,
                        value: previous,
                    },
                )?;
                self.location(
                    block,
                    record,
                    initial.ok_or(SelectedBuildError::TypeMismatch)?,
                )?;
                let address = self.value(ScalarType::DataAddress)?;
                self.emit(
                    block,
                    Opcode::ObjectAddress {
                        object: record,
                        out: address,
                    },
                )?;
                self.emit(block, Opcode::TraceTlsStore { value: address })?;
            }
            TraceAction::ReplaceLocation { location, .. } => {
                self.location(block, record, location)?;
            }
            TraceAction::PopFrame { .. } => {
                let previous = self.value(ScalarType::DataAddress)?;
                self.emit(
                    block,
                    Opcode::TraceRecordLoad {
                        record,
                        field: TraceRecordField::Previous,
                        out: previous,
                    },
                )?;
                self.emit(block, Opcode::TraceTlsStore { value: previous })?;
            }
        }
        Ok(())
    }
    fn location(
        &mut self,
        block: Block<'p>,
        record: SelectedObjectId,
        location: ArtifactId,
    ) -> Result<()> {
        let value = self.value(ScalarType::DataAddress)?;
        self.emit(
            block,
            Opcode::SymbolAddress {
                symbol: location,
                out: value,
            },
        )?;
        self.emit(
            block,
            Opcode::TraceRecordStore {
                record,
                field: TraceRecordField::Location,
                value,
            },
        )
    }
}

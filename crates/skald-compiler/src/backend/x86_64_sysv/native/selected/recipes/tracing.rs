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
                let tls = self.tls(block)?;
                let previous = self.trace_load(block, tls, None)?;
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
                self.emit(
                    block,
                    Opcode::TraceStore {
                        address: tls,
                        value: address,
                        record: None,
                    },
                )?;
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
                let tls = self.tls(block)?;
                self.emit(
                    block,
                    Opcode::TraceStore {
                        address: tls,
                        value: previous,
                        record: None,
                    },
                )?;
            }
        }
        Ok(())
    }
    fn tls(&mut self, block: Block<'p>) -> Result<ValueRef> {
        let out = self.value(ScalarType::DataAddress)?;
        self.emit(block, Opcode::TlsAddress { out })?;
        Ok(out)
    }
    fn trace_load(
        &mut self,
        block: Block<'p>,
        address: ValueRef,
        record: Option<SelectedObjectId>,
    ) -> Result<ValueRef> {
        let out = self.value(ScalarType::DataAddress)?;
        self.emit(
            block,
            Opcode::TraceLoad {
                address,
                out,
                record,
            },
        )?;
        Ok(out)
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

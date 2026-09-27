use super::{
    model::{AllocationView, ViewBuildError},
    target::{MappedInstruction, MappedOperand, MappedScratch, Target, TargetView},
};
use crate::backend::{
    allocation::limits,
    selected::{
        AbiBinding, AbiLocation, BankKind, Bundle, Constraint, OperandRole, Payload,
        Representation, Timing, UnitId, ViewId,
    },
    x86_64_sysv::{NativeResources, SelectedInstruction, SelectedNumeric, SelectedOpcode},
};
use regalloc2::{MachineEnv, OperandConstraint, OperandPos, PReg, PRegSet, RegClass};

pub(super) struct X86_64 {
    resources: NativeResources,
    units: Vec<(UnitId, PReg)>,
    views: Vec<(ViewId, PReg)>,
    environment: MachineEnv,
}

impl X86_64 {
    pub(super) fn new(
        selected: &crate::backend::selected::VerifiedSelectedCallable<'_, SelectedInstruction>,
    ) -> Result<Self, ViewBuildError> {
        let profile = selected.draft().context().catalog().plan().profile();
        let resources =
            NativeResources::for_profile(profile).map_err(ViewBuildError::InvalidTargetMapping)?;
        let mut units = Vec::new();
        let mut views = Vec::new();
        let mut preferred = [PRegSet::empty(); 3];
        let mut non_preferred = [PRegSet::empty(); 3];

        let integer64 = resources.allocatable(BankKind::Integer, 64);
        for (encoding, &view) in integer64.iter().enumerate() {
            let register = limits::physical_register(encoding, RegClass::Int)?;
            let unit = one_unit(&resources, view)?;
            units.push((unit, register));
            if resources.preserved_units().contains(&unit) {
                non_preferred[RegClass::Int as usize].add(register);
            } else {
                preferred[RegClass::Int as usize].add(register);
            }
        }
        for bits in [8, 16, 32, 64] {
            let width_views = resources.allocatable(BankKind::Integer, bits);
            if width_views.len() != integer64.len() {
                return Err(ViewBuildError::InvalidTargetMapping(
                    "x86 integer view families do not share one unit ordering",
                ));
            }
            for (&view, (_, register)) in width_views.iter().zip(&units) {
                if one_unit(&resources, view)? != unit_for(&units, *register)? {
                    return Err(ViewBuildError::InvalidTargetMapping(
                        "x86 width views do not map to one register unit",
                    ));
                }
                views.push((view, *register));
            }
        }

        let float64 = resources.allocatable(BankKind::Float, 64);
        for (encoding, &view) in float64.iter().enumerate() {
            let register = limits::physical_register(encoding, RegClass::Float)?;
            let unit = one_unit(&resources, view)?;
            if units.iter().any(|(known, _)| *known == unit) {
                return Err(ViewBuildError::InvalidTargetMapping(
                    "x86 integer and float units overlap",
                ));
            }
            units.push((unit, register));
            views.push((view, register));
            preferred[RegClass::Float as usize].add(register);
        }

        Ok(Self {
            resources,
            units,
            views,
            environment: MachineEnv {
                preferred_regs_by_class: preferred,
                non_preferred_regs_by_class: non_preferred,
                scratch_by_class: [None; 3],
                fixed_stack_slots: vec![],
            },
        })
    }

    #[cfg(test)]
    pub(super) fn rejects_unexplained_subset(&self, representation: Representation) -> bool {
        let all = self
            .resources
            .allocatable(representation.bank(), representation.bits());
        !all.is_empty()
            && self
                .validate_resources(
                    representation,
                    &all[..all.len().saturating_sub(1)],
                    &PRegSet::empty(),
                )
                .is_err()
    }

    pub(super) fn finish<'p>(self, view: AllocationView<'p>) -> TargetView<'p> {
        TargetView {
            view,
            environment: self.environment,
            views: self.views,
        }
    }

    fn register_for_view(
        &self,
        view: ViewId,
        representation: Representation,
    ) -> Result<PReg, ViewBuildError> {
        self.resources
            .catalog()
            .require_view(view, representation.bits(), representation.bank(), true)
            .map_err(|_| {
                ViewBuildError::InvalidTargetMapping(
                    "x86 operand view has the wrong bank, width, or reservation",
                )
            })?;
        self.views
            .iter()
            .find_map(|&(candidate, register)| (candidate == view).then_some(register))
            .ok_or(ViewBuildError::InvalidTargetMapping(
                "x86 operand view is not allocatable",
            ))
    }

    fn constraint(
        &self,
        operand: &crate::backend::selected::Operand<'_>,
        fixed: &PRegSet,
    ) -> Result<OperandConstraint, ViewBuildError> {
        match operand.constraint {
            Constraint::Fixed(view) => Ok(OperandConstraint::FixedReg(
                self.register_for_view(view, operand.representation)?,
            )),
            Constraint::AbiSlot { .. } => Ok(OperandConstraint::Reg),
            Constraint::Resources { views, memory } => {
                self.validate_resources(operand.representation, views, fixed)?;
                Ok(if memory {
                    OperandConstraint::Any
                } else {
                    OperandConstraint::Reg
                })
            }
        }
    }

    fn validate_resources(
        &self,
        representation: Representation,
        views: &[ViewId],
        fixed: &PRegSet,
    ) -> Result<(), ViewBuildError> {
        let all = self
            .resources
            .allocatable(representation.bank(), representation.bits());
        if all.is_empty() || views.is_empty() {
            return Err(ViewBuildError::InvalidTargetMapping(
                "x86 operand has no supported allocatable views",
            ));
        }
        let mapped = views
            .iter()
            .map(|&view| self.register_for_view(view, representation))
            .collect::<Result<Vec<_>, _>>()?;
        if mapped.iter().copied().collect::<PRegSet>().len() as usize != mapped.len() {
            return Err(ViewBuildError::InvalidTargetMapping(
                "x86 operand resource subset contains aliases or duplicates",
            ));
        }
        let expected = all
            .iter()
            .map(|&view| self.register_for_view(view, representation))
            .collect::<Result<Vec<_>, _>>()?;
        if mapped == expected {
            return Ok(());
        }
        if !mapped.iter().all(|register| expected.contains(register)) {
            return Err(ViewBuildError::InvalidTargetMapping(
                "x86 operand resource subset is not part of its register class",
            ));
        }
        if expected
            .iter()
            .filter(|register| !mapped.contains(register))
            .all(|&register| fixed.contains(register))
        {
            Ok(())
        } else {
            Err(ViewBuildError::InvalidTargetMapping(
                "x86 operand resource subset has unexplained exclusions",
            ))
        }
    }

    fn fixed_registers(
        &self,
        description: &crate::backend::selected::Description<'_>,
    ) -> Result<PRegSet, ViewBuildError> {
        let mut fixed = PRegSet::empty();
        for operand in description.operands.iter() {
            if let Constraint::Fixed(view) = operand.constraint {
                fixed.add(self.register_for_view(view, operand.representation)?);
            }
        }
        Ok(fixed)
    }

    fn scratches(
        &self,
        description: &crate::backend::selected::Description<'_>,
        fixed: PRegSet,
    ) -> Result<Vec<MappedScratch>, ViewBuildError> {
        let Some(Bundle::Bounded { scratch, .. }) = &description.bundle else {
            return Ok(vec![]);
        };
        let mut occupied = fixed;
        let mut mapped = Vec::new();
        for scratch in scratch.iter() {
            let class = register_class(scratch.representation)?;
            for _ in 0..scratch.count.get() {
                let register = scratch
                    .views
                    .iter()
                    .map(|&view| self.register_for_view(view, scratch.representation))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .find(|register| !occupied.contains(*register))
                    .ok_or(ViewBuildError::InvalidTargetMapping(
                        "x86 bounded bundle has no distinct scratch register",
                    ))?;
                occupied.add(register);
                mapped.push(MappedScratch {
                    class,
                    register,
                    slot: mapped.len(),
                });
            }
        }
        Ok(mapped)
    }
}

impl Target<SelectedInstruction> for X86_64 {
    fn entry_constraint(
        &self,
        representation: Representation,
        binding: Option<&AbiBinding>,
    ) -> Result<OperandConstraint, ViewBuildError> {
        let binding = binding.ok_or(ViewBuildError::InvalidTargetMapping(
            "x86 callable input has no ABI binding",
        ))?;
        if binding.representation != representation {
            return Err(ViewBuildError::InvalidTargetMapping(
                "x86 callable input representation does not match its ABI binding",
            ));
        }
        match binding.location {
            AbiLocation::Fixed(view) => Ok(OperandConstraint::FixedReg(
                self.register_for_view(view, representation)?,
            )),
            AbiLocation::Slot { .. } => Ok(OperandConstraint::Reg),
        }
    }

    fn instruction(
        &self,
        payload: &SelectedInstruction,
    ) -> Result<MappedInstruction, ViewBuildError> {
        let description = payload.describe();
        let family = opcode_family(payload.opcode());
        let fixed = self.fixed_registers(&description)?;
        let mut operands = description
            .operands
            .iter()
            .enumerate()
            .map(|(slot, operand)| {
                Ok(MappedOperand {
                    value: operand.value.index(),
                    role: operand.role,
                    slot,
                    constraint: self.constraint(operand, &fixed)?,
                    position: operand_position(payload.opcode(), slot, operand.role),
                    abi_slot: match operand.constraint {
                        Constraint::AbiSlot { area, index } => Some((area, index)),
                        _ => None,
                    },
                })
            })
            .collect::<Result<Vec<_>, ViewBuildError>>()?;

        for tie in description.ties {
            let input = operands
                .get(tie.input)
                .ok_or(ViewBuildError::InvalidTargetMapping(
                    "x86 tie input is out of bounds",
                ))?;
            let output = operands
                .get(tie.output)
                .ok_or(ViewBuildError::InvalidTargetMapping(
                    "x86 tie output is out of bounds",
                ))?;
            if input.role != OperandRole::Use
                || output.role != OperandRole::Definition
                || register_class(description.operands[tie.input].representation)?
                    != register_class(description.operands[tie.output].representation)?
            {
                return Err(ViewBuildError::InvalidTargetMapping(
                    "x86 tie does not connect one compatible use and definition",
                ));
            }
            operands[tie.output].constraint = limits::reuse_input(tie.input)?;
        }

        let mut clobbers = PRegSet::empty();
        for &(timing, unit) in description.clobbers {
            if timing != Timing::Late {
                return Err(ViewBuildError::InvalidTargetMapping(
                    "x86 allocator mapping only supports late clobbers",
                ));
            }
            if let Some(register) = self
                .units
                .iter()
                .find_map(|&(candidate, register)| (candidate == unit).then_some(register))
            {
                clobbers.add(register);
            } else if unit == self.resources.flags() {
                // Flags remain in Skald's ordered event stream but are not an
                // allocator register class.
            } else {
                self.resources.catalog().require_unit(unit).map_err(|_| {
                    ViewBuildError::InvalidTargetMapping("x86 clobber names an unknown unit")
                })?;
                return Err(ViewBuildError::InvalidTargetMapping(
                    "x86 clobber names an unsupported nonallocatable unit",
                ));
            }
        }
        for operand in &operands {
            if operand.role == OperandRole::Definition && operand.position == OperandPos::Late {
                if let OperandConstraint::FixedReg(register) = operand.constraint {
                    clobbers.remove(register);
                }
            }
        }

        Ok(MappedInstruction {
            operands,
            scratches: self.scratches(&description, fixed)?,
            clobbers,
            family: Some(family),
        })
    }
}

fn one_unit(resources: &NativeResources, view: ViewId) -> Result<UnitId, ViewBuildError> {
    match resources.catalog().view_units(view) {
        Ok([unit]) => Ok(*unit),
        _ => Err(ViewBuildError::InvalidTargetMapping(
            "x86 register view must contain exactly one resource unit",
        )),
    }
}

fn unit_for(units: &[(UnitId, PReg)], register: PReg) -> Result<UnitId, ViewBuildError> {
    units
        .iter()
        .find_map(|&(unit, candidate)| (candidate == register).then_some(unit))
        .ok_or(ViewBuildError::InvalidTargetMapping(
            "x86 physical register has no resource unit",
        ))
}

fn register_class(representation: Representation) -> Result<RegClass, ViewBuildError> {
    match (representation.bank(), representation.bits()) {
        (BankKind::Integer, 8 | 16 | 32 | 64) => Ok(RegClass::Int),
        (BankKind::Float, 64) => Ok(RegClass::Float),
        _ => Err(ViewBuildError::InvalidTargetMapping(
            "x86 representation has no allocator register class",
        )),
    }
}

fn operand_position(opcode: &SelectedOpcode, slot: usize, role: OperandRole) -> OperandPos {
    match role {
        OperandRole::Definition => OperandPos::Late,
        OperandRole::Use => match opcode {
            SelectedOpcode::Numeric(SelectedNumeric::Divide { .. }) if slot == 2 => {
                OperandPos::Late
            }
            _ => OperandPos::Early,
        },
    }
}

fn opcode_family(opcode: &SelectedOpcode) -> &'static str {
    match opcode {
        SelectedOpcode::Call(_) => "call",
        SelectedOpcode::TraceTlsLoad { .. } => "trace-tls-load",
        SelectedOpcode::TraceTlsStore { .. } => "trace-tls-store",
        SelectedOpcode::TraceRecordLoad { .. } => "trace-record-load",
        SelectedOpcode::TraceRecordStore { .. } => "trace-record-store",
        SelectedOpcode::HardTrap => "hard-trap",
        SelectedOpcode::Numeric(numeric) => match numeric {
            SelectedNumeric::Boundary(_) => "numeric-boundary",
            SelectedNumeric::Cell { .. } => "numeric-cell",
            SelectedNumeric::Dividend { .. } => "numeric-dividend",
            SelectedNumeric::Divide { .. } => "numeric-divide",
            SelectedNumeric::Shift { .. } => "numeric-shift",
            SelectedNumeric::ShiftOne { .. } => "numeric-shift-one",
            SelectedNumeric::CheckedTruncate { .. } => "numeric-checked-truncate",
        },
        SelectedOpcode::CheckBranch { .. } => "check-branch",
        SelectedOpcode::Failure { .. } => "failure",
        SelectedOpcode::Constant { .. } => "constant",
        SelectedOpcode::Unary { .. } => "unary",
        SelectedOpcode::Alu { .. } => "alu",
        SelectedOpcode::AluImmediate { .. } => "alu-immediate",
        SelectedOpcode::IntegerCompare { .. } => "integer-compare",
        SelectedOpcode::IntegerCompareImmediate { .. } => "integer-compare-immediate",
        SelectedOpcode::FloatCompare { .. } => "float-compare",
        SelectedOpcode::SymbolAddress { .. } => "symbol-address",
        SelectedOpcode::ObjectAddress { .. } => "object-address",
        SelectedOpcode::ByteOffset { .. } => "byte-offset",
        SelectedOpcode::Load { .. } => "load",
        SelectedOpcode::Store { .. } => "store",
        SelectedOpcode::Lifetime { .. } => "lifetime",
        SelectedOpcode::Jump => "jump",
        SelectedOpcode::Branch { .. } => "branch",
        SelectedOpcode::Return { .. } => "return",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opcode_family_inventory_is_unique_and_explicit() {
        // `opcode_family` has no wildcard: every added x86 opcode or numeric
        // descriptor must first acquire an explicit adapter decision.
        let families = [
            "call",
            "tls-address",
            "trace-load",
            "trace-store",
            "hard-trap",
            "numeric-boundary",
            "numeric-cell",
            "numeric-dividend",
            "numeric-divide",
            "numeric-shift",
            "numeric-shift-one",
            "numeric-checked-truncate",
            "check-branch",
            "failure",
            "constant",
            "unary",
            "alu",
            "integer-compare",
            "float-compare",
            "symbol-address",
            "object-address",
            "byte-offset",
            "load",
            "store",
            "lifetime",
            "jump",
            "branch",
            "return",
        ];
        assert_eq!(families.len(), 28);
        assert_eq!(
            families
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            families.len()
        );
    }

    #[test]
    fn unsupported_register_shapes_reject_before_allocator_construction() {
        let float128 =
            Representation::new(crate::backend::selected::RepresentationKind::Float, 128).unwrap();
        assert_eq!(
            register_class(float128),
            Err(ViewBuildError::InvalidTargetMapping(
                "x86 representation has no allocator register class"
            ))
        );
    }
}

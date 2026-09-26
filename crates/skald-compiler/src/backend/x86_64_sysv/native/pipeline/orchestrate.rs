use super::super::selected::{discover_requests, select, selection_context};
use super::{
    super::{
        placement::{check_native_allocation, produce_native_allocation, NativePlacementPolicy},
        *,
    },
    NativePipelineError,
};
use crate::backend::{
    lir::TargetDeclarations,
    lowering::lower_program_with,
    planning::{plan_program, PlannedProgram},
    selected::SelectedProgramBuilder,
    BackendInput, BackendObserver, BackendReportPhase, LowLevelCheckpointLabel,
    LowLevelInspectionRequest, LowLevelInspectionSession, LowLevelInspectionStage, Unobserved,
};
use std::collections::{BTreeMap, BTreeSet};

use super::profile::NativePipelineProfile;
#[cfg(test)]
use super::profile::Phase;
#[cfg(test)]
use crate::backend::lowering::lower_program_with_profile;
#[cfg(test)]
use std::time::{Duration, Instant};

/// Compile one wholly planned final-MIR program through the native phases.
pub(in crate::backend) fn compile_native_pipeline(
    input: BackendInput<'_>,
) -> Result<String, NativePipelineError> {
    let mut observer = Unobserved;
    compile(
        input,
        &mut observer,
        None,
        NativePlacementPolicy::production(),
    )
}

pub(in crate::backend) fn compile_native_pipeline_observed(
    input: BackendInput<'_>,
    observer: &mut dyn BackendObserver,
    inspection: Option<LowLevelInspectionRequest<'_>>,
) -> Result<String, NativePipelineError> {
    compile(
        input,
        observer,
        inspection,
        NativePlacementPolicy::production(),
    )
}

fn compile(
    input: BackendInput<'_>,
    observer: &mut dyn BackendObserver,
    inspection: Option<LowLevelInspectionRequest<'_>>,
    placement_policy: NativePlacementPolicy,
) -> Result<String, NativePipelineError> {
    let planned = super::reporting::phase(
        observer,
        BackendReportPhase::LowLevelPlanning,
        |_| plan_program(input).map_err(NativePipelineError::planning),
        super::reporting::planning,
    )?;
    let mut inspection = inspection.map(LowLevelInspectionSession::new);
    compile_planned_impl(&planned, &mut inspection, None, observer, placement_policy)
}

#[cfg(test)]
pub(super) fn compile_native_pipeline_profiled(
    input: BackendInput<'_>,
) -> Result<(String, NativePipelineProfile), NativePipelineError> {
    let total = Instant::now();
    let mut profile = NativePipelineProfile::default();
    let mut observer = Unobserved;
    let started = Instant::now();
    let planned = plan_program(input).map_err(NativePipelineError::planning)?;
    profile.add(Phase::Planning, started.elapsed());
    let mut inspection = None;
    let assembly = compile_planned_impl(
        &planned,
        &mut inspection,
        Some(&mut profile),
        &mut observer,
        NativePlacementPolicy::production(),
    )?;
    profile.total = total.elapsed();
    Ok((assembly, profile))
}

#[cfg(test)]
pub(super) fn compile_planned_observed(
    planned: &PlannedProgram<'_>,
    inspection: Option<LowLevelInspectionRequest<'_>>,
    observer: &mut dyn BackendObserver,
) -> Result<String, NativePipelineError> {
    let mut inspection = inspection.map(LowLevelInspectionSession::new);
    compile_planned_impl(
        planned,
        &mut inspection,
        None,
        observer,
        NativePlacementPolicy::Baseline,
    )
}

#[cfg(test)]
pub(super) fn compile_native_pipeline_allocation_pilot(
    input: BackendInput<'_>,
) -> Result<String, NativePipelineError> {
    let mut observer = Unobserved;
    compile(
        input,
        &mut observer,
        None,
        NativePlacementPolicy::AllocationPilot,
    )
}

#[cfg(test)]
pub(super) fn compile_native_pipeline_allocation_pilot_observed(
    input: BackendInput<'_>,
    observer: &mut dyn BackendObserver,
    inspection: Option<LowLevelInspectionRequest<'_>>,
) -> Result<String, NativePipelineError> {
    compile(
        input,
        observer,
        inspection,
        NativePlacementPolicy::AllocationPilot,
    )
}

fn compile_planned_impl<'plan, 'inspection>(
    planned: &'plan PlannedProgram<'_>,
    inspection: &mut Option<LowLevelInspectionSession<'inspection>>,
    #[allow(unused_variables, unused_mut)] mut profile: Option<&mut NativePipelineProfile>,
    observer: &mut dyn BackendObserver,
    placement_policy: NativePlacementPolicy,
) -> Result<String, NativePipelineError> {
    // Discovery receipts never certify the executable pass. Selection repeats
    // the pure request rule after this catalog has been frozen.
    let mut requests = BTreeSet::new();
    let mut discover = |lower: crate::backend::lir::VerifiedCallable<'plan>| {
        let callable = lower.receipt().owner().key();
        requests.extend(
            discover_requests(&lower)
                .map_err(|error| NativePipelineError::selection_for(error, callable))?,
        );
        Ok::<(), NativePipelineError>(())
    };
    let discovery_program = super::reporting::phase(
        observer,
        BackendReportPhase::LirLowering,
        |_| {
            #[cfg(test)]
            if profile.is_some() {
                let mut elapsed = Duration::ZERO;
                let result = lower_program_with_profile(planned, &mut discover, &mut elapsed)?;
                profile
                    .as_deref_mut()
                    .expect("profile requested")
                    .add(Phase::DiscoveryLowering, elapsed);
                return Ok(result);
            }
            lower_program_with(planned, &mut discover)
        },
        super::reporting::program,
    )?;
    drop(discovery_program);
    let plan = planned.plan().view();
    super::reporting::phase(
        observer,
        BackendReportPhase::LirLowering,
        |_| {
            for request in requests {
                let request_id = plan
                    .artifact_id(request)
                    .map_err(|error| NativePipelineError::discovery(error.into()))?;
                plan.artifact(request_id, request.category())
                    .map_err(|error| NativePipelineError::discovery(error.into()))?;
            }
            Ok::<_, NativePipelineError>(())
        },
        |_| Vec::new(),
    )?;
    // The planned program needs no target-local constants or thunks yet.
    let catalog = super::reporting::phase(
        observer,
        BackendReportPhase::LirLowering,
        |_| {
            TargetDeclarations::new(plan)
                .freeze()
                .map_err(NativePipelineError::discovery)
        },
        |_| Vec::new(),
    )?;
    let context = super::reporting::phase(
        observer,
        BackendReportPhase::InstructionSelection,
        |_| selection_context(&catalog).map_err(NativePipelineError::abi),
        |_| Vec::new(),
    )?;
    let symbols = planned
        .program()
        .external_links
        .iter()
        .map(|link| (link.id, link.symbol.clone()))
        .collect::<BTreeMap<_, _>>();
    let mut selected_program = SelectedProgramBuilder::new(&context);
    let mut physical_program = super::reporting::phase(
        observer,
        BackendReportPhase::ProgramEmission,
        |_| {
            PhysicalProgramBuilder::temporary_with_external_symbols(&context, symbols)
                .map_err(NativePipelineError::program_closure)
        },
        |_| Vec::new(),
    )?;

    #[cfg(test)]
    let profiled = profile.is_some();
    let lower_details = observer.details_enabled();
    let (lower_program, _) = super::reporting::phase(
        observer,
        BackendReportPhase::LirLowering,
        |observer| {
            let mut lower_metrics = super::reporting::LoweredMetrics::default();
            let mut consume = |lower: crate::backend::lir::VerifiedCallable<'plan>| {
                let callable = lower.receipt().owner().key();
                inspect(
                    inspection,
                    LowLevelCheckpointLabel::LoweredCallable,
                    |out, include_context| lower.dump_presentation(out, include_context),
                )?;
                if lower_details {
                    lower_metrics.observe(&lower);
                }
                let selected = super::reporting::phase(
                    observer,
                    BackendReportPhase::InstructionSelection,
                    |_| {
                        #[cfg(test)]
                        let selected = measured(&mut profile, Phase::Selection, || {
                            select(&context, &lower).map_err(|error| {
                                NativePipelineError::selection_for(error, callable)
                            })
                        })?;
                        #[cfg(not(test))]
                        let selected = select(&context, &lower)
                            .map_err(|error| NativePipelineError::selection_for(error, callable))?;
                        inspect(
                            inspection,
                            LowLevelCheckpointLabel::SelectedCallable,
                            |out, include_context| selected.dump_presentation(out, include_context),
                        )?;
                        #[cfg(test)]
                        measured(&mut profile, Phase::Publication, || {
                            selected_program
                                .complete(&selected, &selected.receipt())
                                .map_err(|error| {
                                    NativePipelineError::selected_closure_for(error, callable)
                                })
                        })?;
                        #[cfg(not(test))]
                        selected_program
                            .complete(&selected, &selected.receipt())
                            .map_err(|error| {
                                NativePipelineError::selected_closure_for(error, callable)
                            })?;
                        Ok::<_, NativePipelineError>(selected)
                    },
                    |selected| super::reporting::selected(selected, &lower),
                )?;

                let placement_details = observer.details_enabled();
                let allocation_inspection = inspection
                    .as_ref()
                    .is_some_and(|session| session.requests(LowLevelInspectionStage::Allocation));
                let (placement, _) = if placement_policy == NativePlacementPolicy::AllocationPilot {
                    let pilot = super::reporting::phase(
                        observer,
                        BackendReportPhase::RegisterAllocation,
                        |_| {
                            produce_native_allocation(
                                &selected,
                                placement_details || allocation_inspection,
                            )
                            .map_err(|error| NativePipelineError::allocation_for(error, callable))
                        },
                        |pilot| {
                            pilot
                                .report
                                .as_ref()
                                .map(super::reporting::allocation)
                                .unwrap_or_default()
                        },
                    )?;
                    if let Some(report) = &pilot.report {
                        inspect(inspection, LowLevelCheckpointLabel::Allocation, |out, _| {
                            report.write_to(out)
                        })?;
                    }
                    super::reporting::phase(
                        observer,
                        BackendReportPhase::PlacementChecking,
                        |_| {
                            check_native_allocation(pilot).map_err(|error| {
                                NativePipelineError::allocation_for(error, callable)
                            })
                        },
                        |checked| {
                            let mut observed = super::reporting::placement(
                                &checked.placement,
                                checked.metrics.as_ref(),
                            );
                            if let Some(report) = &checked.report {
                                observed.extend(super::reporting::allocation_checking(report));
                            }
                            observed
                        },
                    )
                    .map(|checked| (checked.placement, ()))?
                } else {
                    super::reporting::phase(
                        observer,
                        BackendReportPhase::PlacementChecking,
                        |_| {
                            #[cfg(test)]
                            let result = if profile.is_some() {
                                let (placement, measurement) =
                                    place_native_baseline_profiled(&selected).map_err(|error| {
                                        NativePipelineError::placement_for(error, callable)
                                    })?;
                                let metrics = measurement.check.clone();
                                profile
                                    .as_deref_mut()
                                    .expect("profile requested")
                                    .placements
                                    .push(measurement);
                                (placement, Some(metrics))
                            } else if placement_details {
                                let (placement, metrics) =
                                    place_native_baseline_with_metrics(&selected).map_err(
                                        |error| NativePipelineError::placement_for(error, callable),
                                    )?;
                                (placement, Some(metrics))
                            } else {
                                place_native_baseline(&selected)
                                    .map(|placement| (placement, None))
                                    .map_err(|error| {
                                        NativePipelineError::placement_for(error, callable)
                                    })?
                            };
                            #[cfg(not(test))]
                            let result = if placement_details {
                                let (placement, metrics) =
                                    place_native_baseline_with_metrics(&selected).map_err(
                                        |error| NativePipelineError::placement_for(error, callable),
                                    )?;
                                (placement, Some(metrics))
                            } else {
                                place_native_baseline(&selected)
                                    .map(|placement| (placement, None))
                                    .map_err(|error| {
                                        NativePipelineError::placement_for(error, callable)
                                    })?
                            };
                            Ok::<_, NativePipelineError>(result)
                        },
                        |(placement, metrics)| {
                            super::reporting::placement(placement, metrics.as_ref())
                        },
                    )
                    .map(|(placement, _)| (placement, ()))?
                };
                inspect(
                    inspection,
                    LowLevelCheckpointLabel::Placement,
                    |out, include_context| placement.dump_presentation(out, include_context),
                )?;

                let frame = super::reporting::phase(
                    observer,
                    BackendReportPhase::FramePlanning,
                    |_| {
                        #[cfg(test)]
                        let frame = measured(&mut profile, Phase::FramePlanning, || {
                            plan_native_frame(&placement)
                                .map_err(|error| NativePipelineError::frame_for(error, callable))
                        })?;
                        #[cfg(not(test))]
                        let frame = plan_native_frame(&placement)
                            .map_err(|error| NativePipelineError::frame_for(error, callable))?;
                        inspect(
                            inspection,
                            LowLevelCheckpointLabel::Frame,
                            |out, include_context| frame.dump_presentation(out, include_context),
                        )?;
                        Ok::<_, NativePipelineError>(frame)
                    },
                    super::reporting::frame,
                )?;

                let physical = super::reporting::phase(
                    observer,
                    BackendReportPhase::PhysicalRealization,
                    |_| {
                        #[cfg(test)]
                        let physical = measured(&mut profile, Phase::RealizationChecking, || {
                            let draft =
                                realize_native(&selected, &placement, &frame).map_err(|error| {
                                    NativePipelineError::realization_for(error, callable)
                                })?;
                            check_native_physical(draft, &selected, &placement, &frame)
                                .map_err(NativePipelineError::physical)
                        })?;
                        #[cfg(not(test))]
                        let physical = {
                            let draft =
                                realize_native(&selected, &placement, &frame).map_err(|error| {
                                    NativePipelineError::realization_for(error, callable)
                                })?;
                            check_native_physical(draft, &selected, &placement, &frame)
                                .map_err(NativePipelineError::physical)
                        }?;
                        inspect(
                            inspection,
                            LowLevelCheckpointLabel::Physical,
                            |out, include_context| {
                                physical.inspect_presentation(out, include_context)
                            },
                        )?;
                        Ok::<_, NativePipelineError>(physical)
                    },
                    super::reporting::physical,
                )?;
                super::reporting::phase(
                    observer,
                    BackendReportPhase::ProgramEmission,
                    |_| {
                        #[cfg(test)]
                        return measured(&mut profile, Phase::Publication, || {
                            physical_program.complete(&physical).map_err(|error| {
                                NativePipelineError::program_closure_for(error, callable)
                            })
                        });
                        #[cfg(not(test))]
                        physical_program.complete(&physical).map_err(|error| {
                            NativePipelineError::program_closure_for(error, callable)
                        })
                    },
                    |_| Vec::new(),
                )
            };
            #[cfg(test)]
            let mut executable_lowering = Duration::ZERO;
            #[cfg(test)]
            let lower_program = if profiled {
                lower_program_with_profile(planned, &mut consume, &mut executable_lowering)?
            } else {
                lower_program_with(planned, &mut consume)?
            };
            #[cfg(not(test))]
            let lower_program = lower_program_with(planned, &mut consume)?;
            #[cfg(test)]
            if profiled {
                profile
                    .as_deref_mut()
                    .expect("profile requested")
                    .add(Phase::ExecutableLowering, executable_lowering);
            }
            inspect(
                inspection,
                LowLevelCheckpointLabel::LoweredProgram,
                |out, include_context| {
                    lower_program.dump_inventory_presentation(out, include_context)
                },
            )?;
            Ok::<_, NativePipelineError>((lower_program, lower_metrics))
        },
        |(_, metrics)| metrics.report(),
    )?;
    let selected_program = super::reporting::phase(
        observer,
        BackendReportPhase::InstructionSelection,
        |_| {
            #[cfg(test)]
            let selected_program = measured(&mut profile, Phase::Publication, || {
                selected_program
                    .finish(&lower_program)
                    .map_err(NativePipelineError::selected_closure)
            })?;
            #[cfg(not(test))]
            let selected_program = selected_program
                .finish(&lower_program)
                .map_err(NativePipelineError::selected_closure)?;
            inspect(
                inspection,
                LowLevelCheckpointLabel::SelectedProgram,
                |out, include_context| {
                    selected_program.dump_inventory_presentation(out, include_context)
                },
            )?;
            Ok::<_, NativePipelineError>(selected_program)
        },
        |_| Vec::new(),
    )?;
    super::reporting::phase(
        observer,
        BackendReportPhase::ProgramEmission,
        |_| {
            #[cfg(test)]
            return measured(&mut profile, Phase::Publication, || {
                physical_program
                    .finish(&selected_program)
                    .map(|assembly| assembly.into_string())
                    .map_err(NativePipelineError::program_closure)
            });
            #[cfg(not(test))]
            physical_program
                .finish(&selected_program)
                .map(|assembly| assembly.into_string())
                .map_err(NativePipelineError::program_closure)
        },
        |assembly| super::reporting::assembly(assembly),
    )
}

#[cfg(test)]
fn measured<T>(
    profile: &mut Option<&mut NativePipelineProfile>,
    phase: Phase,
    operation: impl FnOnce() -> T,
) -> T {
    let Some(profile) = profile.as_deref_mut() else {
        return operation();
    };
    let started = Instant::now();
    let result = operation();
    profile.add(phase, started.elapsed());
    result
}

fn inspect(
    inspection: &mut Option<LowLevelInspectionSession<'_>>,
    label: LowLevelCheckpointLabel,
    render: impl Fn(&mut dyn std::fmt::Write, bool) -> std::fmt::Result,
) -> Result<(), NativePipelineError> {
    if let Some(inspection) = inspection {
        inspection
            .inspect(label, render)
            .map_err(NativePipelineError::observation)?;
    }
    Ok(())
}

use super::super::{
    place_native_allocation, plan_native_frame, realize_native,
    selected::{select, selection_context},
};
use super::model::*;
use crate::backend::{
    frame::{plan_frame, FramePolicy, ReturnAddress},
    lir::TargetDeclarations,
    lowering::lower_program,
    planning::plan_program,
    selected::SelectedProgramBuilder,
    BackendInput,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
enum StoreFailure {
    Write,
    Read,
    Remove,
}
struct FailingStore {
    failure: StoreFailure,
    fragments: BTreeMap<crate::backend::plan::LirCallableId, String>,
}
impl super::program::FragmentStore for FailingStore {
    fn write(
        &mut self,
        key: crate::backend::plan::LirCallableId,
        text: &str,
    ) -> std::io::Result<()> {
        if matches!(self.failure, StoreFailure::Write) {
            return Err(std::io::Error::other("injected write failure"));
        }
        self.fragments.insert(key, text.to_owned());
        Ok(())
    }
    fn read(&self, key: crate::backend::plan::LirCallableId) -> std::io::Result<String> {
        if matches!(self.failure, StoreFailure::Read) {
            return Err(std::io::Error::other("injected read failure"));
        }
        Ok(self.fragments[&key].clone())
    }
    fn remove(&mut self, key: crate::backend::plan::LirCallableId) -> std::io::Result<()> {
        if matches!(self.failure, StoreFailure::Remove) {
            return Err(std::io::Error::other("injected cleanup failure"));
        }
        self.fragments.remove(&key);
        Ok(())
    }
}

pub(super) fn complete(
    source: &str,
    trace: bool,
    check: impl FnMut(&PhysicalDraft<'_, '_, '_, '_>),
) {
    complete_with_policy(source, trace, false, check);
}

fn complete_with_policy(
    source: &str,
    trace: bool,
    reachable_only: bool,
    check: impl FnMut(&PhysicalDraft<'_, '_, '_, '_>),
) -> String {
    let fixture = crate::test_support::lower_source_to_complete_final_mir_with_sources(
        "physical.ska",
        source,
    );
    complete_fixture(&fixture, trace, reachable_only, check)
}

fn complete_fixture(
    fixture: &crate::test_support::FinalMirWithSources,
    trace: bool,
    reachable_only: bool,
    mut check: impl FnMut(&PhysicalDraft<'_, '_, '_, '_>),
) -> String {
    let mut input = if trace {
        BackendInput::with_runtime_trace(&fixture.mir, &fixture.sources)
    } else {
        BackendInput::without_runtime_trace(&fixture.mir)
    };
    if reachable_only {
        input = input.with_reachable_artifacts_only();
    }
    let planned = plan_program(input).unwrap();
    let catalog = TargetDeclarations::new(planned.plan().view())
        .freeze()
        .unwrap();
    let context = selection_context(&catalog).unwrap();
    let external_symbols = fixture
        .mir
        .program()
        .external_links
        .iter()
        .map(|link| (link.id, link.symbol.clone()))
        .collect::<BTreeMap<_, _>>();
    if !external_symbols.is_empty() {
        assert!(matches!(
            super::super::PhysicalProgramBuilder::temporary(&context),
            Err(super::ProgramError::MissingDefinition(
                crate::backend::plan::ArtifactId::External(_)
            ))
        ));
    }
    let display =
        super::super::super::assembly_display::AssemblyDisplayNames::project(&planned, &catalog);
    let mut selected_program = SelectedProgramBuilder::new(&context);
    let mut replacement_program = SelectedProgramBuilder::new(&context);
    let mut physical_program =
        super::super::PhysicalProgramBuilder::temporary_with_external_symbols(
            &context,
            external_symbols.clone(),
            display,
        )
        .unwrap();
    let mut wrong_parent_program =
        super::super::PhysicalProgramBuilder::temporary_with_external_symbols(
            &context,
            external_symbols.clone(),
            Default::default(),
        )
        .unwrap();
    let mut read_failure = super::program::PhysicalProgramBuilder::with_store(
        &context,
        FailingStore {
            failure: StoreFailure::Read,
            fragments: BTreeMap::new(),
        },
        external_symbols.clone(),
    );
    let mut cleanup_failure = super::program::PhysicalProgramBuilder::with_store(
        &context,
        FailingStore {
            failure: StoreFailure::Remove,
            fragments: BTreeMap::new(),
        },
        external_symbols.clone(),
    );
    let mut duplicate_checked = false;
    let mut write_failure = Some(super::program::PhysicalProgramBuilder::with_store(
        &context,
        FailingStore {
            failure: StoreFailure::Write,
            fragments: BTreeMap::new(),
        },
        external_symbols.clone(),
    ));
    let parent = lower_program(&planned, |lower| {
        let selected = select(&context, &lower).unwrap();
        selected_program
            .complete(&selected, &selected.receipt())
            .unwrap();
        let replacement = select(&context, &lower).unwrap();
        replacement_program
            .complete(&replacement, &replacement.receipt())
            .unwrap();
        let placement = place_native_allocation(&selected).unwrap();
        let frame = plan_native_frame(&placement).unwrap();
        let draft = realize_native(&selected, &placement, &frame).unwrap();
        let mut bounds = std::collections::BTreeMap::new();
        selected
            .visit::<()>(|fact| {
                use crate::backend::selected::{Bundle, Payload, SelectedFact};
                let located = match fact {
                    SelectedFact::Instruction {
                        block,
                        ordinal,
                        payload,
                    } => Some((
                        crate::backend::placement::Site::Instruction { block, ordinal },
                        payload,
                    )),
                    SelectedFact::Terminal {
                        block,
                        payload: Some(payload),
                        ..
                    } => Some((crate::backend::placement::Site::Terminal(block), payload)),
                    _ => None,
                };
                if let Some((site, payload)) = located {
                    if let Some(Bundle::Bounded { steps, .. }) = payload.describe().bundle {
                        bounds.insert(site, usize::from(steps.get()));
                    }
                }
                Ok(())
            })
            .unwrap();
        assert!(std::ptr::eq(draft.frame, &frame));
        assert_eq!(draft.entry, BlockId(0));
        assert_eq!(draft.blocks[draft.entry.0].origin, BlockOrigin::Entry);
        assert!(matches!(draft.blocks[1].origin, BlockOrigin::Selected(_)));
        assert!(draft.blocks[draft.entry.0]
            .groups
            .iter()
            .any(|g| g.origin == Origin::Prologue));
        for (index, block) in draft.blocks.iter().enumerate() {
            assert_eq!(block.id, BlockId(index));
            for group in &block.groups {
                if let Origin::Selected(site) = group.origin {
                    if let Some(bound) = bounds.get(&site) {
                        assert!(group.instructions.len() <= *bound);
                    }
                }
                for op in &group.instructions {
                    match op {
                        Instruction::Jump(target)
                        | Instruction::JumpIf {
                            destination: target,
                            ..
                        } => assert!(target.0 < draft.blocks.len()),
                        _ => {}
                    }
                }
                for dep in &group.dependencies {
                    assert!(catalog.artifact(*dep, dep.category()).is_ok());
                }
            }
        }
        let verified =
            super::verify::check_native_physical(draft, &selected, &placement, &frame).unwrap();
        physical_program.complete(&verified).unwrap();
        wrong_parent_program.complete(&verified).unwrap();
        read_failure.complete(&verified).unwrap();
        cleanup_failure.complete(&verified).unwrap();
        if let Some(mut failing) = write_failure.take() {
            assert!(matches!(
                failing.complete(&verified),
                Err(super::ProgramError::Store(_))
            ));
        }
        if !duplicate_checked {
            assert!(matches!(
                physical_program.complete(&verified),
                Err(super::ProgramError::DuplicateDefinition)
            ));
            duplicate_checked = true;
        }
        assemble(&verified);
        check(verified.body());
        let mut quiet = String::new();
        verified.inspect(&mut quiet).unwrap();
        let mut again = String::new();
        verified.inspect(&mut again).unwrap();
        assert_eq!(quiet, again);
        assert!(quiet.contains("\nentry b"));
        assert!(!quiet.contains("\nframe bytes="));
        assert!(!quiet.contains("\nassignment "));
        let receipt: super::super::PhysicalReceipt<'_> = verified.receipt();
        assert!(receipt.parent().same_snapshot(&selected.receipt()));
        let mut visits = 0;
        let mut grouped = 0;
        verified.visit(|fact| match fact {
            super::super::PhysicalFact::Entry(entry) => assert_eq!(entry, verified.body().entry.0),
            super::super::PhysicalFact::Block(id) => assert!(id < verified.body().blocks.len()),
            super::super::PhysicalFact::Group { instructions, .. } => grouped += instructions,
            super::super::PhysicalFact::Instruction(instruction) => {
                let _ = format!("{instruction:?}");
                visits += 1;
            }
        });
        assert!(visits > 0);
        assert_eq!(grouped, visits);
        let mut placement_text = String::new();
        placement
            .dump_presentation(&mut placement_text, true)
            .unwrap();
        assert!(placement_text.contains("\nassignment "));
        let mut frame_text = String::new();
        frame.dump_presentation(&mut frame_text, true).unwrap();
        assert!(frame_text.contains("\nframe bytes="));
        assert!(receipt.matches(&verified));
        assert_eq!(receipt.require_parent(&selected.receipt()), Ok(()));
        assert_eq!(receipt.references(), selected.receipt().references());
        let other = place_native_allocation(&selected).unwrap();
        assert_eq!(
            realize_native(&selected, &other, &frame).err(),
            Some(RealizeError::Frame(
                crate::backend::frame::FrameError::WrongPlacement
            ))
        );
        let another = select(&context, &lower).unwrap();
        let stale = realize_native(&selected, &placement, &frame).unwrap();
        assert_eq!(
            super::verify::check_native_physical(stale, &another, &placement, &frame)
                .err()
                .unwrap()
                .reason,
            super::verify::Reason::Provenance
        );
        assert_eq!(
            realize_native(&another, &placement, &frame).err(),
            Some(RealizeError::WrongSelected)
        );
        let unsupported = plan_frame(
            &placement,
            FramePolicy {
                alignment: 16,
                entry_remainder: 8,
                header_bytes: 8,
                incoming_base: 16,
                return_address: ReturnAddress::Stack {
                    offset: 8,
                    bytes: 8,
                },
                max_frame: i32::MAX as usize,
                direct_min: i32::MIN as i64,
                direct_max: i32::MAX as i64,
                materialization: Some((i32::MIN as i64, i32::MAX as i64, 2)),
                address_scratch_group: 0,
            },
        )
        .unwrap();
        assert_eq!(
            realize_native(&selected, &placement, &unsupported).err(),
            Some(RealizeError::Frame(
                crate::backend::frame::FrameError::InvalidPolicy
            ))
        );
        Ok(())
    })
    .unwrap();
    let selected_parent = selected_program.finish(&parent).unwrap();
    let replacement_parent = replacement_program.finish(&parent).unwrap();
    assert!(matches!(
        wrong_parent_program.finish(&replacement_parent),
        Err(super::ProgramError::Inventory(
            crate::backend::lir::ProgramError::StaleReceipt
        ))
    ));
    assert!(matches!(
        read_failure.finish(&selected_parent),
        Err(super::ProgramError::Store(_))
    ));
    assert!(matches!(
        cleanup_failure.finish(&selected_parent),
        Err(super::ProgramError::Store(_))
    ));
    let missing = super::super::PhysicalProgramBuilder::temporary_with_external_symbols(
        &context,
        external_symbols,
        Default::default(),
    )
    .unwrap();
    assert!(matches!(
        missing.finish(&selected_parent),
        Err(super::ProgramError::MissingDefinition(_))
    ));
    let assembly: super::super::VerifiedAssembly =
        physical_program.finish(&selected_parent).unwrap();
    assert!(assembly.as_str().starts_with(".intel_syntax noprefix\n"));
    let assembly = assembly.into_string();
    crate::test_support::assert_system_assembler_accepts(&assembly);
    assembly
}

#[test]
fn published_assembly_separates_labels_from_indented_instructions_and_data() {
    let assembly = complete_with_policy("fn main() -> i64 { return 7; }", false, false, |_| {});
    assert!(assembly.starts_with(".intel_syntax noprefix\n.text\n\n"));
    assert!(assembly.contains(".type main, @function\nmain:\n.Lska_main_b0:"));
    assert!(assembly.lines().any(|line| line.starts_with("    mov ")));
    assert!(assembly.lines().any(|line| line.starts_with("    .ascii ")));
    assert!(!assembly.lines().any(|line| line.starts_with("mov ")));
    assert!(!assembly.lines().any(|line| line.starts_with(".ascii ")));
}

#[test]
fn trace_metadata_integer_fields_render_as_quads() {
    let assembly = complete_with_policy(
        "fn helper() -> i64 { return 2; } fn main() -> i64 { return helper(); }",
        true,
        true,
        |_| {},
    );
    assert!(assembly.contains("# trace context: main::helper (physical.ska)\n"));
    assert!(assembly.contains("# trace location: main::helper (physical.ska:1:"));
    for (category, fields) in [("trace context", 4), ("trace location", 3)] {
        let record = assembly
            .split_once(&format!("# {category}: "))
            .expect("trace metadata is retained")
            .1
            .split("\n\n")
            .next()
            .unwrap();
        assert_eq!(
            record
                .lines()
                .filter(|line| line.starts_with("    .quad "))
                .count(),
            fields,
            "{record}"
        );
        assert!(!record.contains("    .byte "), "{record}");
    }
    crate::test_support::assert_system_assembler_accepts(&assembly);
}

fn rendered_failure_text(bytes: &[u8]) -> String {
    let text = std::str::from_utf8(bytes).expect("failure messages are printable ASCII");
    assert!(text.bytes().all(|byte| (b' '..=b'~').contains(&byte)));
    format!("    .ascii \"{text}\"\n")
}

fn symbol_before(assembly: &str, rendered: &str) -> String {
    let before = assembly
        .split_once(rendered)
        .expect("rendered initializer must be present")
        .0;
    before
        .lines()
        .rev()
        .find_map(|line| {
            line.strip_suffix(':')
                .filter(|line| line.starts_with(".Lska_data_"))
        })
        .expect("data initializer must follow its private symbol")
        .to_owned()
}

#[test]
fn physical_data_publication_obeys_artifact_policy_and_preserves_exact_bytes() {
    use crate::backend::failure::FailureMessage;

    let source = "fn divide(value: i64) -> i64 { return 8 / value; }\n\
                  fn main() -> i64 { return divide(2); }";
    let required = rendered_failure_text(FailureMessage::IntegerDivisionByZero.bytes());
    let unused = rendered_failure_text(FailureMessage::ArrayIndexOutOfBounds.bytes());
    let complete = complete_with_policy(source, false, false, |_| {});
    assert!(complete.contains(&required));
    assert!(complete.contains(&unused));
    let complete_symbol = symbol_before(&complete, &required);

    for trace in [false, true] {
        let reachable = complete_with_policy(source, trace, true, |_| {});
        assert!(reachable.contains(&required));
        assert!(!reachable.contains(&unused));
        assert_eq!(symbol_before(&reachable, &required), complete_symbol);
        assert_eq!(reachable, complete_with_policy(source, trace, true, |_| {}));
    }
}

#[test]
fn entry_first_layout_preserves_cfg_and_elides_verified_fallthrough_branches() {
    let source = "fn numeric(a:i64,b:i64,c:u64,x:f64)->i64{\
                  var d:i64=a/b;if(a<b){return d;}\
                  var v:i64=a<<c;return d+v+(i64)x;}\
                  fn main()->i64{return numeric(-9,2,1u,3.5);}";
    let mut explicit_jumps = 0;
    let mut next_jumps = 0;
    let mut inverted_pairs = 0;
    let mut inverted_equal_pairs = 0;
    let mut non_next_jumps = 0;
    let mut forward_blocks = 0;
    let mut returns = 0;
    let assembly = complete_with_policy(source, false, true, |draft| {
        assert_eq!(draft.entry, BlockId(0));
        assert_eq!(draft.blocks[0].origin, BlockOrigin::Entry);
        assert!(matches!(draft.blocks[1].origin, BlockOrigin::Selected(_)));
        for (block_index, block) in draft.blocks.iter().enumerate() {
            forward_blocks += usize::from(matches!(block.origin, BlockOrigin::Forward { .. }));
            let terminal = block
                .groups
                .iter()
                .enumerate()
                .rev()
                .find_map(|(group, body)| {
                    body.instructions
                        .len()
                        .checked_sub(1)
                        .map(|instruction| (group, instruction))
                });
            let next = draft.blocks.get(block_index + 1).map(|next| next.id);
            if let Some((group_index, instruction_index)) = terminal {
                let instructions = &block.groups[group_index].instructions;
                if let Some(Instruction::JumpIf {
                    condition,
                    destination: true_target,
                }) = instruction_index
                    .checked_sub(1)
                    .and_then(|index| instructions.get(index))
                {
                    if let Instruction::Jump(false_target) = instructions[instruction_index] {
                        if Some(*true_target) == next
                            && *true_target != false_target
                            && !matches!(condition, Condition::Parity | Condition::NotParity)
                        {
                            inverted_pairs += 1;
                            inverted_equal_pairs += usize::from(*condition == Condition::NotEqual);
                        }
                    }
                }
            }
            for (group_index, group) in block.groups.iter().enumerate() {
                for (instruction_index, instruction) in group.instructions.iter().enumerate() {
                    match instruction {
                        Instruction::Jump(target) => {
                            explicit_jumps += 1;
                            if terminal == Some((group_index, instruction_index))
                                && Some(*target) == next
                            {
                                next_jumps += 1;
                            } else {
                                non_next_jumps += 1;
                            }
                        }
                        Instruction::Return => returns += 1,
                        _ => {}
                    }
                }
            }
        }
    });

    let encoded_jumps = assembly
        .lines()
        .filter(|line| line.trim_start().starts_with("jmp "))
        .count();
    let encoded_equal_jumps = assembly
        .lines()
        .filter(|line| line.trim_start().starts_with("je "))
        .count();
    assert!(next_jumps >= 2);
    assert!(non_next_jumps > 0);
    assert!(inverted_pairs > 0);
    assert!(forward_blocks > 0);
    assert!(returns >= 3);
    assert_eq!(encoded_jumps, explicit_jumps - next_jumps - inverted_pairs);
    assert_eq!(encoded_equal_jumps, inverted_equal_pairs);
    let main = assembly
        .lines()
        .position(|line| line == "main:")
        .expect("entry callable symbol must be present");
    let lines = assembly.lines().collect::<Vec<_>>();
    assert!(lines[main + 1].starts_with(".Lska_main_b"));
    assert!(lines[main + 1] == ".Lska_main_b0:");
}
#[test]
fn concrete_scalar_calls_loops_transfers_and_frames_preserve_derivation() {
    let source = "fn sum(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,g:i64,h:i64)->i64{return a+b+c+d+e+f+g+h;} fn main()->i64{var a:i64=0;while(a<3){a=a+1;}return sum(a,2,3,4,5,6,7,8);}";
    for trace in [false, true] {
        let mut calls = 0;
        let mut returns = 0;
        complete(source, trace, |draft| {
            for block in &draft.blocks {
                for group in &block.groups {
                    for op in &group.instructions {
                        match op {
                            Instruction::Call(_) => calls += 1,
                            Instruction::Return => returns += 1,
                            _ => {}
                        }
                    }
                }
            }
        });
        assert!(calls >= 2);
        assert!(returns >= 3);
    }
}

#[test]
fn external_linker_names_are_explicit_typed_closure_inputs() {
    complete(
        "extern fn observe(value:i64)->i64; fn main()->i64{return observe(7);}",
        false,
        |_| {},
    );
}

#[test]
fn bounded_numeric_cells_and_trace_accesses_are_concrete() {
    let source = "fn numeric(a:i64,b:i64,c:u64,x:f64)->i64{var d:i64=a/b;var v:i64=a<<c;return d+v+(i64)x;} fn main()->i64{return numeric(-9,2,1u,3.5);}";
    for trace in [false, true] {
        let mut divides = 0;
        let mut conversions = 0;
        let mut tls = 0;
        let mut forwarding = 0;
        complete(source, trace, |draft| {
            for block in &draft.blocks {
                if matches!(block.origin, BlockOrigin::Forward { .. }) {
                    forwarding += 1;
                }
                for group in &block.groups {
                    for op in &group.instructions {
                        match op {
                            Instruction::Divide { .. } => divides += 1,
                            Instruction::Convert { .. } => conversions += 1,
                            Instruction::TraceTlsLoad { .. }
                            | Instruction::TraceTlsStore { .. } => tls += 1,
                            _ => {}
                        }
                    }
                }
            }
        });
        assert!(forwarding > 0);
        assert!(divides > 0);
        assert!(conversions > 0);
        assert_eq!(tls > 0, trace);
    }
}

// Verified callable formatting is an encoding witness, not program publication.
fn assemble(verified: &super::super::VerifiedPhysicalCallable<'_, '_, '_, '_>) {
    let draft = verified.body();
    use std::collections::BTreeSet;
    use std::fmt::Write;
    let dependencies = draft
        .blocks
        .iter()
        .flat_map(|b| &b.groups)
        .flat_map(|g| g.dependencies.iter().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .enumerate()
        .map(|(i, id)| (id, format!("physical_symbol_{i}")))
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut out = String::from(
        ".intel_syntax noprefix\n.text\n.type physical_probe,@function\nphysical_probe:\n",
    );
    for block in &draft.blocks {
        writeln!(out, ".Lphysical_{}:", block.id.0).unwrap();
        for group in &block.groups {
            for instruction in &group.instructions {
                super::format::format_instruction(
                    &mut out,
                    instruction,
                    |id| dependencies[&id].clone(),
                    |id| format!(".Lphysical_{}", id.0),
                )
                .unwrap();
                out.push('\n');
            }
        }
    }
    crate::test_support::assert_system_assembler_accepts(&out);
}

#[test]
fn byte_carriers_float_predicates_and_indirect_calls_use_declared_recipes() {
    let source = "fn calc(a:u8,b:u8,x:f64,y:f64)->i64{var c:u8=a*b;var f:f64=-x;if(f!=y){return (i64)c;}return (i64)f;} fn invoke(f:fn(u8,u8,f64,f64)->i64)->i64{return f(7u8,8u8,1.5,2.5);} fn main()->i64{return invoke(calc);}";
    let mut indirect = 0;
    let mut zero_extensions = 0;
    complete(source, false, |draft| {
        for block in &draft.blocks {
            for group in &block.groups {
                for instruction in &group.instructions {
                    match instruction {
                        Instruction::Call(CallTarget::Indirect(Register::Gpr(
                            super::super::Gpr::R11,
                        ))) => indirect += 1,
                        Instruction::Convert {
                            op: Convert::ZeroExtend,
                            ..
                        } => zero_extensions += 1,
                        _ => {}
                    }
                }
            }
        }
    });
    assert!(indirect > 0);
    assert!(zero_extensions >= 2);
}

#[test]
fn register_leaf_formatting_covers_preserved_and_extended_low_byte_views() {
    use std::fmt::Write;
    let mut output = String::from(".intel_syntax noprefix\n.text\n");
    for register in super::super::Gpr::ALL {
        for bits in [8, 16, 32, 64] {
            super::format::format_instruction(
                &mut output,
                &Instruction::Move {
                    kind: MoveKind::Integer,
                    bits,
                    source: Operand::Immediate(0),
                    destination: Operand::Register(Register::Gpr(register)),
                },
                |_| unreachable!(),
                |_| unreachable!(),
            )
            .unwrap();
            output.push('\n');
        }
    }
    for index in 0..16 {
        super::format::format_instruction(
            &mut output,
            &Instruction::Move {
                kind: MoveKind::Float,
                bits: 64,
                source: Operand::Register(Register::Xmm(index)),
                destination: Operand::Register(Register::Xmm(index)),
            },
            |_| unreachable!(),
            |_| unreachable!(),
        )
        .unwrap();
        writeln!(output).unwrap();
    }
    crate::test_support::assert_system_assembler_accepts(&output);
}

#[test]
fn primitive_cast_and_unsigned_arithmetic_recipes_assemble_from_checked_inputs() {
    let mut source = String::from("fn main()->i64{return 0;}");
    for input in ["i64", "u64", "u8", "f64", "bool"] {
        for output in ["i64", "u64", "u8", "f64", "bool"] {
            source.push_str(&format!(
                "fn cast_{input}_{output}(x:{input})->{output}{{return ({output})x;}}"
            ));
        }
    }
    source.push_str("fn unsigned(a:u64,b:u64,c:u64)->u64{return (a/b)+(a>>c);}");
    source.push_str("fn byte(a:u8,b:u8,c:u64)->u8{return (a/b)+(a<<c)+(a>>c);}");
    let mut signed_to_float = 0;
    complete(&source, false, |draft| {
        signed_to_float += draft
            .blocks
            .iter()
            .flat_map(|b| &b.groups)
            .flat_map(|g| &g.instructions)
            .filter(|i| {
                matches!(
                    i,
                    Instruction::Convert {
                        op: Convert::SignedToFloat,
                        ..
                    }
                )
            })
            .count();
    });
    assert!(signed_to_float > 0);
}

mod address_modes;
mod trace_record_cells;
mod trace_tls_cells;

/// Exercise the physical owner with the synthetic selected terminal built by
/// selected tests, before source selection starts forming this opcode.
pub(in crate::backend::x86_64_sysv::native) fn check_fused_fixture(
    body: &PhysicalDraft<'_, '_, '_, '_>,
    bits: u16,
    signed: bool,
) {
    use super::super::Gpr;
    use super::verify::{check_native_physical, Reason};
    use crate::backend::placement::Site;

    let frame = body.frame;
    let placed = frame.checked_placement();
    let selected = placed.selected();
    let (block, group) = body
        .blocks
        .iter()
        .enumerate()
        .find_map(|(block, b)| {
            b.groups.iter().enumerate().find_map(|(group, g)| {
                matches!(g.origin, Origin::Selected(Site::Terminal(_)))
                    .then_some((block, group))
                    .filter(|_| matches!(g.instructions.first(), Some(Instruction::Compare { .. })))
            })
        })
        .expect("fused terminal recipe");
    let code = &body.blocks[block].groups[group].instructions;
    assert_eq!(code.len(), 3);
    let expected_condition = if signed {
        Condition::Less
    } else {
        Condition::Below
    };
    assert!(matches!(
        code.as_slice(),
        [
            Instruction::Compare { float: false, bits: width, left: Operand::Register(_), right: Operand::Register(_) },
            Instruction::JumpIf { condition, .. },
            Instruction::Jump(_),
        ] if *width == bits && *condition == expected_condition
    ));
    let (true_target, false_target) = match (&code[1], &code[2]) {
        (
            Instruction::JumpIf {
                destination: true_target,
                ..
            },
            Instruction::Jump(false_target),
        ) => (*true_target, *false_target),
        _ => unreachable!(),
    };
    assert_ne!(true_target, false_target);
    let mut assembly = String::from(".intel_syntax noprefix\n.text\n.Lentry:\n");
    for instruction in code {
        assembly.push_str("    ");
        super::format::format_instruction(
            &mut assembly,
            instruction,
            |_| String::new(),
            |target| format!(".Lblock{}", target.0),
        )
        .unwrap();
        assembly.push('\n');
    }
    for target in [true_target, false_target] {
        assembly.push_str(&format!(".Lblock{}:\n    ret\n", target.0));
    }
    crate::test_support::assert_system_assembler_accepts(&assembly);
    check_native_physical(body.clone(), selected, placed, frame).unwrap();

    let reject = |mutate: fn(&mut Vec<Instruction>)| {
        let mut bad = body.clone();
        mutate(&mut bad.blocks[block].groups[group].instructions);
        check_native_physical(bad, selected, placed, frame)
            .err()
            .expect("mutated recipe rejected")
            .reason
    };
    assert_eq!(
        reject(|code| {
            code.remove(0);
        }),
        Reason::Recipe
    );
    assert_eq!(
        reject(|code| {
            if let Instruction::Compare { bits, .. } = &mut code[0] {
                *bits = if *bits == 8 { 64 } else { 8 };
            }
        }),
        Reason::Recipe
    );
    assert_eq!(
        reject(|code| {
            if let Instruction::JumpIf { condition, .. } = &mut code[1] {
                *condition = Condition::Greater;
            }
        }),
        Reason::Recipe
    );
    assert_eq!(
        reject(|code| {
            if let Instruction::Compare { left, .. } = &mut code[0] {
                *left = Operand::Register(Register::Gpr(Gpr::R15));
            }
        }),
        Reason::Recipe
    );
    assert_eq!(
        reject(|code| {
            let false_target = match code[2] {
                Instruction::Jump(id) => id,
                _ => unreachable!(),
            };
            if let Instruction::JumpIf { destination, .. } = &mut code[1] {
                *destination = false_target;
            }
        }),
        Reason::Recipe
    );
    assert_eq!(
        reject(|code| {
            code.insert(
                1,
                Instruction::Alu {
                    op: Alu::Add,
                    float: false,
                    bits: 64,
                    source: Operand::Immediate(1),
                    destination: Register::Gpr(Gpr::Rax),
                },
            );
        }),
        Reason::Recipe
    );
}

mod square_root;

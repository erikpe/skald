//! Direct trace-record fields must realize from the checked frame receipt.
use super::*;
use crate::backend::{
    placement::Site,
    selected::SelectedFact,
    x86_64_sysv::native::{check_native_physical, selected::Opcode},
};

#[test]
fn direct_trace_record_moves_match_frame_receipts_and_reject_wrong_memory() {
    let mut witnessed = 0;
    complete("fn main()->i64{return 7;}", true, |draft| {
        let frame = draft.frame;
        let placement = frame.checked_placement();
        let selected = placement.selected();
        let mut accesses = vec![];
        selected
            .visit(|fact| {
                if let SelectedFact::Instruction {
                    block,
                    ordinal,
                    payload,
                } = fact
                {
                    match payload.opcode() {
                        Opcode::TraceRecordLoad { .. } => {
                            accesses.push((Site::Instruction { block, ordinal }, true));
                        }
                        Opcode::TraceRecordStore { .. } => {
                            accesses.push((Site::Instruction { block, ordinal }, false));
                        }
                        _ => {}
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
        for (site, load) in accesses {
            let access = frame
                .frame_access(site, 0)
                .expect("trace field frame receipt");
            assert_eq!(access.recipe, crate::backend::frame::AddressRecipe::Direct);
            assert!(frame.frame_access(site, 1).is_none());
            let group = draft
                .blocks
                .iter()
                .flat_map(|block| &block.groups)
                .find(|group| group.origin == Origin::Selected(site))
                .unwrap();
            assert_eq!(group.instructions.len(), 1);
            let Instruction::Move {
                bits: 64,
                source,
                destination,
                ..
            } = &group.instructions[0]
            else {
                panic!("trace record field must be one 64-bit move");
            };
            let memory = if load { source } else { destination };
            assert!(matches!(memory, Operand::Memory { .. }));
            assert!(matches!(
                if load { destination } else { source },
                Operand::Register(_)
            ));

            for corruption in [0, 1, 2] {
                let mut bad = draft.clone();
                let group = bad
                    .blocks
                    .iter_mut()
                    .flat_map(|block| &mut block.groups)
                    .find(|group| group.origin == Origin::Selected(site))
                    .unwrap();
                let Instruction::Move {
                    bits,
                    source,
                    destination,
                    ..
                } = &mut group.instructions[0]
                else {
                    unreachable!()
                };
                match corruption {
                    0 => {
                        let Operand::Memory { displacement, .. } =
                            (if load { source } else { destination })
                        else {
                            unreachable!()
                        };
                        *displacement += 8;
                    }
                    1 => *bits = 32,
                    2 => std::mem::swap(source, destination),
                    _ => unreachable!(),
                }
                assert!(check_native_physical(bad, selected, placement, frame).is_err());
            }
            witnessed += 1;
        }
    });
    assert!(
        witnessed >= 3,
        "push, location and pop need direct record cells"
    );
}

//! Direct TLS-head access is one checked local-exec instruction per cell.
use super::*;
use crate::backend::{
    placement::Site,
    plan::{ArtifactId, RuntimeService},
    selected::SelectedFact,
    x86_64_sysv::native::{check_native_physical, selected::Opcode},
};

#[test]
fn direct_tls_cells_require_exact_artifact_register_and_recipe() {
    let mut witnessed = [0; 2];
    complete("fn main()->i64{return 7;}", true, |draft| {
        let frame = draft.frame;
        let placement = frame.checked_placement();
        let selected = placement.selected();
        selected
            .visit(|fact| {
                let SelectedFact::Instruction {
                    block,
                    ordinal,
                    payload,
                } = fact
                else {
                    return Ok::<_, std::convert::Infallible>(());
                };
                let load = match payload.opcode() {
                    Opcode::TraceTlsLoad { .. } => true,
                    Opcode::TraceTlsStore { .. } => false,
                    _ => return Ok(()),
                };
                witnessed[usize::from(load)] += 1;
                let site = Site::Instruction { block, ordinal };
                let group = draft
                    .blocks
                    .iter()
                    .flat_map(|block| &block.groups)
                    .find(|group| group.origin == Origin::Selected(site))
                    .unwrap();
                assert_eq!(group.dependencies, [ArtifactId::TraceTls]);
                assert_eq!(group.instructions.len(), 1);
                assert!(matches!(
                    (&group.instructions[0], load),
                    (
                        Instruction::TraceTlsLoad {
                            artifact: ArtifactId::TraceTls,
                            destination: Register::Gpr(_)
                        },
                        true
                    ) | (
                        Instruction::TraceTlsStore {
                            artifact: ArtifactId::TraceTls,
                            source: Register::Gpr(_)
                        },
                        false
                    )
                ));
                for corruption in 0..4 {
                    let mut bad = draft.clone();
                    let group = bad
                        .blocks
                        .iter_mut()
                        .flat_map(|block| &mut block.groups)
                        .find(|group| group.origin == Origin::Selected(site))
                        .unwrap();
                    let instruction = &mut group.instructions[0];
                    match corruption {
                        0 => match instruction {
                            Instruction::TraceTlsLoad { artifact, .. }
                            | Instruction::TraceTlsStore { artifact, .. } => {
                                *artifact = ArtifactId::Runtime(RuntimeService::Panic)
                            }
                            _ => unreachable!(),
                        },
                        1 => match instruction {
                            Instruction::TraceTlsLoad { destination, .. } => {
                                *destination = Register::Xmm(0)
                            }
                            Instruction::TraceTlsStore { source, .. } => *source = Register::Xmm(0),
                            _ => unreachable!(),
                        },
                        2 => group.instructions.clear(),
                        3 => group.dependencies.clear(),
                        _ => unreachable!(),
                    }
                    assert!(check_native_physical(bad, selected, placement, frame).is_err());
                }
                Ok(())
            })
            .unwrap();
    });
    assert!(witnessed[0] > 0 && witnessed[1] > 0);
}

use super::*;
use crate::backend::lir::UnaryOperation;

#[test]
fn square_root_requires_binary64_registers_without_ties_scratch_or_flag_clobbers() {
    let fixture = crate::test_support::lower_standard_library_source_to_complete_final_mir_with_sources(
        "import std::math; fn root(x:f64)->f64{return std::math::sqrt(x);} fn main()->i64{var x:f64=root(2.0);return 0;}");
    let mut found = false;
    for_fixture(&fixture, |context, lower| {
        let body = select(context, lower).unwrap();
        let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
        body.visit::<()>(|fact| {
            if let SelectedFact::Instruction { payload, .. } = fact {
                if let Opcode::Unary {
                    operation: UnaryOperation::SquareRoot,
                    input,
                    out,
                } = payload.opcode
                {
                    found = true;
                    let description = payload.describe();
                    assert_eq!(input.representation.bits(), 64);
                    assert_eq!(
                        input.representation.kind,
                        selected::RepresentationKind::Float
                    );
                    assert_eq!(input.representation, out.representation);
                    assert_eq!(description.operands.len(), 2);
                    assert!(description.ties.is_empty());
                    assert!(description.bundle.is_none());
                    assert!(payload.clobbers.is_empty());
                    assert_eq!(payload.effects, Effects::default());
                    for operand in description.operands.iter() {
                        assert!(matches!(
                            operand.constraint,
                            Constraint::Resources { memory: false, .. }
                        ));
                    }
                    let mut bad = payload.clone();
                    if let Opcode::Unary { input, out, .. } = &mut bad.opcode {
                        let integer =
                            selected::Representation::new(selected::RepresentationKind::Bits, 64)
                                .unwrap();
                        input.representation = integer;
                        out.representation = integer;
                    }
                    assert!(verifier.verify_payload(&bad, false).is_err());
                    let mut bad = payload.clone();
                    if let Opcode::Unary { input, out, .. } = &mut bad.opcode {
                        let narrow =
                            selected::Representation::new(selected::RepresentationKind::Float, 32)
                                .unwrap();
                        input.representation = narrow;
                        out.representation = narrow;
                    }
                    assert!(verifier.verify_payload(&bad, false).is_err());
                    let mut bad = payload.clone();
                    bad.clobbers
                        .push((Timing::Late, verifier.resources.flags()));
                    assert!(verifier.verify_payload(&bad, false).is_err());
                }
            }
            Ok(())
        })
        .unwrap();
    });
    assert!(found);
}

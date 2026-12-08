use super::*;
use crate::backend::{
    effects::Effect,
    lir::{CallAttribution, CallTarget},
    plan::{ArtifactId, RuntimeService},
};

#[test]
fn fma_uses_checked_runtime_call_abi_and_full_caller_clobbers() {
    let fixture = crate::test_support::lower_standard_library_source_to_complete_final_mir_with_sources(
        "import std::math; fn fused(x:f64,y:f64,z:f64)->f64{return std::math::fma(x,y,z);} fn main()->i64{var value:f64=fused(2.0,3.0,4.0);return 0;}");
    let mut found = false;
    for_fixture(&fixture, |context, lower| {
        let body = select(context, lower).unwrap();
        let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
        body.visit::<()>(|fact| {
            if let SelectedFact::Instruction { payload, .. } = fact {
                if let Opcode::Call(call) = &payload.opcode {
                    if matches!(
                        call.target,
                        CallTarget::Direct(ArtifactId::Runtime(RuntimeService::MathFma))
                    ) {
                        found = true;
                        assert_eq!(call.attribution, CallAttribution::NonReporting);
                        assert_eq!(call.inputs.len(), 3);
                        assert_eq!(call.outputs.len(), 1);
                        for (index, binding) in call.inputs.iter().enumerate() {
                            assert_eq!(
                                binding.location,
                                selected::AbiLocation::Fixed(
                                    payload.resources.xmm(index, 64).unwrap()
                                )
                            );
                        }
                        assert_eq!(
                            call.outputs[0].location,
                            selected::AbiLocation::Fixed(payload.resources.xmm(0, 64).unwrap())
                        );
                        assert_eq!(payload.effects, Effects::new([Effect::Call]));
                        assert_eq!(
                            payload.describe().clobbers.len(),
                            payload.resources.caller_clobbers().len()
                        );
                        let mut wrong = payload.clone();
                        wrong.clobbers.pop();
                        assert!(verifier.verify_payload(&wrong, false).is_err());
                        let mut wrong = payload.clone();
                        if let Opcode::Call(call) = &mut wrong.opcode {
                            call.inputs[0].location =
                                selected::AbiLocation::Fixed(payload.resources.xmm(3, 64).unwrap());
                        }
                        wrong.refresh();
                        assert!(verifier.check_call(context, &wrong).is_err());
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    });
    assert!(found);
}

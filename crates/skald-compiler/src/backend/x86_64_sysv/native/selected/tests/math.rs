use super::*;
use crate::backend::{
    effects::Effect,
    lir::{CallAttribution, CallTarget},
    plan::{ArtifactId, RuntimeService},
};

#[test]
fn math_adapters_use_checked_runtime_call_abis_and_full_caller_clobbers() {
    let fixture = crate::test_support::lower_standard_library_source_to_complete_final_mir_with_sources(
        "import std::math; fn fused(x:f64,y:f64,z:f64)->f64{return std::math::erf(x)+std::math::erfc(x)+std::math::sinh(x)+std::math::cosh(x)+std::math::tanh(x)+std::math::asinh(x)+std::math::acosh(x)+std::math::atanh(x)+std::math::asin(x)+std::math::acos(x)+std::math::atan(x)+std::math::atan2(y,x)+std::math::sin(x)+std::math::cos(x)+std::math::tan(x)+std::math::cbrt(x)+std::math::hypot(x,y)+std::math::pow(x,y)+std::math::exp(x)+std::math::exp2(x)+std::math::exp_m1(x)+std::math::ln(x)+std::math::log2(x)+std::math::log10(x)+std::math::ln_1p(x)+std::math::scale_pow2(x,3)+std::math::fma(x,y,z)+std::math::rem_trunc(x,y)+std::math::remainder_nearest(x,y);} fn main()->i64{var value:f64=fused(2.0,3.0,4.0);return 0;}");
    let mut found = std::collections::BTreeSet::new();
    for_fixture(&fixture, |context, lower| {
        let body = select(context, lower).unwrap();
        let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
        body.visit::<()>(|fact| {
            if let SelectedFact::Instruction { payload, .. } = fact {
                if let Opcode::Call(call) = &payload.opcode {
                    if matches!(
                        call.target,
                        CallTarget::Direct(ArtifactId::Runtime(
                            RuntimeService::MathFma
                                | RuntimeService::MathRemTrunc
                                | RuntimeService::MathRemainderNearest
                                | RuntimeService::MathAsin
                                | RuntimeService::MathAcos
                                | RuntimeService::MathAtan
                                | RuntimeService::MathSinh
                                | RuntimeService::MathCosh
                                | RuntimeService::MathTanh
                                | RuntimeService::MathAsinh
                                | RuntimeService::MathAcosh
                                | RuntimeService::MathAtanh
                                | RuntimeService::MathAtan2
                                | RuntimeService::MathSin
                                | RuntimeService::MathCos
                                | RuntimeService::MathTan
                                | RuntimeService::MathCbrt
                                | RuntimeService::MathErf
                                | RuntimeService::MathErfc
                                | RuntimeService::MathHypot
                                | RuntimeService::MathPow
                                | RuntimeService::MathScalePow2
                                | RuntimeService::MathExp
                                | RuntimeService::MathExp2
                                | RuntimeService::MathExpM1
                                | RuntimeService::MathLn
                                | RuntimeService::MathLog2
                                | RuntimeService::MathLog10
                                | RuntimeService::MathLn1p
                        ))
                    ) {
                        let CallTarget::Direct(ArtifactId::Runtime(service)) = call.target else {
                            unreachable!()
                        };
                        found.insert(service);
                        let arity = if service == RuntimeService::MathFma {
                            3
                        } else if matches!(
                            service,
                            RuntimeService::MathAtan2
                                | RuntimeService::MathHypot
                                | RuntimeService::MathPow
                                | RuntimeService::MathScalePow2
                                | RuntimeService::MathRemTrunc
                                | RuntimeService::MathRemainderNearest
                        ) {
                            2
                        } else {
                            1
                        };
                        assert_eq!(call.attribution, CallAttribution::NonReporting);
                        assert_eq!(call.inputs.len(), arity);
                        assert_eq!(call.outputs.len(), 1);
                        for (index, binding) in call.inputs.iter().enumerate() {
                            assert_eq!(
                                binding.location,
                                selected::AbiLocation::Fixed(
                                    if service == RuntimeService::MathScalePow2 && index == 1 {
                                        payload
                                            .resources
                                            .gpr(super::super::super::Gpr::Rdi, 64)
                                            .unwrap()
                                    } else {
                                        payload.resources.xmm(index, 64).unwrap()
                                    }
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
    assert_eq!(
        found,
        [
            RuntimeService::MathScalePow2,
            RuntimeService::MathExp,
            RuntimeService::MathExp2,
            RuntimeService::MathExpM1,
            RuntimeService::MathLn,
            RuntimeService::MathLog2,
            RuntimeService::MathLog10,
            RuntimeService::MathLn1p,
            RuntimeService::MathAsin,
            RuntimeService::MathAcos,
            RuntimeService::MathAtan,
            RuntimeService::MathSinh,
            RuntimeService::MathCosh,
            RuntimeService::MathTanh,
            RuntimeService::MathAsinh,
            RuntimeService::MathAcosh,
            RuntimeService::MathAtanh,
            RuntimeService::MathAtan2,
            RuntimeService::MathSin,
            RuntimeService::MathCos,
            RuntimeService::MathTan,
            RuntimeService::MathCbrt,
            RuntimeService::MathErf,
            RuntimeService::MathErfc,
            RuntimeService::MathHypot,
            RuntimeService::MathPow,
            RuntimeService::MathFma,
            RuntimeService::MathRemTrunc,
            RuntimeService::MathRemainderNearest
        ]
        .into_iter()
        .collect()
    );
}

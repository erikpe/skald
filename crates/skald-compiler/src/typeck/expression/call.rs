//! Direct calls, method calls, and argument binding.

use super::*;
use crate::hir::{HirBinaryOperation, HirUnaryOperation};
use crate::{
    hir::{
        HirAccess, HirCallArgument, HirCopyArgument, HirExpressionKind, HirInterfaceCallTarget,
        HirInterfaceReceiver, HirMethodCallTarget, HirObjectOrigin, HirViewTarget,
    },
    identity::BindingId,
    resolve::{ResolvedMethodDispatch, ResolvedParameterBindingMode},
};

use super::CheckedReceiverCarrier;
use crate::typeck::{
    conversion::lower_type,
    diagnostic_codes::{
        INVALID_INITIALIZER_BODY, PANIC_REQUIRES_CALL_STATEMENT, READ_ONLY_RECEIVER,
        WRONG_ARGUMENT_COUNT,
    },
    function::MemberBodyKind,
};

impl CallableChecker<'_, '_> {
    pub(super) fn check_direct_call(
        &mut self,
        call: &crate::resolve::ResolvedDirectCallExpr,
    ) -> Option<HirExpression> {
        let target = self
            .program
            .declarations
            .get(call.function)
            .expect("resolved direct-call target must exist");
        let intrinsic = match target.linkage {
            crate::resolve::ResolvedFunctionLinkage::Intrinsic { intrinsic } => Some(intrinsic),
            _ => super::intrinsic_forwarder::certified_intrinsic(self.program, call.function),
        };
        if let Some(intrinsic) = intrinsic {
            match intrinsic {
                crate::intrinsic::Intrinsic::Panic => {
                    self.diagnostics.push(
                        crate::diagnostics::Diagnostic::error(
                            PANIC_REQUIRES_CALL_STATEMENT,
                            "`std::error::panic` can only be used as a call statement",
                        )
                        .with_primary_label(
                            call.span,
                            "panic cannot be used as a value-producing expression",
                        )
                        .with_note("write `panic(message);` as a standalone statement"),
                    );
                    return None;
                }
                crate::intrinsic::Intrinsic::F64Representation(_)
                | crate::intrinsic::Intrinsic::MathSelection(_)
                | crate::intrinsic::Intrinsic::MathRounding(_)
                | crate::intrinsic::Intrinsic::MathScalePow2
                | crate::intrinsic::Intrinsic::MathExpLog(_)
                | crate::intrinsic::Intrinsic::MathHyperbolic(_)
                | crate::intrinsic::Intrinsic::MathAsin
                | crate::intrinsic::Intrinsic::MathAcos
                | crate::intrinsic::Intrinsic::MathAtan
                | crate::intrinsic::Intrinsic::MathAtan2
                | crate::intrinsic::Intrinsic::MathSin
                | crate::intrinsic::Intrinsic::MathCos
                | crate::intrinsic::Intrinsic::MathTan
                | crate::intrinsic::Intrinsic::MathCbrt
                | crate::intrinsic::Intrinsic::MathErf
                | crate::intrinsic::Intrinsic::MathErfc
                | crate::intrinsic::Intrinsic::MathHypot
                | crate::intrinsic::Intrinsic::MathPow
                | crate::intrinsic::Intrinsic::MathFma
                | crate::intrinsic::Intrinsic::MathRemTrunc
                | crate::intrinsic::Intrinsic::MathRemainderNearest => {
                    let arguments = self.check_arguments(
                        &call.arguments,
                        &target.parameters,
                        call.callee_span,
                        "function",
                        Some(&target.name),
                        Some(target.name_span),
                    )?;
                    let operands: Vec<HirExpression> = arguments
                        .into_iter()
                        .map(|arg| match arg {
                            HirCallArgument::Value(value) => value,
                            _ => unreachable!("validated scalar operand"),
                        })
                        .collect();
                    return Some(HirExpression {
                        kind: match intrinsic {
                            crate::intrinsic::Intrinsic::F64Representation(operation) => {
                                HirExpressionKind::F64Representation {
                                    operation,
                                    operands,
                                }
                            }
                            crate::intrinsic::Intrinsic::MathSelection(operation) => {
                                HirExpressionKind::MathSelection {
                                    operation,
                                    operands,
                                }
                            }
                            crate::intrinsic::Intrinsic::MathRounding(operation) => {
                                let mut operands = operands.into_iter();
                                let operand = operands.next().expect("validated rounding operand");
                                debug_assert!(operands.next().is_none());
                                HirExpressionKind::MathRounding {
                                    operation,
                                    operand: Box::new(operand),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathHyperbolic(operation) => {
                                let [operand]: [HirExpression; 1] =
                                    operands.try_into().expect("validated hyperbolic arity");
                                HirExpressionKind::Unary {
                                    operation: match operation {
                                        crate::intrinsic::MathHyperbolic::Sinh => {
                                            HirUnaryOperation::SinhF64
                                        }
                                        crate::intrinsic::MathHyperbolic::Cosh => {
                                            HirUnaryOperation::CoshF64
                                        }
                                        crate::intrinsic::MathHyperbolic::Tanh => {
                                            HirUnaryOperation::TanhF64
                                        }
                                        crate::intrinsic::MathHyperbolic::Asinh => {
                                            HirUnaryOperation::AsinhF64
                                        }
                                        crate::intrinsic::MathHyperbolic::Acosh => {
                                            HirUnaryOperation::AcoshF64
                                        }
                                        crate::intrinsic::MathHyperbolic::Atanh => {
                                            HirUnaryOperation::AtanhF64
                                        }
                                    },
                                    operand: Box::new(operand),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathExpLog(operation) => {
                                let [operand]: [HirExpression; 1] =
                                    operands.try_into().expect("validated unary math arity");
                                HirExpressionKind::Unary {
                                    operation: match operation {
                                        crate::intrinsic::MathExpLog::Exp => {
                                            HirUnaryOperation::ExpF64
                                        }
                                        crate::intrinsic::MathExpLog::Exp2 => {
                                            HirUnaryOperation::Exp2F64
                                        }
                                        crate::intrinsic::MathExpLog::ExpM1 => {
                                            HirUnaryOperation::ExpM1F64
                                        }
                                        crate::intrinsic::MathExpLog::Ln => {
                                            HirUnaryOperation::LnF64
                                        }
                                        crate::intrinsic::MathExpLog::Log2 => {
                                            HirUnaryOperation::Log2F64
                                        }
                                        crate::intrinsic::MathExpLog::Log10 => {
                                            HirUnaryOperation::Log10F64
                                        }
                                        crate::intrinsic::MathExpLog::Ln1p => {
                                            HirUnaryOperation::Ln1pF64
                                        }
                                    },
                                    operand: Box::new(operand),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathAsin
                            | crate::intrinsic::Intrinsic::MathAcos
                            | crate::intrinsic::Intrinsic::MathAtan => {
                                let [operand]: [HirExpression; 1] =
                                    operands.try_into().expect("validated inverse-angle arity");
                                let operation = match intrinsic {
                                    crate::intrinsic::Intrinsic::MathAsin => {
                                        HirUnaryOperation::AsinF64
                                    }
                                    crate::intrinsic::Intrinsic::MathAcos => {
                                        HirUnaryOperation::AcosF64
                                    }
                                    crate::intrinsic::Intrinsic::MathAtan => {
                                        HirUnaryOperation::AtanF64
                                    }
                                    _ => unreachable!("matched inverse-angle family"),
                                };
                                HirExpressionKind::Unary {
                                    operation,
                                    operand: Box::new(operand),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathAtan2 => {
                                let [y, x]: [HirExpression; 2] =
                                    operands.try_into().expect("validated atan2 arity");
                                HirExpressionKind::Binary {
                                    operation: HirBinaryOperation::Atan2F64,
                                    left: Box::new(y),
                                    right: Box::new(x),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathErf
                            | crate::intrinsic::Intrinsic::MathErfc
                            | crate::intrinsic::Intrinsic::MathSin
                            | crate::intrinsic::Intrinsic::MathCos
                            | crate::intrinsic::Intrinsic::MathTan => {
                                let [operand]: [HirExpression; 1] =
                                    operands.try_into().expect("validated scalar math arity");
                                let operation = match intrinsic {
                                    crate::intrinsic::Intrinsic::MathErf => {
                                        HirUnaryOperation::ErfF64
                                    }
                                    crate::intrinsic::Intrinsic::MathErfc => {
                                        HirUnaryOperation::ErfcF64
                                    }
                                    crate::intrinsic::Intrinsic::MathSin => {
                                        HirUnaryOperation::SinF64
                                    }
                                    crate::intrinsic::Intrinsic::MathCos => {
                                        HirUnaryOperation::CosF64
                                    }
                                    crate::intrinsic::Intrinsic::MathTan => {
                                        HirUnaryOperation::TanF64
                                    }
                                    _ => unreachable!("matched scalar math family"),
                                };
                                HirExpressionKind::Unary {
                                    operation,
                                    operand: Box::new(operand),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathCbrt => {
                                let [operand]: [HirExpression; 1] =
                                    operands.try_into().expect("validated cube-root arity");
                                HirExpressionKind::Unary {
                                    operation: HirUnaryOperation::CbrtF64,
                                    operand: Box::new(operand),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathHypot
                            | crate::intrinsic::Intrinsic::MathPow => {
                                let [left, right]: [HirExpression; 2] =
                                    operands.try_into().expect("validated binary math arity");
                                HirExpressionKind::Binary {
                                    operation: if intrinsic
                                        == crate::intrinsic::Intrinsic::MathHypot
                                    {
                                        HirBinaryOperation::HypotF64
                                    } else {
                                        HirBinaryOperation::PowF64
                                    },
                                    left: Box::new(left),
                                    right: Box::new(right),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathScalePow2 => {
                                let [value, exponent]: [HirExpression; 2] =
                                    operands.try_into().expect("validated scaling arity");
                                HirExpressionKind::ScalePow2 {
                                    value: Box::new(value),
                                    exponent: Box::new(exponent),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathFma => {
                                let operands: [HirExpression; 3] =
                                    operands.try_into().expect("validated ternary math arity");
                                HirExpressionKind::FusedMultiplyAdd {
                                    operands: Box::new(operands),
                                }
                            }
                            crate::intrinsic::Intrinsic::MathRemTrunc
                            | crate::intrinsic::Intrinsic::MathRemainderNearest => {
                                let [left, right]: [HirExpression; 2] =
                                    operands.try_into().expect("validated binary math arity");
                                HirExpressionKind::Binary {
                                    operation: if intrinsic
                                        == crate::intrinsic::Intrinsic::MathRemTrunc
                                    {
                                        HirBinaryOperation::RemTruncF64
                                    } else {
                                        HirBinaryOperation::RemainderNearestF64
                                    },
                                    left: Box::new(left),
                                    right: Box::new(right),
                                }
                            }
                            _ => unreachable!("matched pure scalar family"),
                        },
                        ty: lower_type(&target.return_type),
                        span: call.span,
                    });
                }
                crate::intrinsic::Intrinsic::MathSqrt => {
                    return self.check_math_sqrt_intrinsic_call(call, target);
                }
                crate::intrinsic::Intrinsic::MathAbs => {
                    return self.check_math_abs_intrinsic_call(call, target);
                }
                crate::intrinsic::Intrinsic::F64ToBits
                | crate::intrinsic::Intrinsic::F64FromBits => {
                    return self.check_bit_reinterpretation_intrinsic_call(call, target, intrinsic);
                }
                _ => return self.check_io_intrinsic_call(call, target, intrinsic),
            }
        }
        let arguments = self.check_arguments(
            &call.arguments,
            &target.parameters,
            call.callee_span,
            "function",
            Some(&target.name),
            Some(target.name_span),
        )?;
        Some(HirExpression {
            kind: HirExpressionKind::DirectCall {
                function: call.function,
                arguments,
            },
            ty: lower_type(&target.return_type),
            span: call.span,
        })
    }

    pub(super) fn check_static_call(
        &mut self,
        call: &crate::resolve::ResolvedStaticCallExpr,
    ) -> Option<HirExpression> {
        let target = self
            .program
            .method(call.method)
            .expect("resolved static-call target must exist");
        debug_assert_eq!(target.kind, crate::resolve::ResolvedMethodKind::Static);
        let arguments = self.check_arguments(
            &call.arguments,
            &target.parameters,
            call.member_span,
            "static method",
            Some(&target.name),
            Some(target.name_span),
        )?;
        Some(HirExpression {
            kind: HirExpressionKind::StaticCall {
                method: call.method,
                arguments,
            },
            ty: lower_type(&target.return_type),
            span: call.span,
        })
    }

    pub(super) fn check_interface_call(
        &mut self,
        call: &crate::resolve::ResolvedInterfaceCallExpr,
    ) -> Option<HirExpression> {
        let interface = self
            .program
            .interface(call.interface)
            .expect("resolved interface call must reference an interface");
        let requirement = interface
            .requirements
            .get(call.requirement.index())
            .filter(|requirement| requirement.id == call.requirement)
            .expect("resolved interface call must reference a requirement");
        let required_access = if requirement.mutable {
            HirAccess::Mutable
        } else {
            HirAccess::ReadOnly
        };
        let (access, receiver) = match &call.receiver {
            crate::resolve::ResolvedInterfaceReceiver::Binding { binding, span } => {
                let target = HirViewTarget::Interface(call.interface);
                let access = self.binding_access(*binding, false, *span)?;
                let view = super::object_view::plan_resolved_object_view(
                    self.program,
                    super::object_view::ObjectViewSource::Interface {
                        binding: *binding,
                        interface: call.interface,
                        access,
                        span: *span,
                    },
                    super::object_view::ObjectViewRequest::new(
                        target,
                        access,
                        super::object_view::ObjectViewRetention::ImmediateConsumer,
                    ),
                );
                (access, HirInterfaceReceiver::View(view))
            }
            crate::resolve::ResolvedInterfaceReceiver::Object(receiver) => {
                let target = HirViewTarget::Interface(call.interface);
                let checked = self.check_object_receiver_for_consumer(
                    receiver,
                    ObjectPlaceUse::Member,
                    target,
                )?;
                let access = checked.access();
                let receiver = match checked.carrier {
                    CheckedReceiverCarrier::Checked { mut view, .. } => {
                        view.consumer_target = target;
                        view.consumer_access = required_access;
                        HirInterfaceReceiver::Checked(view)
                    }
                    CheckedReceiverCarrier::View { view, .. } => HirInterfaceReceiver::View(*view),
                    carrier => {
                        let source = match carrier {
                            CheckedReceiverCarrier::Place(place) => {
                                super::object_view::ObjectViewSource::Class {
                                    place,
                                    origin: checked.origin,
                                }
                            }
                            CheckedReceiverCarrier::ArrayElement { element, place } => {
                                let HirObjectOrigin::Exact { dynamic_class, .. } = checked.origin
                                else {
                                    unreachable!(
                                        "array-element receiver must retain exact provenance"
                                    )
                                };
                                let class = place.class();
                                super::object_view::ObjectViewSource::ArrayElement {
                                    element,
                                    projections: place.path.projections,
                                    dynamic_class,
                                    class,
                                    span: call.receiver_span,
                                }
                            }
                            CheckedReceiverCarrier::Checked { .. }
                            | CheckedReceiverCarrier::View { .. } => unreachable!(),
                        };
                        HirInterfaceReceiver::View(super::object_view::plan_resolved_object_view(
                            self.program,
                            source,
                            super::object_view::ObjectViewRequest::new(
                                target,
                                access,
                                super::object_view::ObjectViewRetention::ImmediateConsumer,
                            ),
                        ))
                    }
                };
                (access, receiver)
            }
            crate::resolve::ResolvedInterfaceReceiver::Cast(cast) => {
                let mut checked = self.check_object_cast(cast)?;
                debug_assert_eq!(
                    checked.view.target,
                    HirViewTarget::Interface(call.interface)
                );
                let access = checked.view.access;
                checked.consumer_access = required_access;
                (access, HirInterfaceReceiver::Checked(Box::new(checked)))
            }
            crate::resolve::ResolvedInterfaceReceiver::Dereference(dereference) => {
                let target = HirViewTarget::Interface(call.interface);
                let pointee = self.check_explicit_shared_pointee(
                    dereference,
                    Vec::new(),
                    call.receiver_span,
                )?;
                let access = pointee.access();
                let view = super::object_view::plan_resolved_object_view(
                    self.program,
                    super::object_view::ObjectViewSource::Shared(pointee),
                    super::object_view::ObjectViewRequest::new(
                        target,
                        access,
                        super::object_view::ObjectViewRetention::ImmediateConsumer,
                    ),
                );
                (access, HirInterfaceReceiver::View(view))
            }
            crate::resolve::ResolvedInterfaceReceiver::OptionalBoxPayload(unwrap) => {
                let view = self.check_optional_box_object_view(unwrap)?;
                let access = view.access;
                let target = HirViewTarget::Interface(call.interface);
                let view = super::object_view::plan_resolved_object_view(
                    self.program,
                    super::object_view::ObjectViewSource::OptionalBox {
                        view,
                        projections: Vec::new(),
                    },
                    super::object_view::ObjectViewRequest::new(
                        target,
                        access,
                        super::object_view::ObjectViewRetention::ImmediateConsumer,
                    ),
                );
                (access, HirInterfaceReceiver::View(view))
            }
        };
        if !access.permits(required_access) {
            self.diagnostics.push(
                Diagnostic::error(
                    READ_ONLY_RECEIVER,
                    format!(
                        "mutable interface requirement `{}` requires mutable receiver access",
                        requirement.name
                    ),
                )
                .with_primary_label(
                    call.member_span,
                    "called through a read-only interface view",
                )
                .with_secondary_label(requirement.name_span, "mutable requirement declared here"),
            );
            return None;
        }
        let arguments = self.check_arguments(
            &call.arguments,
            &requirement.parameters,
            call.member_span,
            "interface requirement",
            Some(&requirement.name),
            Some(requirement.name_span),
        )?;
        Some(HirExpression {
            kind: HirExpressionKind::InterfaceCall {
                receiver,
                target: HirInterfaceCallTarget {
                    interface: call.interface,
                    requirement: call.requirement,
                },
                arguments,
            },
            ty: lower_type(&requirement.return_type),
            span: call.span,
        })
    }

    pub(super) fn check_method_call(
        &mut self,
        call: &crate::resolve::ResolvedMethodCallExpr,
    ) -> Option<HirExpression> {
        let receiver = self.check_object_receiver(&call.receiver, ObjectPlaceUse::Member)?;
        let method = self
            .program
            .method(call.method)
            .expect("resolved method call must reference a method");
        let mut valid = true;
        if self
            .member_body_kind
            .is_some_and(MemberBodyKind::initializes_receiver)
            && receiver.inspection_place().is_some_and(|place| {
                place.root() == BindingId::Receiver(self.callable) && place.path.is_root()
            })
        {
            self.diagnostics.push(
                Diagnostic::error(
                    INVALID_INITIALIZER_BODY,
                    "an initializer cannot call instance methods",
                )
                .with_primary_label(call.member_span, "the complete receiver is not live yet"),
            );
            valid = false;
        }
        let receiver_access = method
            .kind
            .receiver_access()
            .expect("resolved object-selected methods must be instance methods");
        if receiver_access == crate::resolve::ResolvedReceiverAccess::Mutable
            && receiver.access() == HirAccess::ReadOnly
        {
            self.diagnostics.push(
                Diagnostic::error(
                    READ_ONLY_RECEIVER,
                    format!(
                        "mutable method `{}` requires mutable receiver access",
                        method.name
                    ),
                )
                .with_primary_label(call.member_span, "called through a read-only receiver")
                .with_secondary_label(method.name_span, "mutable method declared here"),
            );
            valid = false;
        }
        let arguments = self.check_arguments(
            &call.arguments,
            &method.parameters,
            call.member_span,
            "method",
            Some(&method.name),
            Some(method.name_span),
        )?;
        let target = match method
            .kind
            .dispatch()
            .expect("instance method must carry dispatch")
        {
            ResolvedMethodDispatch::Direct => HirMethodCallTarget::Direct(call.method),
            ResolvedMethodDispatch::VirtualRoot { family, slot }
            | ResolvedMethodDispatch::Override { family, slot, .. } => {
                if matches!(
                    receiver.origin,
                    HirObjectOrigin::Exact { .. }
                        | HirObjectOrigin::Static { .. }
                        | HirObjectOrigin::Produced { .. }
                        | HirObjectOrigin::Forwarded {
                            dispatch_limit: Some(_),
                            ..
                        }
                ) {
                    HirMethodCallTarget::Direct(call.method)
                } else {
                    HirMethodCallTarget::Virtual {
                        family,
                        slot,
                        selected: call.method,
                    }
                }
            }
        };
        valid.then_some(HirExpression {
            kind: HirExpressionKind::MethodCall {
                receiver: receiver.into_hir(),
                target,
                arguments,
            },
            ty: lower_type(&method.return_type),
            span: call.span,
        })
    }

    pub(in crate::typeck) fn check_arguments<P: CallParameter>(
        &mut self,
        source: &[ResolvedExpression],
        parameters: &[P],
        target_span: Span,
        target_kind: &'static str,
        target_name: Option<&str>,
        declaration_span: Option<Span>,
    ) -> Option<Vec<HirCallArgument>> {
        let mut arguments = Vec::with_capacity(source.len());
        let mut valid = true;
        for (index, argument) in source.iter().enumerate() {
            match parameters.get(index) {
                Some(parameter) => match self.check_argument(argument, parameter) {
                    Some(argument) => arguments.push(argument),
                    None => valid = false,
                },
                None => {
                    let _ = self.check_expression(argument);
                    valid = false;
                }
            }
        }
        if source.len() != parameters.len() {
            let target = target_name
                .map(|name| format!("{target_kind} `{name}`"))
                .unwrap_or_else(|| target_kind.to_owned());
            let mut diagnostic = Diagnostic::error(
                WRONG_ARGUMENT_COUNT,
                format!(
                    "{target} expects {} argument{} but received {}",
                    parameters.len(),
                    if parameters.len() == 1 { "" } else { "s" },
                    source.len()
                ),
            )
            .with_primary_label(target_span, "called with the wrong number of arguments");
            if let Some(declaration_span) = declaration_span {
                diagnostic = diagnostic
                    .with_secondary_label(declaration_span, format!("{target_kind} declared here"));
            }
            self.diagnostics.push(diagnostic);
            valid = false;
        }
        valid.then_some(arguments)
    }

    fn check_argument<P: CallParameter>(
        &mut self,
        source: &ResolvedExpression,
        parameter: &P,
    ) -> Option<HirCallArgument> {
        match parameter.binding_mode() {
            ResolvedParameterBindingMode::Value => {
                let parameter_type = lower_type(parameter.type_syntax());
                if let Type::Shared(target) = parameter_type {
                    return self
                        .check_shared_transfer(source, target, "shared value argument")
                        .map(HirCallArgument::Shared);
                }
                if let Type::Class(class) = parameter_type {
                    let source =
                        self.check_object_source(source, class, "object value argument")?;
                    let Some(operation) = self.copy_capabilities.constructor(class).selected()
                    else {
                        self.report_unavailable_copy_operation(class, true, source.span());
                        return None;
                    };
                    return Some(HirCallArgument::Copy(HirCopyArgument {
                        span: source.span(),
                        source,
                        operation,
                    }));
                }
                if let Type::Array(array) = parameter_type {
                    return self
                        .check_array_initialize(array, source, "array value argument")
                        .map(HirCallArgument::Array);
                }
                if let Some(optional) = self.optional_kind(parameter_type) {
                    return match optional {
                        super::super::optional_types::OptionalPayloadKind::Primitive(payload) => {
                            self.check_optional_source(
                                source,
                                payload,
                                "primitive optional argument",
                            )
                            .map(|source| HirCallArgument::Optional { source, payload })
                        }
                        super::super::optional_types::OptionalPayloadKind::Class(class) => self
                            .check_class_optional_initialize(
                                class,
                                source,
                                "class optional argument",
                            )
                            .map(HirCallArgument::ClassOptional),
                        super::super::optional_types::OptionalPayloadKind::Shared(target) => self
                            .check_optional_shared_initialize(
                                target,
                                source,
                                "optional shared argument",
                            )
                            .map(HirCallArgument::OptionalShared),
                        super::super::optional_types::OptionalPayloadKind::Nested(_)
                        | super::super::optional_types::OptionalPayloadKind::Array(_) => {
                            let Type::Optional(optional) = parameter_type else {
                                unreachable!()
                            };
                            self.check_optional_value(
                                optional,
                                source,
                                "aggregate optional argument",
                            )
                            .map(HirCallArgument::AggregateOptional)
                        }
                    };
                }
                let argument = self.check_expression(source)?;
                require_type(
                    argument.ty,
                    parameter_type,
                    argument.span,
                    "call argument",
                    self.diagnostics,
                )
                .then_some(HirCallArgument::Value(argument))
            }
            ResolvedParameterBindingMode::ReadOnlyAlias { .. }
            | ResolvedParameterBindingMode::MutableAlias { .. } => {
                self.check_alias_argument(source, parameter)
            }
        }
    }
}

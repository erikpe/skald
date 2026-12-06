//! Non-evaluating array-place analysis for initializer overload selection.
//!
//! Actual arguments still pass through the ordinary array-alias checker after
//! selection, which owns bounds, presence, anchoring and HIR construction.

use super::*;
use crate::{
    resolve::{
        ResolvedArrayProjectionBounds, ResolvedArrayProjectionExpr, ResolvedArrayProjectionOperator,
    },
    typeck::arrays::{array_alias_place_form, ArrayAliasPlaceForm},
};

impl CallableChecker<'_, '_> {
    pub(super) fn array_alias_place_access(
        &self,
        expression: &ResolvedExpression,
    ) -> Option<HirAccess> {
        if let ResolvedExpression::Grouped(grouped) = expression {
            return self.array_alias_place_access(&grouped.expression);
        }
        match array_alias_place_form(expression)? {
            ArrayAliasPlaceForm::Whole => match expression {
                ResolvedExpression::Dereference(dereference) => {
                    self.shared_array_receiver_access(&dereference.source)
                }
                _ => self.array_storage_access(expression),
            },
            ArrayAliasPlaceForm::Element => {
                let ResolvedExpression::ArrayProjection(projection) = expression else {
                    unreachable!("array element classification retains its projection");
                };
                self.array_projection_access(projection)
            }
            ArrayAliasPlaceForm::OptionalPayload => {
                let ResolvedExpression::Unwrap(unwrap) = expression else {
                    unreachable!("optional payload classification retains its unwrap");
                };
                self.optional_array_alias_access(&unwrap.source)
            }
        }
    }

    fn array_projection_access(
        &self,
        projection: &ResolvedArrayProjectionExpr,
    ) -> Option<HirAccess> {
        match projection.operator {
            ResolvedArrayProjectionOperator::Shared { .. } => {
                self.shared_array_receiver_access(&projection.receiver)
            }
            ResolvedArrayProjectionOperator::Ordinary { .. } => {
                self.array_receiver_access(&projection.receiver)
            }
        }
    }

    fn array_storage_access(&self, expression: &ResolvedExpression) -> Option<HirAccess> {
        match expression {
            ResolvedExpression::Binding(binding) => {
                Some(self.static_binding_access(binding.binding))
            }
            ResolvedExpression::StaticFieldAccess(_) => Some(HirAccess::Mutable),
            ResolvedExpression::FieldAccess(access) => match &access.receiver {
                ResolvedObjectReceiver::ArrayElement { projection, .. } => {
                    self.array_projection_access(projection)
                }
                receiver => Some(self.static_receiver_access(receiver)),
            },
            _ => None,
        }
    }

    fn array_receiver_access(&self, expression: &ResolvedExpression) -> Option<HirAccess> {
        match expression {
            ResolvedExpression::Grouped(grouped) => self.array_receiver_access(&grouped.expression),
            ResolvedExpression::Dereference(dereference) => {
                self.shared_array_receiver_access(&dereference.source)
            }
            _ if !matches!(self.static_expression_type(expression), Type::Array(_)) => None,
            ResolvedExpression::ArrayProjection(projection) => match projection.bounds {
                ResolvedArrayProjectionBounds::Index(_) => self.array_projection_access(projection),
                // A slice read creates independent mutable inline storage.
                ResolvedArrayProjectionBounds::Slice { .. } => Some(HirAccess::Mutable),
            },
            _ => Some(
                self.array_storage_access(expression)
                    .unwrap_or(HirAccess::Mutable),
            ),
        }
    }

    fn shared_array_receiver_access(&self, expression: &ResolvedExpression) -> Option<HirAccess> {
        if !matches!(
            self.static_expression_type(expression),
            Type::Shared(crate::hir::HirSharedTarget::Array(_))
        ) {
            return None;
        }
        match expression {
            ResolvedExpression::Grouped(grouped) => {
                self.shared_array_receiver_access(&grouped.expression)
            }
            // Reading an array-element handle crosses a shallow shared edge;
            // a produced handle likewise supplies its own mutable pointee.
            _ => Some(
                self.array_storage_access(expression)
                    .unwrap_or(HirAccess::Mutable),
            ),
        }
    }

    fn optional_array_alias_access(&self, expression: &ResolvedExpression) -> Option<HirAccess> {
        match expression {
            ResolvedExpression::Grouped(grouped) => {
                self.optional_array_alias_access(&grouped.expression)
            }
            ResolvedExpression::ArrayProjection(projection)
                if matches!(projection.bounds, ResolvedArrayProjectionBounds::Index(_)) =>
            {
                self.array_projection_access(projection)
            }
            // Unwrapped aggregate storage through a shared optional is pinned
            // read-only, matching optional_array_place_access.
            ResolvedExpression::Dereference(_) => Some(HirAccess::ReadOnly),
            _ => self.array_storage_access(expression),
        }
    }
}

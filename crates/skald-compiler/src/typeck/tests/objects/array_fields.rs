//! Array-backed field sources preserve projections instead of requiring a
//! binding-rooted path or materializing a copy of the containing object.

use super::*;
use crate::hir::{HirObjectOrigin, HirObjectSource, HirViewSource, HirViewTarget};

const CLASSES: &str = "\
class Child { value: i64; init() { self.value = 7; } mut fn write() -> unit { self.value = 8; } }\n\
class Holder { prefix: i64; child: Child; init() { self.prefix = 99; self.child = Child(); } }\n";

#[test]
fn array_field_copy_construction_keeps_indexed_source_and_exact_field_origin() {
    for expression in ["holders[0].child", "((holders[0].child))"] {
        let output = check_text(&format!(
            "{CLASSES}fn main() -> i64 {{ var holders: Holder[] = Holder[](1u); var child: Child = {expression}; return 0; }}"
        ));
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let hir = output.hir.unwrap();
        let main = hir.definitions.get(FunctionId::new(0)).unwrap();
        let HirStatement::Local(local) = &main.body.statements[1] else {
            panic!("expected local copy");
        };
        let HirLocalInitializer::Copy(copy) = &local.initializer else {
            panic!("expected copy construction");
        };
        let HirObjectSource::Checked(checked) = &copy.source else {
            panic!("expected checked indexed field source");
        };
        let HirViewSource::ArrayElement {
            element,
            projections,
        } = &checked.view.source
        else {
            panic!("expected indexed backing with field projections");
        };
        let child = ClassId::new(0);
        let holder = ClassId::new(1);
        assert_eq!(element.element, Type::Class(holder));
        assert_eq!(
            projections,
            &[ObjectProjection::Field(FieldId::new(holder, 1))]
        );
        assert_eq!(checked.view.target, HirViewTarget::Class(child));
        assert_eq!(checked.view.access, HirAccess::ReadOnly);
        assert!(
            matches!(checked.view.origin.as_ref(), HirObjectOrigin::Produced { dynamic_class, .. } if *dynamic_class == child)
        );
        let mir = crate::test_support::lower_hir_to_final_mir(&hir);
        assert!(verify_mir(&mir).is_ok());
        let dump = crate::hir::dump_hir(&hir);
        assert!(dump.contains("FieldProjection"), "{dump}");
    }
}

#[test]
fn array_field_copy_to_base_retains_target_projection() {
    let output = check_text("\
class Base { init() {} }\n\
class Derived extends Base { init() { super(); } }\n\
class Holder { child: Derived; init() { self.child = Derived(); } }\n\
fn main() -> i64 { var holders: Holder[] = Holder[](1u); var base: Base = holders[0].child; return 0; }");
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let hir = output.hir.unwrap();
    let main = hir.definitions.get(FunctionId::new(0)).unwrap();
    let HirStatement::Local(local) = &main.body.statements[1] else {
        panic!("expected local");
    };
    let HirLocalInitializer::Copy(copy) = &local.initializer else {
        panic!("expected copy");
    };
    let HirObjectSource::Checked(checked) = &copy.source else {
        panic!("expected checked source");
    };
    assert_eq!(
        checked.projections,
        [ObjectProjection::Base(ClassId::new(0))]
    );
    let mir = crate::test_support::lower_hir_to_final_mir(&hir);
    assert!(verify_mir(&mir).is_ok());
}

#[test]
fn readonly_array_field_sources_allow_copies_but_reject_mutable_receivers() {
    let valid = check_text(&format!("{CLASSES}fn read(ref holders: Holder[]) -> Child {{ return holders[0].child; }} fn main() -> i64 {{ return 0; }}"));
    assert!(valid.diagnostics.is_empty(), "{:?}", valid.diagnostics);
    for body in ["holders[0].child.write();", "holders[0].child.value = 8;"] {
        let output = check_text(&format!("{CLASSES}fn write(ref holders: Holder[]) -> unit {{ {body} }} fn main() -> i64 {{ return 0; }}"));
        assert!(output.hir.is_none());
        assert!(
            output
                .diagnostics
                .iter()
                .any(|d| d.code == READ_ONLY_RECEIVER),
            "{:?}",
            output.diagnostics
        );
    }
}

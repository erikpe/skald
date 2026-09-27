use super::*;
use crate::backend::allocation::{
    checked_x86_summary, x86_rejects_unexplained_subset, X86ViewSummary,
};

fn summaries(source: &str) -> Vec<X86ViewSummary> {
    let mut summaries = Vec::new();
    for_sources(source, |context, lower| {
        let selected = select(context, lower).unwrap();
        summaries.push(checked_x86_summary(&selected).unwrap());
    });
    summaries
}

#[test]
fn allocation_environment_uses_units_and_keeps_width_views_aliased() {
    let summaries = summaries(
        "fn widths(a:u8,b:i64,c:f64)->i64{return b;} fn main()->i64{return widths((u8) 1u,2,3.0);}",
    );
    assert!(!summaries.is_empty());
    for summary in summaries {
        assert_eq!(summary.preferred.len(), 25);
        assert_eq!(summary.non_preferred.len(), 5);
        assert_eq!(summary.mapped_views.len(), 72);
        assert_eq!(summary.fixed_stack_slots, 0);
        assert_eq!(summary.dedicated_scratch, 0);
        assert!(summary.non_preferred.contains(&"int:3".to_owned()));

        let mut integer_encodings = std::collections::BTreeMap::new();
        for mapping in summary
            .mapped_views
            .iter()
            .filter(|mapping| mapping.contains(":int:"))
        {
            let encoding = mapping.rsplit(':').next().unwrap().to_owned();
            *integer_encodings.entry(encoding).or_insert(0usize) += 1;
        }
        assert_eq!(integer_encodings.len(), 14);
        assert!(integer_encodings.values().all(|count| *count == 4));
    }
}

#[test]
fn fixed_tied_late_and_scratch_constraints_pass_ion_and_the_checker() {
    let summaries = summaries(
        "fn calculate(a:i64,b:i64,c:u64)->i64{return ((a / b) >> c) + a;} fn floating(a:f64)->f64{return -a + 1.5;} fn byte(a:u8,b:u8)->u8{return a*b;} fn main()->i64{return calculate(21,3,(u64) 1u);}",
    );
    let instructions = summaries
        .iter()
        .flat_map(|summary| &summary.view.instructions)
        .collect::<Vec<_>>();

    let divide = instructions
        .iter()
        .find(|instruction| instruction.family == Some("numeric-divide"))
        .unwrap();
    assert!(divide
        .operand_details
        .iter()
        .any(|operand| operand.ends_with(":use:late:reg")));
    assert!(divide
        .operand_details
        .iter()
        .any(|operand| operand.ends_with(":def:late:fixed(int:0)")));
    assert!(divide
        .operand_details
        .iter()
        .any(|operand| operand.ends_with(":def:late:fixed(int:2)")));

    let shift = instructions
        .iter()
        .find(|instruction| instruction.family == Some("numeric-shift"))
        .unwrap();
    assert!(shift
        .operand_details
        .iter()
        .any(|operand| operand.ends_with(":use:early:fixed(int:1)")));
    assert!(shift
        .operand_details
        .iter()
        .any(|operand| operand.ends_with(":def:late:reuse(0)")));

    assert!(instructions.iter().any(|instruction| {
        instruction
            .operand_origins
            .iter()
            .any(|origin| origin.starts_with("Scratch"))
    }));
    let failure = instructions
        .iter()
        .find(|instruction| instruction.family == Some("failure"))
        .unwrap();
    assert_eq!(failure.clobbers.len(), 25);
}

#[test]
fn calls_failures_loops_and_edge_parameters_keep_exact_allocator_facts() {
    let summaries = summaries(
        "fn callee(a:i64,b:f64)->i64{return a;} fn looped(n:i64)->i64{var i:i64=0;var s:i64=0;while(i<n){s=s+callee(i,1.0);i=i+1;}return s;} fn indirect(callback:fn(i64)->i64,value:i64)->i64{return callback(value);} fn main()->i64{return indirect(looped,4);}",
    );
    let instructions = summaries
        .iter()
        .flat_map(|summary| &summary.view.instructions)
        .collect::<Vec<_>>();
    let call = instructions
        .iter()
        .find(|instruction| instruction.family == Some("call"))
        .unwrap();
    assert_eq!(call.clobbers.len(), 24);
    assert!(!call.clobbers.contains(&"int:0".to_owned()));
    assert!(call
        .operand_details
        .iter()
        .filter(|operand| operand.contains(":use:"))
        .all(|operand| operand.contains(":early:")));
    assert!(instructions.iter().any(|instruction| {
        instruction.family == Some("call")
            && instruction
                .operand_details
                .iter()
                .any(|operand| operand.ends_with(":use:early:fixed(int:9)"))
    }));
    assert!(summaries
        .iter()
        .any(|summary| summary.view.blocks.len() > 3));
    assert!(instructions.iter().any(|instruction| matches!(
        instruction.family,
        Some("branch" | "integer-compare-branch")
    )));
}

#[test]
fn unexplained_resource_subsets_reject_before_allocator_invocation() {
    for_sources(
        "fn value(a:i64)->i64{return a;} fn main()->i64{return value(1);}",
        |context, lower| {
            let selected = select(context, lower).unwrap();
            let representation =
                selected::Representation::new(selected::RepresentationKind::Bits, 64).unwrap();
            assert!(x86_rejects_unexplained_subset(&selected, representation).unwrap());
        },
    );
}

#[test]
fn stack_abi_components_use_register_proxies_without_fake_physical_slots() {
    let integer_parameters = (0..7)
        .map(|index| format!("i{index}:i64"))
        .collect::<Vec<_>>()
        .join(",");
    let float_parameters = (0..9)
        .map(|index| format!("f{index}:f64"))
        .collect::<Vec<_>>()
        .join(",");
    let integer_arguments = (0..7)
        .map(|index| index.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let float_arguments = (0..9)
        .map(|index| format!("{}.0", index + 1))
        .collect::<Vec<_>>()
        .join(",");
    let source = format!(
        "fn wide({integer_parameters},{float_parameters})->i64{{return i6;}} fn main()->i64{{return wide({integer_arguments},{float_arguments});}}"
    );
    let summaries = summaries(&source);
    let details = summaries
        .iter()
        .flat_map(|summary| &summary.view.instructions)
        .flat_map(|instruction| &instruction.operand_details)
        .collect::<Vec<_>>();
    assert!(details
        .iter()
        .any(|operand| operand.ends_with(":def:late:reg")));
    assert!(details
        .iter()
        .any(|operand| operand.ends_with(":use:early:reg")));
    assert!(details.iter().any(|operand| operand.contains(":fixed(")));
    assert!(summaries
        .iter()
        .all(|summary| summary.fixed_stack_slots == 0));
}

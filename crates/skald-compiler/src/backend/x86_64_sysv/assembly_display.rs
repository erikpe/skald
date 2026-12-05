//! Target-local assembly descriptions; typed catalog IDs remain the authority.
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    backend::{
        lir::TargetCatalog,
        plan::{ArtifactId, Coordinator, DataKey, HelperFamily, LirCallableId},
        planning::{PlannedProgram, TraceFacts},
    },
    identity::CallableId,
    mir::MirProgram,
};

use super::callable_names;

const MAX_DISPLAY_BYTES: usize = 96;
const MAX_TRACE_PATH_BYTES: usize = 160;

#[derive(Default)]
pub(in crate::backend::x86_64_sysv) struct AssemblyDisplayNames {
    names: BTreeMap<ArtifactId, DisplayName>,
}

struct DisplayName {
    stem: String,
    comment: Option<String>,
}

impl AssemblyDisplayNames {
    /// Project once before physical fragments are streamed. The renderer sees
    /// only this inert text and never traverses MIR or grants artifact identity.
    pub(in crate::backend::x86_64_sysv) fn project(
        planned: &PlannedProgram<'_>,
        catalog: &TargetCatalog<'_>,
    ) -> Self {
        let program = planned.program();
        let trace = planned.trace();
        let plan = catalog.plan();
        let mut ids = plan
            .artifacts()
            .map(|entry| entry.key)
            .collect::<BTreeSet<_>>();
        ids.extend(
            plan.callables()
                .map(|entry| ArtifactId::Callable(entry.key)),
        );
        ids.extend(catalog.declarations().map(|entry| entry.key));
        let names = ids
            .into_iter()
            .filter_map(|id| describe(program, trace, id).map(|name| (id, name)))
            .collect();
        Self { names }
    }

    pub(in crate::backend::x86_64_sysv) fn stem(&self, id: ArtifactId) -> Option<&str> {
        self.names.get(&id).map(|name| name.stem.as_str())
    }

    pub(in crate::backend::x86_64_sysv) fn comment(&self, id: ArtifactId) -> Option<&str> {
        self.names.get(&id).and_then(|name| name.comment.as_deref())
    }
}

fn describe(program: &MirProgram, trace: &TraceFacts, id: ArtifactId) -> Option<DisplayName> {
    let (stem, comment) = match id {
        ArtifactId::Callable(LirCallableId::Source(source)) => {
            return Some(source_description(
                source,
                callable_names::callable(program, source).ok(),
            ));
        }
        ArtifactId::Callable(LirCallableId::Helper(key)) => {
            let family = helper_family(key.family);
            (
                family.to_owned(),
                Some(format!(
                    "helper {family} (layout {}, signature {})",
                    key.layout.index(),
                    key.signature.index()
                )),
            )
        }
        ArtifactId::Callable(LirCallableId::Coordinator(kind)) => match kind {
            Coordinator::Initializer => ("program initializer".to_owned(), None),
            Coordinator::Finalizer => ("program finalizer".to_owned(), None),
        },
        ArtifactId::Callable(LirCallableId::Entry) => ("program entry".to_owned(), None),
        ArtifactId::Callable(LirCallableId::TargetThunk(key)) => (
            "target thunk".to_owned(),
            Some(format!(
                "target thunk (family {}, specialization {})",
                key.family, key.specialization
            )),
        ),
        ArtifactId::Data(key) => (data_category(key).to_owned(), trace_comment(trace, key)),
        ArtifactId::Runtime(_) | ArtifactId::External(_) | ArtifactId::TraceTls => return None,
    };
    Some(DisplayName {
        stem: escape_bounded(&stem),
        comment,
    })
}

fn trace_comment(trace: &TraceFacts, key: DataKey) -> Option<String> {
    let (context, position) = match key {
        DataKey::TraceContext(index) => (trace.contexts.get(index)?, None),
        DataKey::TraceLocation(index) => {
            let location = trace.locations.get(index)?;
            let DataKey::TraceContext(context_index) = location.context else {
                return None;
            };
            (
                trace.contexts.get(context_index)?,
                Some((location.line, location.column)),
            )
        }
        _ => return None,
    };
    let name = escape_bounded(trace_text(trace, context.name)?);
    let path = escape_bounded_to(trace_text(trace, context.path)?, MAX_TRACE_PATH_BYTES);
    let description = match position {
        Some((line, column)) => format!("trace location: {name} ({path}:{line}:{column})"),
        None => format!("trace context: {name} ({path})"),
    };
    Some(description)
}

fn trace_text(trace: &TraceFacts, key: DataKey) -> Option<&str> {
    let DataKey::TraceBytes(index) = key else {
        return None;
    };
    std::str::from_utf8(trace.strings.get(index)?).ok()
}

fn source_description(source: CallableId, name: Option<String>) -> DisplayName {
    match name {
        Some(name) => DisplayName {
            stem: escape_bounded(&name),
            comment: Some(format!("source {source}: {}", escape_bounded(&name))),
        },
        None => DisplayName {
            stem: format!("source callable {source}"),
            comment: None,
        },
    }
}

fn helper_family(family: HelperFamily) -> &'static str {
    match family {
        HelperFamily::ArrayElementInitializer => "array element initializer",
        HelperFamily::ArrayElementCopier => "array element copier",
        HelperFamily::ArrayClone => "array clone",
        HelperFamily::ArraySliceClone => "array slice clone",
        HelperFamily::ArrayPrimitiveSliceAssign => "array primitive slice assign",
        HelperFamily::ArrayElementDestroyer => "array element destroyer",
        HelperFamily::ArrayRelease => "array release",
        HelperFamily::ArraySharedFinalizer => "array shared finalizer",
        HelperFamily::RawClassCopy => "raw class copy",
        HelperFamily::Retain => "retain",
        HelperFamily::Release => "release",
        HelperFamily::ClassFinalizer => "class finalizer",
        HelperFamily::OptionalBoxFinalizer => "optional box finalizer",
    }
}

fn data_category(key: DataKey) -> &'static str {
    match key {
        DataKey::FailureMessage(_) => "failure message",
        DataKey::Table(_) => "table",
        DataKey::Literal(_) => "literal backing",
        DataKey::ClassDispatch(_) => "class dispatch",
        DataKey::ArrayDescriptor(_) => "array descriptor",
        DataKey::OptionalBoxDescriptor(_) => "optional box descriptor",
        DataKey::Static(_) => "static storage",
        DataKey::TraceBytes(_) => "trace bytes",
        DataKey::TraceContext(_) => "trace context",
        DataKey::TraceLocation(_) => "trace location",
    }
}

fn escape_bounded(text: &str) -> String {
    escape_bounded_to(text, MAX_DISPLAY_BYTES)
}

fn escape_bounded_to(text: &str, limit: usize) -> String {
    let mut result = String::new();
    for ch in text.chars() {
        let escaped = if ch == '#' {
            r"\#".to_owned()
        } else {
            ch.escape_default().to_string()
        };
        if result.len() + escaped.len() > limit {
            result.push_str("...");
            break;
        }
        result.push_str(&escaped);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        backend::planning::{TraceContext, TraceLocation},
        identity::FunctionId,
    };

    #[test]
    fn comments_are_single_line_ascii_and_bounded() {
        assert_eq!(escape_bounded("a\n#b\t雪"), "a\\n\\#b\\t\\u{96ea}");
        assert_eq!(
            escape_bounded(&"x".repeat(200)).len(),
            MAX_DISPLAY_BYTES + 3
        );
    }

    #[test]
    fn source_descriptions_distinguish_equal_names_and_have_a_compact_fallback() {
        let first = CallableId::Function(FunctionId::new(0));
        let second = CallableId::Function(FunctionId::new(1));
        let name = "module::same()".to_owned();
        let first_description = source_description(first, Some(name.clone()));
        let second_description = source_description(second, Some(name));
        assert_eq!(first_description.stem, second_description.stem);
        assert_ne!(first_description.comment, second_description.comment);

        let missing = source_description(first, None);
        assert_eq!(missing.stem, "source callable f0");
        assert!(missing.comment.is_none());

        let long = source_description(first, Some("a".repeat(200)));
        assert_eq!(long.stem.len(), MAX_DISPLAY_BYTES + 3);
        assert!(long.comment.unwrap().ends_with("..."));
    }

    #[test]
    fn trace_comments_resolve_typed_context_and_location_facts() {
        let mut trace = TraceFacts {
            strings: vec![
                b"test_solver::decode_button".to_vec(),
                b"tests/golden/aoc/year2025/day10/part2/test_solver.ska".to_vec(),
            ],
            contexts: vec![TraceContext {
                name: DataKey::TraceBytes(0),
                path: DataKey::TraceBytes(1),
            }],
            locations: vec![TraceLocation {
                context: DataKey::TraceContext(0),
                line: 112,
                column: 25,
            }],
            ..Default::default()
        };
        assert_eq!(
            trace_comment(&trace, DataKey::TraceContext(0)).as_deref(),
            Some("trace context: test_solver::decode_button (tests/golden/aoc/year2025/day10/part2/test_solver.ska)")
        );
        assert_eq!(
            trace_comment(&trace, DataKey::TraceLocation(0)).as_deref(),
            Some("trace location: test_solver::decode_button (tests/golden/aoc/year2025/day10/part2/test_solver.ska:112:25)")
        );
        assert!(trace_comment(&trace, DataKey::TraceLocation(1)).is_none());
        trace.strings[1] = "x".repeat(300).into_bytes();
        assert!(trace_comment(&trace, DataKey::TraceLocation(0))
            .unwrap()
            .ends_with("...:112:25)"));
    }

    #[test]
    fn every_data_category_has_a_stable_display_stem() {
        assert_eq!(data_category(DataKey::Table(0)), "table");
        assert_eq!(data_category(DataKey::TraceLocation(0)), "trace location");
    }
}

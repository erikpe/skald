//! Deterministic runtime-trace facts for the checked native pipeline.

use std::{collections::BTreeMap, path::Path};

use crate::{
    backend::{
        plan::{DataKey, LayoutDisposition, LayoutFact},
        planning::{TraceContext, TraceFacts, TraceLocation, TraceRequest},
        BackendError, BackendInput, RuntimeTracePolicy, Target,
    },
    identity::CallableId,
};

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct LocationKey {
    callable: CallableId,
    line: u64,
    column: u64,
}

struct PendingContext {
    name: Vec<u8>,
    path: Vec<u8>,
}

pub(in crate::backend) fn project_trace(
    input: BackendInput<'_>,
) -> Result<TraceFacts, BackendError> {
    if input.runtime_trace() == RuntimeTracePolicy::Omitted {
        return Ok(TraceFacts::default());
    }
    let program = input.program();
    let sources = input
        .sources()
        .expect("enabled backend input must retain its source database");
    let mut contexts = BTreeMap::new();
    let mut requests = Vec::new();
    for definition in program.executable_definitions() {
        let callable = definition.callable();
        let module = super::callable_names::module_for_callable(program, callable)?;
        let provenance = program
            .modules
            .get(module)
            .ok_or_else(|| error(callable, "runtime trace callable has no module provenance"))?;
        for span in std::iter::once(definition.span()).chain(
            definition.body().blocks.iter().flat_map(|block| {
                block
                    .instructions
                    .iter()
                    .map(|instruction| instruction.span())
                    .chain(block.terminator.iter().map(|terminator| terminator.span()))
            }),
        ) {
            if provenance.source_id() != span.source_id() {
                return Err(error(
                    callable,
                    "runtime trace span belongs to a different source than its callable",
                ));
            }
            let source = sources.get(span.source_id()).ok_or_else(|| {
                error(
                    callable,
                    "runtime trace span source is absent from the source database",
                )
            })?;
            let location = source.location(span.range().start()).ok_or_else(|| {
                error(
                    callable,
                    "runtime trace span start is not a valid source location",
                )
            })?;
            let line = u64::try_from(location.line).map_err(|_| {
                error(
                    callable,
                    "runtime trace source line cannot be represented by the runtime ABI",
                )
            })?;
            let column = u64::try_from(location.column).map_err(|_| {
                error(
                    callable,
                    "runtime trace source column cannot be represented by the runtime ABI",
                )
            })?;
            if let std::collections::btree_map::Entry::Vacant(entry) = contexts.entry(callable) {
                entry.insert(PendingContext {
                    name: super::callable_names::callable(program, callable)?.into_bytes(),
                    path: escape_path(provenance.source_location().trace_source_path()),
                });
            }
            requests.push((
                callable,
                span,
                LocationKey {
                    callable,
                    line,
                    column,
                },
            ));
        }
    }

    let mut sorted_contexts = contexts.into_iter().collect::<Vec<_>>();
    sorted_contexts.sort_by(|left, right| {
        (&left.1.name, &left.1.path, left.0).cmp(&(&right.1.name, &right.1.path, right.0))
    });
    let mut strings = Vec::new();
    let mut string_indices = BTreeMap::new();
    let mut context_indices = BTreeMap::new();
    let projected_contexts = sorted_contexts
        .iter()
        .enumerate()
        .map(|(index, (callable, context))| {
            context_indices.insert(*callable, index);
            TraceContext {
                name: DataKey::TraceBytes(intern_string(
                    &context.name,
                    &mut strings,
                    &mut string_indices,
                )),
                path: DataKey::TraceBytes(intern_string(
                    &context.path,
                    &mut strings,
                    &mut string_indices,
                )),
            }
        })
        .collect();
    let mut sorted_locations = requests.iter().map(|(_, _, key)| *key).collect::<Vec<_>>();
    sorted_locations.sort_unstable();
    sorted_locations.dedup();
    sorted_locations.sort_by(|left, right| {
        let left_context = &sorted_contexts[context_indices[&left.callable]].1;
        let right_context = &sorted_contexts[context_indices[&right.callable]].1;
        (
            &left_context.name,
            &left_context.path,
            left.line,
            left.column,
            left.callable,
        )
            .cmp(&(
                &right_context.name,
                &right_context.path,
                right.line,
                right.column,
                right.callable,
            ))
    });
    let location_indices = sorted_locations
        .iter()
        .enumerate()
        .map(|(index, key)| (*key, index))
        .collect::<BTreeMap<_, _>>();
    Ok(TraceFacts {
        record_layout: Some(LayoutFact {
            size: 16,
            alignment: 16,
            disposition: LayoutDisposition::Addressable,
        }),
        strings,
        contexts: projected_contexts,
        locations: sorted_locations
            .into_iter()
            .map(|key| TraceLocation {
                context: DataKey::TraceContext(context_indices[&key.callable]),
                line: key.line,
                column: key.column,
            })
            .collect(),
        requests: requests
            .into_iter()
            .map(|(callable, span, key)| TraceRequest {
                callable,
                span,
                location: DataKey::TraceLocation(location_indices[&key]),
            })
            .collect(),
    })
}

fn intern_string(
    value: &[u8],
    strings: &mut Vec<Vec<u8>>,
    indices: &mut BTreeMap<Vec<u8>, usize>,
) -> usize {
    if let Some(index) = indices.get(value) {
        return *index;
    }
    let index = strings.len();
    strings.push(value.to_vec());
    indices.insert(value.to_vec(), index);
    index
}

fn escape_path(path: &Path) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        escape_path_bytes(path.as_os_str().as_bytes())
    }
    #[cfg(not(unix))]
    {
        escape_path_bytes(path.to_string_lossy().as_bytes())
    }
}

fn escape_path_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut escaped = Vec::with_capacity(bytes.len());
    let mut remaining = bytes;
    while !remaining.is_empty() {
        match std::str::from_utf8(remaining) {
            Ok(valid) => {
                append_valid_path_bytes(&mut escaped, valid.as_bytes());
                break;
            }
            Err(invalid) => {
                let valid_length = invalid.valid_up_to();
                append_valid_path_bytes(&mut escaped, &remaining[..valid_length]);
                let invalid_length = invalid.error_len().unwrap_or(1);
                for byte in &remaining[valid_length..valid_length + invalid_length] {
                    append_hex_escape(&mut escaped, *byte);
                }
                remaining = &remaining[valid_length + invalid_length..];
            }
        }
    }
    escaped
}

fn append_valid_path_bytes(escaped: &mut Vec<u8>, bytes: &[u8]) {
    for byte in bytes {
        match byte {
            b'\\' => escaped.extend_from_slice(b"\\\\"),
            b'\n' => escaped.extend_from_slice(b"\\n"),
            b'\r' => escaped.extend_from_slice(b"\\r"),
            b'\t' => escaped.extend_from_slice(b"\\t"),
            0x00..=0x1f | 0x7f => append_hex_escape(escaped, *byte),
            _ => escaped.push(*byte),
        }
    }
}

fn append_hex_escape(escaped: &mut Vec<u8>, byte: u8) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    escaped.extend_from_slice(&[
        b'\\',
        b'x',
        HEX[(byte >> 4) as usize],
        HEX[(byte & 0xf) as usize],
    ]);
}

fn error(callable: CallableId, message: &str) -> BackendError {
    BackendError::new(Target::X86_64SysV, Some(callable), message)
}

#[cfg(test)]
mod tests {
    use super::escape_path_bytes;

    #[test]
    fn trace_paths_escape_controls_and_invalid_utf8_without_losing_bytes() {
        assert_eq!(
            escape_path_bytes(b"a\\b\n\r\t\0\x7f\xff"),
            br"a\\b\n\r\t\x00\x7f\xff"
        );
    }
}

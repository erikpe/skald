//! Deterministic private names for typed physical artifacts.
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    backend::{
        plan::{ArtifactId, Coordinator, DataKey, HelperFamily, LirCallableId, PlanError},
        selected::SelectionContext,
        x86_64_sysv::assembly_display::AssemblyDisplayNames,
    },
    identity::{CallableId, ExternalLinkId},
};

use super::ProgramError;

const MAX_STEM_BYTES: usize = 48;

pub(super) struct Symbols {
    names: BTreeMap<ArtifactId, String>,
}

impl Symbols {
    pub(super) fn new(
        context: &SelectionContext<'_>,
        mut external: BTreeMap<ExternalLinkId, String>,
        display: &AssemblyDisplayNames,
    ) -> Result<Self, ProgramError> {
        let mut ids = context
            .catalog()
            .plan()
            .artifacts()
            .map(|entry| entry.key)
            .collect::<BTreeSet<_>>();
        ids.extend(context.catalog().declarations().map(|entry| entry.key));
        ids.extend(
            context
                .catalog()
                .plan()
                .callables()
                .map(|entry| ArtifactId::Callable(entry.key)),
        );

        let names = ids
            .into_iter()
            .map(|id| -> Result<_, ProgramError> {
                let name = match id {
                    ArtifactId::Runtime(service) => runtime_symbol(service).to_owned(),
                    ArtifactId::TraceTls => crate::backend::RUNTIME_TRACE_TOP_SYMBOL.to_owned(),
                    ArtifactId::Callable(LirCallableId::Entry) => "main".to_owned(),
                    ArtifactId::External(key) => external
                        .remove(&key)
                        .filter(|name| !name.is_empty())
                        .ok_or(ProgramError::MissingDefinition(id))?,
                    ArtifactId::Callable(_) | ArtifactId::Data(_) => {
                        private_symbol(id, display.stem(id))
                    }
                };
                Ok((id, name))
            })
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        if !external.is_empty() {
            return Err(PlanError::UnknownDeclaration.into());
        }

        ensure_private_names_disjoint(&names)?;

        Ok(Self { names })
    }

    pub(super) fn name(&self, id: ArtifactId) -> String {
        self.names
            .get(&id)
            .cloned()
            .expect("closed typed dependency must have a symbol")
    }
}

// External aliases may intentionally share a spelling. Private definitions
// must be unique and disjoint from every fixed linker name.
fn ensure_private_names_disjoint(names: &BTreeMap<ArtifactId, String>) -> Result<(), ProgramError> {
    let mut private = BTreeSet::new();
    let mut fixed = BTreeSet::new();
    for (id, name) in names {
        match id {
            ArtifactId::Callable(LirCallableId::Entry)
            | ArtifactId::Runtime(_)
            | ArtifactId::External(_)
            | ArtifactId::TraceTls => {
                fixed.insert(name);
            }
            ArtifactId::Callable(_) | ArtifactId::Data(_) => {
                if !private.insert(name) {
                    return Err(ProgramError::SymbolCollision(name.clone()));
                }
            }
        }
    }
    if let Some(name) = private.intersection(&fixed).next() {
        return Err(ProgramError::SymbolCollision((*name).clone()));
    }
    Ok(())
}

fn private_symbol(id: ArtifactId, stem: Option<&str>) -> String {
    let (namespace, fallback) = match id {
        ArtifactId::Callable(_) => ("fn", "callable"),
        ArtifactId::Data(_) => ("data", "object"),
        _ => unreachable!("only private artifacts receive private symbols"),
    };
    let stem = normalize_stem(stem.unwrap_or(fallback));
    format!(".Lska_{namespace}_{stem}_{}", canonical_suffix(id))
}

fn normalize_stem(stem: &str) -> String {
    let mut result = String::new();
    for byte in stem.bytes() {
        let ch = if byte.is_ascii_alphanumeric() || byte == b'_' {
            byte as char
        } else {
            '_'
        };
        if ch == '_' && (result.is_empty() || result.ends_with('_')) {
            continue;
        }
        if result.len() == MAX_STEM_BYTES {
            break;
        }
        result.push(ch);
    }
    while result.ends_with('_') {
        result.pop();
    }
    if result.is_empty() {
        "artifact".to_owned()
    } else {
        result
    }
}

/// A tagged encoding of the typed identity, independent of catalog iteration
/// order and display text. Prefixes separate the member and data namespaces.
fn canonical_suffix(id: ArtifactId) -> String {
    match id {
        ArtifactId::Callable(LirCallableId::Source(source)) => match source {
            CallableId::Function(key) => format!("f{}", key.index()),
            CallableId::StaticInitializer(key) => {
                format!("si_c{}_s{}", key.class().index(), key.field().index())
            }
            CallableId::Initializer(key) => {
                format!("in_c{}_i{}", key.class().index(), key.index())
            }
            CallableId::CopyConstructor(key) => {
                format!("cc_c{}_i{}", key.class().index(), key.index())
            }
            CallableId::CopyAssignment(key) => {
                format!("ca_c{}_i{}", key.class().index(), key.index())
            }
            CallableId::Destructor(key) => {
                format!("dt_c{}_i{}", key.class().index(), key.index())
            }
            CallableId::Method(key) => {
                format!("m_c{}_i{}", key.class().index(), key.index())
            }
        },
        ArtifactId::Callable(LirCallableId::Helper(key)) => format!(
            "h{}_l{}_s{}",
            helper_family_index(key.family),
            key.layout.index(),
            key.signature.index()
        ),
        ArtifactId::Callable(LirCallableId::Coordinator(kind)) => match kind {
            Coordinator::Initializer => "coord_init".to_owned(),
            Coordinator::Finalizer => "coord_final".to_owned(),
        },
        ArtifactId::Callable(LirCallableId::TargetThunk(key)) => {
            format!("th_f{}_s{}", key.family, key.specialization)
        }
        ArtifactId::Data(key) => match key {
            DataKey::FailureMessage(message) => format!("fm{}", message as usize),
            DataKey::Table(index) => format!("t{index}"),
            DataKey::Literal(key) => format!("l{}", key.index()),
            DataKey::ClassDispatch(key) => format!("cd{}", key.index()),
            DataKey::ArrayDescriptor(key) => format!("ad{}", key.index()),
            DataKey::OptionalBoxDescriptor(key) => format!("ob{}", key.index()),
            DataKey::Static(key) => {
                format!("st_c{}_s{}", key.class().index(), key.index())
            }
            DataKey::TraceBytes(index) => format!("tb{index}"),
            DataKey::TraceContext(index) => format!("tc{index}"),
            DataKey::TraceLocation(index) => format!("tl{index}"),
        },
        _ => unreachable!("fixed linker names have no private suffix"),
    }
}

fn helper_family_index(family: HelperFamily) -> usize {
    family as usize
}

fn runtime_symbol(service: crate::backend::plan::RuntimeService) -> &'static str {
    use crate::backend::plan::RuntimeService::*;
    match service {
        Allocate => "ska_rt_alloc",
        Free => "ska_rt_free",
        Panic => "ska_rt_panic",
        IoStandardHandle => "ska_rt_io_standard_handle",
        IoOpen => "ska_rt_io_open",
        IoRead => "ska_rt_io_read",
        IoWrite => "ska_rt_io_write",
        IoClose => "ska_rt_io_close",
        MathRemTrunc => "ska_rt_math_rem_trunc",
        MathRemainderNearest => "ska_rt_math_remainder_nearest",
        MathScalePow2 => "ska_rt_math_scale_pow2",
        MathExp => "ska_rt_math_exp",
        MathExp2 => "ska_rt_math_exp2",
        MathExpM1 => "ska_rt_math_exp_m1",
        MathLn => "ska_rt_math_ln",
        MathLog2 => "ska_rt_math_log2",
        MathLog10 => "ska_rt_math_log10",
        MathLn1p => "ska_rt_math_ln_1p",
        MathAsin => "ska_rt_math_asin",
        MathAcos => "ska_rt_math_acos",
        MathAtan => "ska_rt_math_atan",
        MathSinh => "ska_rt_math_sinh",
        MathCosh => "ska_rt_math_cosh",
        MathTanh => "ska_rt_math_tanh",
        MathAsinh => "ska_rt_math_asinh",
        MathAcosh => "ska_rt_math_acosh",
        MathAtanh => "ska_rt_math_atanh",
        MathAtan2 => "ska_rt_math_atan2",
        MathSin => "ska_rt_math_sin",
        MathCos => "ska_rt_math_cos",
        MathTan => "ska_rt_math_tan",
        MathCbrt => "ska_rt_math_cbrt",
        MathErf => "ska_rt_math_erf",
        MathErfc => "ska_rt_math_erfc",
        MathHypot => "ska_rt_math_hypot",
        MathPow => "ska_rt_math_pow",
        MathFma => "ska_rt_math_fma",
        AbiMarker => crate::backend::RUNTIME_ABI_MARKER_SYMBOL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::plan::TargetThunkKey;
    use crate::identity::{ClassId, ExternalLinkId, FunctionId, MethodId};

    #[test]
    fn private_names_escape_bound_and_disambiguate_equal_stems() {
        let first = ArtifactId::Callable(LirCallableId::Source(CallableId::Function(
            FunctionId::new(1),
        )));
        let second = ArtifactId::Callable(LirCallableId::Source(CallableId::Function(
            FunctionId::new(2),
        )));
        let raw = format!("a::b<#雪> {}", "x".repeat(200));
        let one = private_symbol(first, Some(&raw));
        let two = private_symbol(second, Some(&raw));
        assert_ne!(one, two);
        assert!(one.starts_with(".Lska_fn_a_b_"));
        assert!(one.len() < 100);
        assert!(one
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'.'));
        assert_eq!(private_symbol(first, None), ".Lska_fn_callable_f1");
        assert_eq!(private_symbol(first, Some("###")), ".Lska_fn_artifact_f1");
    }

    #[test]
    fn maximal_identity_and_block_number_fit_a_bounded_label() {
        let id = ArtifactId::Callable(LirCallableId::TargetThunk(TargetThunkKey {
            family: usize::MAX,
            specialization: usize::MAX,
        }));
        let symbol = private_symbol(id, Some(&"long".repeat(100)));
        let block_label_length = symbol.len() + "_b".len() + usize::MAX.to_string().len();
        assert!(block_label_length <= 160, "{symbol}");
    }

    #[test]
    fn private_names_cannot_shadow_fixed_names_or_each_other() {
        let function = ArtifactId::Callable(LirCallableId::Source(CallableId::Function(
            FunctionId::new(0),
        )));
        let other = ArtifactId::Callable(LirCallableId::Source(CallableId::Function(
            FunctionId::new(1),
        )));
        let external = ArtifactId::External(ExternalLinkId::new(0));
        let mut names = BTreeMap::from([
            (function, ".Lska_fn_example_f0".to_owned()),
            (external, "shared_external".to_owned()),
        ]);
        assert!(ensure_private_names_disjoint(&names).is_ok());
        names.insert(external, ".Lska_fn_example_f0".to_owned());
        assert!(matches!(
            ensure_private_names_disjoint(&names),
            Err(ProgramError::SymbolCollision(_))
        ));
        names.insert(external, "shared_external".to_owned());
        names.insert(other, ".Lska_fn_example_f0".to_owned());
        assert!(matches!(
            ensure_private_names_disjoint(&names),
            Err(ProgramError::SymbolCollision(_))
        ));
    }

    #[test]
    fn typed_suffixes_separate_callable_families_and_data() {
        let function = ArtifactId::Callable(LirCallableId::Source(CallableId::Function(
            FunctionId::new(0),
        )));
        let method = ArtifactId::Callable(LirCallableId::Source(CallableId::Method(
            MethodId::new(ClassId::new(0), 0),
        )));
        let data = ArtifactId::Data(DataKey::ClassDispatch(ClassId::new(0)));
        let names = [function, method, data]
            .into_iter()
            .rev()
            .map(|id| private_symbol(id, Some("same")))
            .collect::<BTreeSet<_>>();
        assert_eq!(names.len(), 3);
        assert_eq!(
            private_symbol(method, Some("same")),
            ".Lska_fn_same_m_c0_i0"
        );
        assert_eq!(private_symbol(data, Some("same")), ".Lska_data_same_cd0");
    }
}

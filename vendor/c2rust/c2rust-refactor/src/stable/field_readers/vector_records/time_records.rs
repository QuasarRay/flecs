use super::{
    aliases, declaration_span, known_type_namespace, parse, public_module, qualified_core_type,
    record, resolve_alias, simple_name,
};
use crate::field_readers::Changes;
use proc_macro2::TokenStream;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::{fs, io};
use syn::{spanned::Spanned, Fields, FnArg, Item, ItemFn, Meta, Pat, ReturnType, Visibility};

const CANONICAL: &str = "src/misc.rs";
const NAME: &str = "ecs_time_t";
pub(super) const REEXPORT: &str = "pub use crate::src::misc::ecs_time_t;";

const METHOD: &str = "\nimpl ecs_time_t {\n    pub fn as_secs_f64(&self) -> f64 {\n        self.sec as ::core::ffi::c_double\n            + self.nanosec as ::core::ffi::c_double / 1_000_000_000.0\n    }\n}\n";

fn layout(source: &str, file: &syn::File) -> Option<()> {
    let items = &file.items;
    fn shadows(name: &syn::Ident) -> bool {
        matches!(name.to_string().as_str(), "u32" | "f64")
    }
    if !file.attrs.is_empty()
        || !known_type_namespace(source, items)
        || items.iter().any(|item| match item {
            Item::Type(t) => !t.attrs.is_empty() || shadows(&t.ident),
            Item::Struct(t) => shadows(&t.ident),
            Item::Enum(t) => shadows(&t.ident),
            Item::Union(t) => shadows(&t.ident),
            Item::Trait(t) => shadows(&t.ident),
            Item::TraitAlias(t) => shadows(&t.ident),
            Item::Mod(_) => true,
            _ => false,
        })
    {
        return None;
    }
    let decl = record(items, NAME)?;
    let Fields::Named(fields) = &decl.fields else {
        return None;
    };
    let aliases = aliases(items);
    (fields.named.len() == 2
        && fields
            .named
            .iter()
            .zip(["sec", "nanosec"])
            .all(|(f, name)| {
                f.attrs.is_empty()
                    && matches!(f.vis, Visibility::Public(_))
                    && f.ident.as_ref().is_some_and(|id| id == name)
                    && resolve_alias(&f.ty, &aliases)
                        .and_then(simple_name)
                        .as_deref()
                        == Some("u32")
            }))
    .then_some(())
}

/// Require the exact known C2Rust arithmetic token sequence, not a match
/// on a function label or a loose string search. Normalization changes
/// whitespace/comments only. Every floating-point operation and its
/// grouping is retained; the zero initialization and assignment are
/// unobservable because the temporary is overwritten before being read.
fn converter(f: &ItemFn, source: &str) -> Option<()> {
    let [attr] = f.attrs.as_slice() else {
        return None;
    };
    let sig = &f.sig;
    if sig.ident != "ecs_time_to_double"
        || !matches!(&attr.meta, Meta::Path(p) if p.is_ident("no_mangle"))
        || !matches!(f.vis, Visibility::Public(_))
        || sig.unsafety.is_none()
        || sig.asyncness.is_some()
        || sig.constness.is_some()
        || sig.variadic.is_some()
        || !sig.generics.params.is_empty()
        || sig.generics.where_clause.is_some()
        || sig.abi.as_ref()?.name.as_ref()?.value() != "C"
        || sig.inputs.len() != 1
    {
        return None;
    }
    let FnArg::Typed(arg) = sig.inputs.first()? else {
        return None;
    };
    let Pat::Ident(param) = arg.pat.as_ref() else {
        return None;
    };
    let ReturnType::Type(_, output) = &sig.output else {
        return None;
    };
    if !arg.attrs.is_empty()
        || !param.attrs.is_empty()
        || param.ident != "t"
        || param.subpat.is_some()
        || param.by_ref.is_some()
        || simple_name(&arg.ty).as_deref() != Some(NAME)
        || !qualified_core_type(output, "c_double")
    {
        return None;
    }
    let actual = source
        .get(f.block.span().byte_range())?
        .parse::<TokenStream>()
        .ok()?;
    let expected = r#"{
        let mut result: ::core::ffi::c_double = 0.;
        result = t.sec as ::core::ffi::c_double;
        return result + t.nanosec as ::core::ffi::c_double
            / 1000000000 as ::core::ffi::c_int as ::core::ffi::c_double;
    }"#
    .parse::<TokenStream>()
    .ok()?;
    (actual.to_string() == expected.to_string()).then_some(())
}

pub(in crate::field_readers) fn plan(
    crate_dir: &Path,
    inputs: &HashSet<PathBuf>,
    changes: &mut Changes,
) -> io::Result<(usize, usize)> {
    let root = crate_dir.join("lib.rs");
    let canonical = crate_dir.join(CANONICAL);
    if !inputs.contains(&root) || !inputs.contains(&canonical) {
        return Ok((0, 0));
    }
    let Some(root_ast) = parse(&fs::read_to_string(&root)?) else {
        return Ok((0, 0));
    };
    let correct_module = || {
        let (_, src) = public_module(&root_ast.items, "src")?.content.as_ref()?;
        public_module(src, "misc")?.content.is_none().then_some(())
    };
    if correct_module().is_none() {
        return Ok((0, 0));
    }
    let source = fs::read_to_string(&canonical)?;
    let candidate = changes
        .get(&canonical)
        .map_or(source.as_str(), |(_, current)| current.as_str());
    let Some(ast) = parse(candidate) else {
        return Ok((0, 0));
    };
    if layout(candidate, &ast).is_none()
        || !ast
            .items
            .iter()
            .any(|item| matches!(item, Item::Fn(f) if converter(f, candidate).is_some()))
    {
        return Ok((0, 0));
    }
    let mut method_count = 0;
    if !candidate.ends_with(METHOD) {
        if ast.items.iter().any(|item| matches!(item, Item::Impl(_))) {
            return Ok((0, 0));
        }
        let mut rewritten = candidate.to_owned();
        rewritten.push_str(METHOD);
        changes.insert(canonical.clone(), (source, rewritten));
        method_count = 1;
    }

    let mut reexports = 0;
    for file in inputs {
        if file == &root || file == &canonical {
            continue;
        }
        let source = fs::read_to_string(file)?;
        if !source.contains("struct ecs_time_t") {
            continue;
        }
        let candidate = changes
            .get(file)
            .map_or(source.as_str(), |(_, current)| current.as_str());
        let Some(ast) = parse(candidate) else {
            continue;
        };
        if layout(candidate, &ast).is_none()
            || ast.items.iter().any(|item| matches!(item, Item::Impl(_)))
        {
            continue;
        }
        let Some(decl) = record(&ast.items, NAME) else {
            continue;
        };
        let Some(span) = declaration_span(&ast.items, decl, candidate) else {
            continue;
        };
        let mut rewritten = candidate.to_owned();
        rewritten.replace_range(span, REEXPORT);
        changes.insert(file.clone(), (source, rewritten));
        reexports += 1;
    }
    Ok((method_count, reexports))
}

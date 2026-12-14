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

const SUBTRACT_METHOD: &str = r#"
impl ecs_time_t {
    /// Subtract a timestamp using Flecs' wrapping seconds and nanosecond borrow.
    pub fn wrapping_sub(self, earlier: Self) -> Self {
        let sec = self.sec.wrapping_sub(earlier.sec);
        let nanosec = self.nanosec.wrapping_sub(earlier.nanosec);
        if self.nanosec >= earlier.nanosec {
            Self { sec, nanosec }
        } else {
            Self { sec: sec.wrapping_sub(1), nanosec: nanosec.wrapping_add(1_000_000_000) }
        }
    }
}
"#;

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

fn exported<'a>(f: &'a ItemFn, name: &str, params: &[&str]) -> Option<&'a syn::Type> {
    let [attr] = f.attrs.as_slice() else {
        return None;
    };
    let sig = &f.sig;
    if sig.ident != name
        || !matches!(&attr.meta, Meta::Path(p) if p.is_ident("no_mangle"))
        || !matches!(f.vis, Visibility::Public(_))
        || sig.unsafety.is_none()
        || sig.asyncness.is_some()
        || sig.constness.is_some()
        || sig.variadic.is_some()
        || !sig.generics.params.is_empty()
        || sig.generics.where_clause.is_some()
        || sig.abi.as_ref()?.name.as_ref()?.value() != "C"
        || sig.inputs.len() != params.len()
    {
        return None;
    }
    for (arg, name) in sig.inputs.iter().zip(params) {
        let FnArg::Typed(arg) = arg else {
            return None;
        };
        let Pat::Ident(param) = arg.pat.as_ref() else {
            return None;
        };
        if !arg.attrs.is_empty()
            || !param.attrs.is_empty()
            || param.ident != *name
            || param.subpat.is_some()
            || param.by_ref.is_some()
            || simple_name(&arg.ty).as_deref() != Some(NAME)
        {
            return None;
        }
    }
    let ReturnType::Type(_, output) = &sig.output else {
        return None;
    };
    Some(output)
}

/// Match token spelling and grouping, ignoring whitespace but retaining
/// source bodies that contain comments.
fn exact_body(f: &ItemFn, source: &str, expected: &str) -> Option<()> {
    let body = source.get(f.block.span().byte_range())?;
    if body.contains("//") || body.contains("/*") {
        return None;
    }
    let actual = body.parse::<TokenStream>().ok()?;
    let expected = expected.parse::<TokenStream>().ok()?;
    (actual.to_string() == expected.to_string()).then_some(())
}

fn converter(f: &ItemFn, source: &str) -> Option<()> {
    let output = exported(f, "ecs_time_to_double", &["t"])?;
    if !qualified_core_type(output, "c_double") {
        return None;
    }
    // Preserve the arithmetic order; the initialized temporary is overwritten.
    exact_body(
        f,
        source,
        r#"{
        let mut result: ::core::ffi::c_double = 0.;
        result = t.sec as ::core::ffi::c_double;
        return result + t.nanosec as ::core::ffi::c_double
            / 1000000000 as ::core::ffi::c_int as ::core::ffi::c_double;
    }"#,
    )
}

fn subtractor(f: &ItemFn, source: &str, items: &[Item]) -> Option<()> {
    let output = exported(f, "ecs_time_sub", &["t1", "t2"])?;
    if simple_name(output).as_deref() != Some(NAME)
        || resolve_alias(&syn::parse_quote!(uint32_t), &aliases(items))
            .and_then(simple_name)
            .as_deref()
            != Some("u32")
    {
        return None;
    }
    exact_body(
        f,
        source,
        r#"{
        let mut result: ecs_time_t = ecs_time_t { sec: 0, nanosec: 0 };
        if t1.nanosec >= t2.nanosec {
            result.nanosec = t1.nanosec.wrapping_sub(t2.nanosec);
            result.sec = t1.sec.wrapping_sub(t2.sec);
        } else {
            result.nanosec = t1.nanosec.wrapping_sub(t2.nanosec).wrapping_add(1000000000 as uint32_t);
            result.sec = t1.sec.wrapping_sub(t2.sec).wrapping_sub(1 as uint32_t);
        }
        return result;
    }"#,
    )
}

/// Keep the exported name, ABI, arguments and return type. Only the
/// two complete arithmetic proofs above permit safe Rust entrypoints.
fn safe_export_edits<'a>(
    f: &ItemFn,
    source: &str,
    body: &'a str,
    edits: &mut Vec<(std::ops::Range<usize>, &'a str)>,
) {
    let remove_keyword = |mut span: std::ops::Range<usize>| {
        if source.as_bytes().get(span.end) == Some(&b' ') {
            span.end += 1;
        }
        span
    };
    if let Some(unsafe_kw) = f.sig.unsafety {
        edits.push((remove_keyword(unsafe_kw.span.byte_range()), ""));
    }
    for arg in &f.sig.inputs {
        if let FnArg::Typed(arg) = arg {
            if let Pat::Ident(pat) = arg.pat.as_ref() {
                if let Some(mutability) = pat.mutability {
                    edits.push((remove_keyword(mutability.span.byte_range()), ""));
                }
            }
        }
    }
    edits.push((f.block.span().byte_range(), body));
}

pub(in crate::field_readers) fn plan(
    crate_dir: &Path,
    inputs: &HashSet<PathBuf>,
    changes: &mut Changes,
) -> io::Result<(usize, usize, usize)> {
    let root = crate_dir.join("lib.rs");
    let canonical = crate_dir.join(CANONICAL);
    if !inputs.contains(&root) || !inputs.contains(&canonical) {
        return Ok((0, 0, 0));
    }
    let Some(root_ast) = parse(&fs::read_to_string(&root)?) else {
        return Ok((0, 0, 0));
    };
    let correct_module = || {
        let (_, src) = public_module(&root_ast.items, "src")?.content.as_ref()?;
        public_module(src, "misc")?.content.is_none().then_some(())
    };
    if correct_module().is_none() {
        return Ok((0, 0, 0));
    }
    let source = fs::read_to_string(&canonical)?;
    let candidate = changes
        .get(&canonical)
        .map_or(source.as_str(), |(_, current)| current.as_str());
    let Some(ast) = parse(candidate) else {
        return Ok((0, 0, 0));
    };
    if layout(candidate, &ast).is_none() {
        return Ok((0, 0, 0));
    }
    let Some(converter) = ast.items.iter().find_map(|item| match item {
        Item::Fn(f) if converter(f, candidate).is_some() => Some(f),
        _ => None,
    }) else {
        return Ok((0, 0, 0));
    };
    let subtractor = ast.items.iter().find_map(|item| match item {
        Item::Fn(f) if subtractor(f, candidate, &ast.items).is_some() => Some(f),
        _ => None,
    });
    let mut method_count = 0;
    let (prior, already_has_subtract) = candidate
        .strip_suffix(SUBTRACT_METHOD)
        .map_or((candidate, false), |prefix| (prefix, true));
    let already_has_converter = prior.ends_with(METHOD);
    if !already_has_converter && ast.items.iter().any(|item| matches!(item, Item::Impl(_))) {
        return Ok((0, 0, 0));
    }
    let mut edits = Vec::new();
    safe_export_edits(
        converter,
        candidate,
        "{\n    t.as_secs_f64()\n}",
        &mut edits,
    );
    if let Some(f) = subtractor {
        safe_export_edits(f, candidate, "{\n    t1.wrapping_sub(t2)\n}", &mut edits);
    }
    edits.sort_unstable_by_key(|(span, _)| std::cmp::Reverse(span.start));
    let mut rewritten = candidate.to_owned();
    for (span, edit) in edits {
        rewritten.replace_range(span, edit);
    }
    if !already_has_converter {
        rewritten.push_str(METHOD);
        method_count += 1;
    }
    if !already_has_subtract && subtractor.is_some() {
        rewritten.push_str(SUBTRACT_METHOD);
        method_count += 1;
    }
    changes.insert(canonical.clone(), (source, rewritten));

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
    Ok((
        method_count,
        reexports,
        1 + usize::from(subtractor.is_some()),
    ))
}

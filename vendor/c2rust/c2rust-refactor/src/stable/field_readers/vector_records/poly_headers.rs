use super::{
    aliases, declaration_span, known_type_namespace, parse, public_module, qualified_core_type,
    record, resolve_alias, simple_name,
};
use crate::field_readers::Changes;
use std::{
    collections::{BTreeMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
};
use syn::{Expr, Fields, Item, ItemStruct, Lit, Type, Visibility};

const CANONICAL: &str = "src/poly.rs";
const HEADER: &str = "ecs_header_t";
const MIXINS: &str = "ecs_mixins_t";
pub(super) const HEADER_USE: &str = "pub use crate::src::poly::ecs_header_t;";
pub(super) const MIXINS_USE: &str = "pub use crate::src::poly::ecs_mixins_t;";

fn fields<'a, const N: usize>(
    record: &'a ItemStruct,
    names: [&str; N],
    aliases: &BTreeMap<String, &'a Type>,
) -> Option<[&'a Type; N]> {
    let Fields::Named(fields) = &record.fields else {
        return None;
    };
    if fields.named.len() != N {
        return None;
    }
    fields
        .named
        .iter()
        .zip(names)
        .map(|(field, name)| {
            if field.attrs.is_empty()
                && matches!(field.vis, Visibility::Public(_))
                && field.ident.as_ref().is_some_and(|id| id == name)
            {
                resolve_alias(&field.ty, aliases)
            } else {
                None
            }
        })
        .collect::<Option<Vec<_>>>()?
        .try_into()
        .ok()
}

fn prove<'a>(source: &str, file: &'a syn::File) -> Option<(&'a ItemStruct, &'a ItemStruct)> {
    let items = &file.items;
    if !file.attrs.is_empty()
        || !known_type_namespace(source, items)
        || items.iter().any(|item| match item {
            Item::Type(t) => !t.attrs.is_empty() || t.ident == "i32",
            Item::Trait(t) => t.ident == "i32",
            Item::TraitAlias(t) => t.ident == "i32",
            Item::Impl(_) | Item::Mod(_) => true,
            _ => false,
        })
    {
        return None;
    }
    let aliases = aliases(items);
    let header = record(items, HEADER)?;
    let mixins = record(items, MIXINS)?;
    let [kind, refcount, Type::Ptr(mixin_pointer)] =
        fields(header, ["type_0", "refcount", "mixins"], &aliases)?
    else {
        return None;
    };
    let [Type::Ptr(type_name), Type::Array(elems)] =
        fields(mixins, ["type_name", "elems"], &aliases)?
    else {
        return None;
    };
    let is_i32 = |ty| simple_name(ty).as_deref() == Some("i32");
    let len_is_four = matches!(&elems.len, Expr::Lit(e)
        if e.attrs.is_empty() && matches!(&e.lit, Lit::Int(n) if n.suffix().is_empty()
            && n.base10_parse::<u8>().ok() == Some(4)));
    (is_i32(kind)
        && is_i32(refcount)
        && mixin_pointer.mutability.is_some()
        && mixin_pointer.const_token.is_none()
        && resolve_alias(&mixin_pointer.elem, &aliases)
            .and_then(simple_name)
            .as_deref()
            == Some(MIXINS)
        && type_name.const_token.is_some()
        && type_name.mutability.is_none()
        && qualified_core_type(&type_name.elem, "c_char")
        && resolve_alias(&elems.elem, &aliases).is_some_and(is_i32)
        && len_is_four)
        .then_some((header, mixins))
}

/// Unify the whole closed pair or leave both declarations unchanged.
/// This changes no pointer mutability, layout, borrow or dereference.
pub(in crate::field_readers) fn plan(
    crate_dir: &Path,
    inputs: &HashSet<PathBuf>,
    changes: &mut Changes,
) -> io::Result<usize> {
    let root = crate_dir.join("lib.rs");
    let canonical = crate_dir.join(CANONICAL);
    if !inputs.contains(&root) || !inputs.contains(&canonical) {
        return Ok(0);
    }
    let Some(root_ast) = parse(&fs::read_to_string(&root)?) else {
        return Ok(0);
    };
    let correct_module = || {
        let (_, src) = public_module(&root_ast.items, "src")?.content.as_ref()?;
        public_module(src, "poly")?.content.is_none().then_some(())
    };
    if correct_module().is_none() {
        return Ok(0);
    }
    let original = fs::read_to_string(&canonical)?;
    let canonical_src = changes
        .get(&canonical)
        .map_or(original.as_str(), |(_, current)| current.as_str());
    if parse(canonical_src)
        .as_ref()
        .and_then(|ast| prove(canonical_src, ast))
        .is_none()
    {
        return Ok(0);
    }

    let mut groups = 0;
    for file in inputs {
        if file == &root || file == &canonical {
            continue;
        }
        let source = fs::read_to_string(file)?;
        if !source.contains("struct ecs_header_t") || !source.contains("struct ecs_mixins_t") {
            continue;
        }
        let candidate = changes
            .get(file)
            .map_or(source.as_str(), |(_, current)| current.as_str());
        let Some(ast) = parse(candidate) else {
            continue;
        };
        let Some((header, mixins)) = prove(candidate, &ast) else {
            continue;
        };
        let (Some(a), Some(b)) = (
            declaration_span(&ast.items, header, candidate),
            declaration_span(&ast.items, mixins, candidate),
        ) else {
            continue;
        };
        let mut edits = [(a, HEADER_USE), (b, MIXINS_USE)];
        edits.sort_unstable_by_key(|(span, _)| std::cmp::Reverse(span.start));
        let mut rewritten = candidate.to_owned();
        for (span, replacement) in edits {
            rewritten.replace_range(span, replacement);
        }
        changes.insert(file.clone(), (source, rewritten));
        groups += 1;
    }
    Ok(groups)
}

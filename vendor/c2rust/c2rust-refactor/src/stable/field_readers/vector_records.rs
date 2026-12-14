mod allocator_group;
mod bitset;
mod entity_desc;
mod poly_headers;
mod query_terms;
mod stack_reads;
mod table_type;
mod time_records;

pub(super) use allocator_group::plan as plan_allocators;
pub(super) use bitset::plan as plan_bitsets;
pub(super) use entity_desc::plan as plan_entity_desc;
pub(super) use poly_headers::plan as plan_poly_headers;
pub(super) use query_terms::plan as plan_query_terms;
pub(super) use table_type::plan as plan_table_types;
pub(super) use time_records::plan as plan_time_records;

use super::{c_record, simple_name, Changes};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use syn::{
    spanned::Spanned, Fields, Item, ItemMod, ItemStruct, Meta, PathArguments, Type, Visibility,
};

const RECORD: &str = "ecs_vec_t";
const CANONICAL: &str = "src/datastructures/vec.rs";
const REEXPORT: &str = "pub use crate::src::datastructures::vec::ecs_vec_t;";

fn public_module<'a>(items: &'a [Item], name: &str) -> Option<&'a ItemMod> {
    items.iter().find_map(|item| {
        let Item::Mod(item) = item else { return None };
        (item.ident == name && item.attrs.is_empty() && matches!(item.vis, Visibility::Public(_)))
            .then_some(item)
    })
}

/// Verify the ordinary module declarations that determine the canonical path.
/// Don't infer Rust module names from filenames alone.
fn has_canonical_module(root: &syn::File, name: &str) -> Option<()> {
    let (_, src) = public_module(&root.items, "src")?.content.as_ref()?;
    let (_, ds) = public_module(src, "datastructures")?.content.as_ref()?;
    public_module(ds, name)?.content.is_none().then_some(())
}

fn record<'a>(items: &'a [Item], name: &str) -> Option<&'a ItemStruct> {
    let record = items.iter().find_map(|item| match item {
        Item::Struct(it) if it.ident == name => Some(it),
        _ => None,
    })?;
    if !c_record(record) || record.attrs.len() != 2 {
        return None;
    }
    let derive = record
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("derive"))?;
    let derives = derive
        .parse_args_with(
            syn::punctuated::Punctuated::<syn::Ident, syn::Token![,]>::parse_terminated,
        )
        .ok()?;
    if derives.len() != 2 || derives[0] != "Copy" || derives[1] != "Clone" {
        return None;
    }
    Some(record)
}

fn qualified_core_type(ty: &Type, name: &str) -> bool {
    let Type::Path(path) = ty else { return false };
    let p = &path.path;
    path.qself.is_none()
        && p.leading_colon.is_some()
        && p.segments.len() == 3
        && p.segments[0].ident == "core"
        && p.segments[1].ident == "ffi"
        && p.segments[2].ident == name
        && p.segments
            .iter()
            .all(|s| matches!(s.arguments, PathArguments::None))
}

pub(super) fn known_type_namespace(source: &str, items: &[Item]) -> bool {
    items.iter().all(|item| match item {
        Item::Use(it) => {
            it.attrs.is_empty()
                && (matches!(
                    source.get(it.span().byte_range()),
                    Some("use ::c2rust_bitfields;")
                        | Some("use ::libc;")
                        | Some(REEXPORT)
                        | Some(bitset::REEXPORT)
                        | Some(query_terms::TERM_USE)
                        | Some(query_terms::REF_USE)
                        | Some(table_type::REEXPORT)
                        | Some(time_records::REEXPORT)
                        | Some(poly_headers::HEADER_USE)
                        | Some(poly_headers::MIXINS_USE)
                        | Some(entity_desc::REEXPORT)
                        | Some(entity_desc::VALUE_REEXPORT)
                ) || source
                    .get(it.span().byte_range())
                    .is_some_and(|s| allocator_group::REEXPORTS.contains(&s)))
        }
        // Unexpanded items or crate aliases can change the meaning of
        // primitive type names and canonical core paths.
        Item::ExternCrate(_) | Item::Macro(_) => false,
        Item::Struct(it) => !matches!(it.ident.to_string().as_str(), "i32" | "u64"),
        Item::Enum(it) => !matches!(it.ident.to_string().as_str(), "i32" | "u64"),
        Item::Union(it) => !matches!(it.ident.to_string().as_str(), "i32" | "u64"),
        Item::Mod(it) => !matches!(it.ident.to_string().as_str(), "i32" | "u64"),
        _ => true,
    })
}

pub(super) fn resolve_alias<'a>(mut ty: &'a Type, aliases: &BTreeMap<String, &'a Type>) -> Option<&'a Type> {
    let mut seen = BTreeSet::new();
    while let Some(name) = simple_name(ty) {
        let Some(alias) = aliases.get(&name) else {
            break;
        };
        if !seen.insert(name) {
            return None;
        }
        ty = alias;
    }
    Some(ty)
}

fn integer<'a>(ty: &'a Type, aliases: &BTreeMap<String, &'a Type>) -> Option<&'static str> {
    let ty = resolve_alias(ty, aliases)?;
    if qualified_core_type(ty, "c_int") {
        return Some("::core::ffi::c_int");
    }
    (simple_name(ty).as_deref() == Some("i32")).then_some("i32")
}

pub(super) fn aliases(items: &[Item]) -> BTreeMap<String, &Type> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Type(t)
                if t.attrs.is_empty()
                    && t.generics.params.is_empty()
                    && t.generics.where_clause.is_none() =>
            {
                Some((t.ident.to_string(), t.ty.as_ref()))
            }
            _ => None,
        })
        .collect()
}

fn declaration_span(
    items: &[Item],
    decl: &ItemStruct,
    source: &str,
) -> Option<std::ops::Range<usize>> {
    if items.iter().any(|item| {
        matches!(item, Item::Impl(i) if matches!(i.self_ty.as_ref(), Type::Path(p)
            if p.path.segments.last().is_some_and(|s| s.ident == decl.ident)))
    }) {
        return None;
    }
    let replace = decl.span().byte_range();
    let previous = source.get(replace.clone())?;
    (previous.starts_with("#[") && !previous.contains("//") && !previous.contains("/*"))
        .then_some(replace)
}

/// Strict subset of the legacy definition reorganization: this vector
/// has one opaque pointer followed by two integers, and the pass
/// admits no user-specified layout, trait, or field-type differences.
fn vector_layout(items: &[Item], record: &ItemStruct) -> Option<[&'static str; 2]> {
    let aliases = aliases(items);
    let Fields::Named(fields) = &record.fields else {
        return None;
    };
    if fields.named.len() != 3 {
        return None;
    }
    let mut fields = fields.named.iter();
    let mut next = |name| {
        let f = fields.next()?;
        (f.attrs.is_empty()
            && f.ident.as_ref().is_some_and(|id| id == name)
            && matches!(f.vis, Visibility::Public(_)))
        .then_some(&f.ty)
    };
    let Type::Ptr(array) = next("array")? else {
        return None;
    };
    if array.mutability.is_none() || !qualified_core_type(&array.elem, "c_void") {
        return None;
    }
    Some([
        integer(next("count")?, &aliases)?,
        integer(next("size")?, &aliases)?,
    ])
}

fn parse(source: &str) -> Option<syn::File> {
    if source.starts_with('\u{feff}')
        || source.contains("\r\n")
        || source.starts_with("#!") && !source.starts_with("#![")
    {
        return None;
    }
    syn::parse_file(source).ok()
}

fn is_public_c_export(item: &Item, name: &str) -> bool {
    let Item::Fn(f) = item else { return false };
    let [attr] = f.attrs.as_slice() else {
        return false;
    };
    matches!(f.vis, Visibility::Public(_))
        && f.sig.ident == name
        && f.sig
            .abi
            .as_ref()
            .and_then(|a| a.name.as_ref())
            .is_some_and(|n| n.value() == "C")
        && matches!(&attr.meta, Meta::Path(p) if p.is_ident("no_mangle"))
}

/// The canonical and duplicate Rust types differ only in which file
/// declared them. Keep the old public paths as re-exports, leaving C
/// exports, extern declarations, and consumers' function bodies alone.
pub(super) fn plan(
    crate_dir: &Path,
    inputs: &HashSet<PathBuf>,
    changes: &mut Changes,
) -> io::Result<(usize, usize)> {
    let root = crate_dir.join("lib.rs");
    let canonical = crate_dir.join(CANONICAL);
    if !inputs.contains(&root) || !inputs.contains(&canonical) {
        return Ok((0, 0));
    }
    let root_file = fs::read_to_string(&root)?;
    if parse(&root_file)
        .as_ref()
        .and_then(|root| has_canonical_module(root, "vec"))
        .is_none()
    {
        return Ok((0, 0));
    }
    let canonical_source = fs::read_to_string(&canonical)?;
    let Some(canonical_file) = parse(&canonical_source) else {
        return Ok((0, 0));
    };
    let items = &canonical_file.items;
    if !known_type_namespace(&canonical_source, items) {
        return Ok((0, 0));
    }
    if !["ecs_vec_count", "ecs_vec_size", "ecs_vec_clear"]
        .iter()
        .all(|name| items.iter().any(|item| is_public_c_export(item, name)))
    {
        return Ok((0, 0));
    }
    let Some(layout) = record(items, RECORD).and_then(|r| vector_layout(items, r)) else {
        return Ok((0, 0));
    };
    let providers = stack_reads::providers(&canonical_source, items, layout);
    let mut count = 0;
    let mut reads = 0;
    for file in inputs {
        if file == &canonical || file == &root {
            continue;
        }
        let source = fs::read_to_string(file)?;
        // Avoid parsing unrelated modules.
        if !source.contains("struct ecs_vec_t") && !source.contains(REEXPORT) {
            continue;
        }
        let candidate = changes
            .get(file)
            .map_or(source.as_str(), |(_, current)| current.as_str());
        if candidate.contains(REEXPORT) {
            if let Some((rewrite, n)) = stack_reads::rewrite(candidate, &providers) {
                if n != 0 {
                    changes.insert(file.clone(), (source, rewrite));
                    reads += n;
                }
            }
            continue;
        }
        let Some(parsed) = parse(candidate) else {
            continue;
        };
        if !known_type_namespace(candidate, &parsed.items) {
            continue;
        }
        let Some(decl) = record(&parsed.items, RECORD) else {
            continue;
        };
        if vector_layout(&parsed.items, decl) != Some(layout) {
            continue;
        }
        let Some(replace) = declaration_span(&parsed.items, decl, candidate) else {
            continue;
        };
        let mut rewritten = candidate.to_owned();
        rewritten.replace_range(replace, REEXPORT);
        if let Some((rewrite, n)) = stack_reads::rewrite(&rewritten, &providers) {
            rewritten = rewrite;
            reads += n;
        }
        changes.insert(file.clone(), (source, rewritten));
        count += 1;
    }
    Ok((count, reads))
}

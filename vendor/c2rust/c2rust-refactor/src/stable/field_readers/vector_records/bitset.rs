use super::known_type_namespace;
use super::{
    aliases, declaration_span, has_canonical_module, integer, parse, record, resolve_alias,
};
use crate::field_readers::{c_receiver, owned_defaults::owned_default, Changes};
use crate::pure_helpers::{scalar_aliases, simple_name};
use std::collections::HashSet;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use syn::spanned::Spanned;
use syn::{Fields, Item, ItemStruct, Type, Visibility};

const RECORD: &str = "ecs_bitset_t";
const CANONICAL: &str = "src/datastructures/bitset.rs";
pub(super) const REEXPORT: &str = "pub use crate::src::datastructures::bitset::ecs_bitset_t;";

fn has_proven_default(source: &str) -> bool {
    parse(source).is_some_and(|parsed| {
        parsed.items.iter().any(|item| {
            let Item::Impl(it) = item else { return false };
            let Some((None, path, _)) = &it.trait_ else {
                return false;
            };
            it.attrs.is_empty()
                && simple_name(&it.self_ty).as_deref() == Some(RECORD)
                && path.leading_colon.is_some()
                && path.segments.len() == 3
                && path.segments[0].ident == "core"
                && path.segments[1].ident == "default"
                && path.segments[2].ident == "Default"
        })
    })
}

fn layout(items: &[Item], decl: &ItemStruct) -> Option<[&'static str; 2]> {
    let aliases = aliases(items);
    let Fields::Named(fields) = &decl.fields else {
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
    let Type::Ptr(data) = next("data")? else {
        return None;
    };
    if data.mutability.is_none()
        || simple_name(resolve_alias(&data.elem, &aliases)?).as_deref() != Some("u64")
    {
        return None;
    }
    Some([
        integer(next("count")?, &aliases)?,
        integer(next("size")?, &aliases)?,
    ])
}

// A narrow stable equivalent of legacy definition reorganization.
// Keep primitive layout and all C entrypoints, but share the proven safe
// Rust default constructor across all equivalent copies of the C type.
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
    let root_file = fs::read_to_string(&root)?;
    if parse(&root_file)
        .as_ref()
        .and_then(|r| has_canonical_module(r, "bitset"))
        .is_none()
    {
        return Ok(0);
    }
    let canonical_source = fs::read_to_string(&canonical)?;
    let Some(canonical_file) = parse(&canonical_source) else {
        return Ok(0);
    };
    let items = &canonical_file.items;
    if !known_type_namespace(&canonical_source, items) {
        return Ok(0);
    }
    let Some(decl) = record(items, RECORD) else {
        return Ok(0);
    };
    let Some(same_layout) = layout(items, decl) else {
        return Ok(0);
    };
    let scalars = scalar_aliases(items);
    let proven = items.iter().any(|item| {
        let Item::Fn(f) = item else { return false };
        if f.sig.ident != "flecs_bitset_init" {
            return false;
        }
        let Some((ty, param)) = c_receiver(f, true) else {
            return false;
        };
        ty == RECORD && owned_default(f, decl, param, &scalars, &canonical_source).is_some()
    });
    let planned_output = changes
        .get(&canonical)
        .map_or(canonical_source.as_str(), |(_, current)| current.as_str());
    if !proven || !has_proven_default(planned_output) {
        return Ok(0);
    }
    let mut count = 0;
    for file in inputs {
        if file == &canonical || file == &root {
            continue;
        }
        let source = fs::read_to_string(file)?;
        if !source.contains("struct ecs_bitset_t") {
            continue;
        }
        let candidate = changes
            .get(file)
            .map_or(source.as_str(), |(_, current)| current.as_str());
        let Some(parsed) = parse(candidate) else {
            continue;
        };
        if !known_type_namespace(candidate, &parsed.items) {
            continue;
        }
        let Some(decl) = record(&parsed.items, RECORD) else {
            continue;
        };
        if layout(&parsed.items, decl) != Some(same_layout) {
            continue;
        }
        let Some(replace) = declaration_span(&parsed.items, decl, candidate) else {
            continue;
        };
        let mut rewritten = candidate.to_owned();
        rewritten.replace_range(replace, REEXPORT);
        changes.insert(file.clone(), (source, rewritten));
        count += 1;
    }
    Ok(count)
}

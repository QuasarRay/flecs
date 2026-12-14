use super::{
    aliases, declaration_span, integer, known_type_namespace, parse, public_module, record,
    resolve_alias, simple_name,
};
use crate::field_readers::{c_record, inline_borrow, Changes, Records};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::{fs, io};
use syn::{Fields, Item, Type, Visibility};

const CANONICAL: &str = "src/storage/table.rs";
const NAME: &str = "ecs_type_t";
pub(super) const REEXPORT: &str = "pub use crate::src::storage::table::ecs_type_t;";

fn layout(source: &str, file: &syn::File) -> Option<&'static str> {
    let items = &file.items;
    if !file.attrs.is_empty()
        || !known_type_namespace(source, items)
        || items.iter().any(|item| match item {
            Item::Type(t) => {
                !t.attrs.is_empty() || matches!(t.ident.to_string().as_str(), "u64" | "i32")
            }
            Item::Trait(t) => matches!(t.ident.to_string().as_str(), "u64" | "i32"),
            Item::TraitAlias(t) => matches!(t.ident.to_string().as_str(), "u64" | "i32"),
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
    let mut fields = fields.named.iter();
    let mut next = |name| {
        let f = fields.next()?;
        (f.attrs.is_empty()
            && matches!(f.vis, Visibility::Public(_))
            && f.ident.as_ref().is_some_and(|id| id == name))
        .then_some(&f.ty)
    };
    let aliases = aliases(items);
    let Type::Ptr(array) = resolve_alias(next("array")?, &aliases)? else {
        return None;
    };
    if array.const_token.is_some()
        || array.mutability.is_none()
        || simple_name(resolve_alias(&array.elem, &aliases)?).as_deref() != Some("u64")
    {
        return None;
    }
    let count = integer(next("count")?, &aliases)?;
    fields.next().is_none().then_some(count)
}

/// Share the exact return record of the already-proven table getter. A
/// mutable raw array field remains a raw pointer; a shared borrow of this
/// record does not validate the array or provide a borrow of its elements.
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
        let (_, storage) = public_module(src, "storage")?.content.as_ref()?;
        public_module(storage, "table")?
            .content
            .is_none()
            .then_some(())
    };
    if correct_module().is_none() {
        return Ok(0);
    }
    let source = fs::read_to_string(&canonical)?;
    let Some(parsed) = parse(&source) else {
        return Ok(0);
    };
    let Some(canonical_layout) = layout(&source, &parsed) else {
        return Ok(0);
    };
    let records: Records<'_> = parsed
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Struct(t) if c_record(t) => Some((t.ident.to_string(), t)),
            _ => None,
        })
        .collect();
    if !parsed
        .items
        .iter()
        .any(|item| matches!(item, Item::Fn(f) if inline_borrow::table_type(f, &records).is_some()))
    {
        return Ok(0);
    }
    let mut count = 0;
    for file in inputs {
        if file == &root || file == &canonical {
            continue;
        }
        let source = fs::read_to_string(file)?;
        if !source.contains("struct ecs_type_t") {
            continue;
        }
        let candidate = changes
            .get(file)
            .map_or(source.as_str(), |(_, current)| current.as_str());
        let Some(parsed) = parse(candidate) else {
            continue;
        };
        if layout(candidate, &parsed) != Some(canonical_layout)
            || parsed
                .items
                .iter()
                .any(|item| matches!(item, Item::Impl(_)))
        {
            continue;
        }
        let Some(decl) = record(&parsed.items, NAME) else {
            continue;
        };
        let Some(span) = declaration_span(&parsed.items, decl, candidate) else {
            continue;
        };
        let mut output = candidate.to_owned();
        output.replace_range(span, REEXPORT);
        changes.insert(file.clone(), (source, output));
        count += 1;
    }
    Ok(count)
}

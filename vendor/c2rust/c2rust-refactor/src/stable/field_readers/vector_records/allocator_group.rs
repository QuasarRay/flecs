use super::{
    aliases, declaration_span, has_canonical_module, known_type_namespace, parse,
    qualified_core_type, record, resolve_alias, simple_name, REEXPORT as VECTOR_USE,
};
use crate::field_readers::Changes;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fs, io};
use syn::{Fields, Item, Type, Visibility};

const CANONICAL: &str = "src/datastructures/sparse.rs";
const BLOCK_ONLY: &str = "src/datastructures/block_allocator.rs";
const BLOCK_START: usize = 2;
const NAMES: [&str; 5] = [
    "ecs_allocator_t",
    "ecs_sparse_t",
    "ecs_block_allocator_t",
    "ecs_block_allocator_block_t",
    "ecs_block_allocator_chunk_header_t",
];
pub(super) const REEXPORTS: [&str; NAMES.len()] = [
    "pub use crate::src::datastructures::sparse::ecs_allocator_t;",
    "pub use crate::src::datastructures::sparse::ecs_sparse_t;",
    "pub use crate::src::datastructures::sparse::ecs_block_allocator_t;",
    "pub use crate::src::datastructures::sparse::ecs_block_allocator_block_t;",
    "pub use crate::src::datastructures::sparse::ecs_block_allocator_chunk_header_t;",
];

/// Every non-primitive appears either within this closed, verified family or
/// as the same already-canonical vector type. Pointer semantics (including
/// pointee and mutability) remain explicit in the fingerprint.
#[derive(Eq, PartialEq)]
enum Shape {
    Atom(String),
    RawPointer { mutable: bool, pointee: String },
}

fn atom(ty: &Type, aliases: &BTreeMap<String, &Type>) -> Option<String> {
    let ty = resolve_alias(ty, aliases)?;
    for ffi in ["c_int", "c_void"] {
        if qualified_core_type(ty, ffi) {
            return Some(format!("::core::ffi::{ffi}"));
        }
    }
    let name = simple_name(ty)?;
    (matches!(name.as_str(), "i32" | "u64" | "ecs_vec_t") || NAMES.contains(&name.as_str()))
        .then_some(name)
}

fn shape(ty: &Type, aliases: &BTreeMap<String, &Type>) -> Option<Shape> {
    let ty = resolve_alias(ty, aliases)?;
    match ty {
        Type::Ptr(ptr) if ptr.mutability.is_some() != ptr.const_token.is_some() => {
            Some(Shape::RawPointer {
                mutable: ptr.mutability.is_some(),
                pointee: atom(&ptr.elem, aliases)?,
            })
        }
        other => Some(Shape::Atom(atom(other, aliases)?)),
    }
}

type Layout = Vec<Vec<(String, Shape)>>;

fn namespace(source: &str, file: &syn::File, needs_vector: bool) -> bool {
    fn shadows(name: &syn::Ident) -> bool {
        matches!(name.to_string().as_str(), "i32" | "u64" | "ecs_vec_t")
    }
    file.attrs.is_empty()
        && known_type_namespace(source, &file.items)
        && (!needs_vector || file.items.iter().any(|item| matches!(item, Item::Use(it)
            if it.attrs.is_empty() && source.get(syn::spanned::Spanned::span(it).byte_range()) == Some(VECTOR_USE))))
        && file.items.iter().all(|item| match item {
            Item::Type(t) => t.attrs.is_empty() && !shadows(&t.ident),
            Item::Struct(t) => !shadows(&t.ident),
            Item::Union(t) => !shadows(&t.ident),
            Item::Enum(t) => !shadows(&t.ident),
            Item::Trait(t) => !shadows(&t.ident),
            Item::TraitAlias(t) => !shadows(&t.ident),
            Item::Mod(_) => false,
            _ => true,
        })
}

fn layout(source: &str, file: &syn::File, start: usize) -> Option<Layout> {
    if !namespace(source, file, start == 0) {
        return None;
    }
    let aliases = aliases(&file.items);
    NAMES[start..]
        .iter()
        .map(|name| {
            let decl = record(&file.items, name)?;
            let Fields::Named(fields) = &decl.fields else {
                return None;
            };
            fields
                .named
                .iter()
                .map(|field| {
                    if !field.attrs.is_empty() || !matches!(field.vis, Visibility::Public(_)) {
                        return None;
                    }
                    let ty = shape(&field.ty, &aliases)?;
                    let binding = match &ty {
                        Shape::Atom(name) => name,
                        Shape::RawPointer { pointee, .. } => pointee,
                    };
                    if start != 0
                        && (NAMES[..start].contains(&binding.as_str()) || binding == "ecs_vec_t")
                    {
                        return None;
                    }
                    Some((field.ident.as_ref()?.to_string(), ty))
                })
                .collect()
        })
        .collect()
}

fn rewritten(source: &str, items: &[Item], start: usize) -> Option<String> {
    if items.iter().any(|item| matches!(item, Item::Impl(_))) {
        return None;
    }
    let mut edits = Vec::new();
    for (name, replacement) in NAMES.into_iter().zip(REEXPORTS).skip(start) {
        let decl = record(items, name)?;
        edits.push((declaration_span(items, decl, source)?, replacement));
    }
    edits.sort_unstable_by_key(|(span, _)| std::cmp::Reverse(span.start));
    let mut result = source.to_owned();
    for (span, replacement) in edits {
        result.replace_range(span, replacement);
    }
    Some(result)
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
    let root_source = fs::read_to_string(&root)?;
    if parse(&root_source)
        .as_ref()
        .and_then(|root| has_canonical_module(root, "sparse"))
        .is_none()
    {
        return Ok((0, 0));
    }
    let canonical_source = fs::read_to_string(&canonical)?;
    let canonical_output = changes
        .get(&canonical)
        .map_or(canonical_source.as_str(), |(_, current)| current.as_str());
    let Some(canonical_layout) =
        parse(canonical_output).and_then(|ast| layout(canonical_output, &ast, 0))
    else {
        return Ok((0, 0));
    };
    let mut count = 0;
    let mut block_groups = 0;
    let block_only = crate_dir.join(BLOCK_ONLY);
    for file in inputs {
        if file == &root || file == &canonical {
            continue;
        }
        let source = fs::read_to_string(file)?;
        let start = if source.contains("struct ecs_allocator_t")
            && source.contains("struct ecs_sparse_t")
        {
            0
        } else if file == &block_only
            && !source.contains("struct ecs_allocator_t")
            && !source.contains("struct ecs_sparse_t")
        {
            // This original module defines just the mutually closed block
            // family; require no foreign dependency on the larger family.
            BLOCK_START
        } else {
            continue;
        };
        let candidate = changes
            .get(file)
            .map_or(source.as_str(), |(_, current)| current.as_str());
        let Some(parsed) = parse(candidate) else {
            continue;
        };
        if layout(candidate, &parsed, start).as_deref() != Some(&canonical_layout[start..]) {
            continue;
        }
        if let Some(output) = rewritten(candidate, &parsed.items, start) {
            changes.insert(file.clone(), (source, output));
            if start == 0 {
                count += 1;
            } else {
                block_groups += 1;
            }
        }
    }
    Ok((count, block_groups))
}

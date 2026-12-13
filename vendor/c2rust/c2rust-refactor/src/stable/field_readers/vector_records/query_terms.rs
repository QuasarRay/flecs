use super::{
    aliases, declaration_span, known_type_namespace, parse, public_module, qualified_core_type,
    record, resolve_alias, simple_name,
};
use crate::field_readers::Changes;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fs, io};
use syn::{Fields, Item, ItemStruct, Type, Visibility};

const CANONICAL: &str = "src/query/validator.rs";
const TERM: &str = "ecs_term_t";
const REFERENCE: &str = "ecs_term_ref_t";
pub(super) const TERM_USE: &str = "pub use crate::src::query::validator::ecs_term_t;";
pub(super) const REF_USE: &str = "pub use crate::src::query::validator::ecs_term_ref_t;";

fn primitive_name(name: &syn::Ident) -> bool {
    matches!(name.to_string().as_str(), "u64" | "u16" | "i16" | "i8")
}

fn types_are_unambiguous(source: &str, items: &[Item]) -> bool {
    known_type_namespace(source, items)
        && items.iter().all(|item| match item {
            Item::Type(t) => {
                // In particular, do not recognize a primitive spelling that
                // is masked by a local configuration-dependent alias.
                !primitive_name(&t.ident) && (t.attrs.is_empty() || simple_name(&t.ty).is_none())
            }
            Item::Struct(t) => !primitive_name(&t.ident),
            Item::Enum(t) => !primitive_name(&t.ident),
            Item::Union(t) => !primitive_name(&t.ident),
            Item::Trait(t) => !primitive_name(&t.ident),
            Item::TraitAlias(t) => !primitive_name(&t.ident),
            Item::Mod(_) => false,
            _ => true,
        })
}

fn fields_match(
    decl: &ItemStruct,
    expected: &[(&str, &str)],
    aliases: &BTreeMap<String, &Type>,
) -> bool {
    let Fields::Named(fields) = &decl.fields else {
        return false;
    };
    fields.named.len() == expected.len()
        && fields
            .named
            .iter()
            .zip(expected)
            .all(|(field, (name, ty))| {
                if !field.attrs.is_empty()
                    || !matches!(field.vis, Visibility::Public(_))
                    || !field.ident.as_ref().is_some_and(|id| id == *name)
                {
                    return false;
                }
                let Some(actual) = resolve_alias(&field.ty, aliases) else {
                    return false;
                };
                if *ty == "const char pointer" {
                    matches!(actual, Type::Ptr(p)
                    if p.const_token.is_some() && p.mutability.is_none()
                    && qualified_core_type(&p.elem, "c_char"))
                } else {
                    simple_name(actual).as_deref() == Some(*ty)
                }
            })
}

fn proven_pair<'a>(source: &str, file: &'a syn::File) -> Option<(&'a ItemStruct, &'a ItemStruct)> {
    let items = &file.items;
    if !file.attrs.is_empty() || !types_are_unambiguous(source, items) {
        return None;
    }
    let aliases = aliases(items);
    let reference = record(items, REFERENCE)?;
    let term = record(items, TERM)?;
    // These are exact ordered field types, not merely matching size and
    // alignment. In particular every nested term reference is the local
    // proven C-layout record with the same const pointer representation.
    (fields_match(
        reference,
        &[("id", "u64"), ("name", "const char pointer")],
        &aliases,
    ) && fields_match(
        term,
        &[
            ("id", "u64"),
            ("src", REFERENCE),
            ("first", REFERENCE),
            ("second", REFERENCE),
            ("trav", "u64"),
            ("inout", "i16"),
            ("oper", "i16"),
            ("field_index", "i8"),
            ("flags_", "u16"),
        ],
        &aliases,
    ))
    .then_some((reference, term))
}

/// Keep both public names and all C declarations; only replace a module's
/// two nominal definitions as a unit after proving the whole nested layout.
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
        let (_, query) = public_module(src, "query")?.content.as_ref()?;
        public_module(query, "validator")?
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
    if proven_pair(&source, &parsed).is_none() {
        return Ok(0);
    }

    let mut count = 0;
    for file in inputs {
        if file == &canonical || file == &root {
            continue;
        }
        let source = fs::read_to_string(file)?;
        if !source.contains("struct ecs_term_ref_t") || !source.contains("struct ecs_term_t") {
            continue;
        }
        let candidate = changes
            .get(file)
            .map_or(source.as_str(), |(_, current)| current.as_str());
        let Some(parsed) = parse(candidate) else {
            continue;
        };
        let Some((reference, term)) = proven_pair(candidate, &parsed) else {
            continue;
        };
        // Do not import canonical implementations into modules with local
        // impl items whose semantics might depend on the old identity.
        if parsed
            .items
            .iter()
            .any(|item| matches!(item, Item::Impl(_)))
        {
            continue;
        }
        let (Some(a), Some(b)) = (
            declaration_span(&parsed.items, reference, candidate),
            declaration_span(&parsed.items, term, candidate),
        ) else {
            continue;
        };
        let mut edits = [(a, REF_USE), (b, TERM_USE)];
        edits.sort_unstable_by_key(|(span, _)| std::cmp::Reverse(span.start));
        let mut rewritten = candidate.to_owned();
        for (span, replacement) in edits {
            rewritten.replace_range(span, replacement);
        }
        changes.insert(file.clone(), (source, rewritten));
        count += 1;
    }
    Ok(count)
}

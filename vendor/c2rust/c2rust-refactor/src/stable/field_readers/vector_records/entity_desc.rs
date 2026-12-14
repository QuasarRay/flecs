use super::{
    aliases, c_record, declaration_span, known_type_namespace, parse, public_module,
    qualified_core_type, resolve_alias, simple_name,
};
use crate::field_readers::Changes;
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};
use syn::{spanned::Spanned, Attribute, Fields, Item, ItemStruct, Type, Visibility};

const CANONICAL: &str = "src/entity.rs";
const BASE_DERIVE: &str = "#[derive(Copy, Clone)]";
const ZERO_DEFAULT: &str = "#[derive(Copy, Clone, Default)]";
pub(super) const REEXPORT: &str = "pub use crate::src::entity::ecs_entity_desc_t;";

pub(super) const VALUE_REEXPORT: &str = "pub use crate::src::entity::ecs_value_t;";

enum FieldType {
    Primitive(&'static str),
    ConstChar,
    MutVoid,
}
use FieldType::{ConstChar, MutVoid, Primitive};

struct RecordSpec {
    name: &'static str,
    reexport: &'static str,
    fields: &'static [(&'static str, FieldType)],
}

const DESCRIPTOR: RecordSpec = RecordSpec {
    name: "ecs_entity_desc_t",
    reexport: REEXPORT,
    fields: &[
        ("_canary", Primitive("i32")),
        ("id", Primitive("u64")),
        ("parent", Primitive("u64")),
        ("name", ConstChar),
        ("sep", ConstChar),
        ("root_sep", ConstChar),
        ("symbol", ConstChar),
        ("use_low_id", Primitive("bool")),
    ],
};
const VALUE: RecordSpec = RecordSpec {
    name: "ecs_value_t",
    reexport: VALUE_REEXPORT,
    fields: &[("type_0", Primitive("u64")), ("ptr", MutVoid)],
};

fn prove<'a>(
    source: &str,
    file: &'a syn::File,
    spec: &RecordSpec,
) -> Option<(&'a ItemStruct, &'a Attribute, bool)> {
    let shadowed = |name: &syn::Ident| matches!(name.to_string().as_str(), "i32" | "u64" | "bool");
    let items = &file.items;
    if !file.attrs.is_empty()
        || !known_type_namespace(source, items)
        || items.iter().any(|item| match item {
            Item::Type(t) => !t.attrs.is_empty() || shadowed(&t.ident),
            Item::Struct(t) => shadowed(&t.ident),
            Item::Enum(t) => shadowed(&t.ident),
            Item::Union(t) => shadowed(&t.ident),
            Item::Trait(t) => shadowed(&t.ident),
            Item::TraitAlias(t) => shadowed(&t.ident),
            Item::Impl(_) | Item::Mod(_) => true,
            _ => false,
        })
    {
        return None;
    }
    let decl = items.iter().find_map(|item| {
        if let Item::Struct(t) = item {
            (t.ident == spec.name).then_some(t)
        } else {
            None
        }
    })?;
    if !c_record(decl) || decl.attrs.len() != 2 {
        return None;
    }
    let derive = decl.attrs.iter().find(|a| a.path().is_ident("derive"))?;
    let has_default = match source.get(derive.span().byte_range())? {
        BASE_DERIVE => false,
        ZERO_DEFAULT => true,
        _ => return None,
    };
    let Fields::Named(fields) = &decl.fields else {
        return None;
    };
    let types = aliases(items);
    (fields.named.len() == spec.fields.len()
        && fields.named.iter().zip(spec.fields).all(|(f, (name, ty))| {
            if !f.attrs.is_empty()
                || !matches!(f.vis, Visibility::Public(_))
                || !f.ident.as_ref().is_some_and(|id| id == *name)
            {
                return false;
            }
            let Some(actual) = resolve_alias(&f.ty, &types) else {
                return false;
            };
            match ty {
                Primitive(ty) => simple_name(actual).as_deref() == Some(*ty),
                ConstChar => matches!(actual, Type::Ptr(p) if p.const_token.is_some()
                    && p.mutability.is_none() && qualified_core_type(&p.elem, "c_char")),
                MutVoid => matches!(actual, Type::Ptr(p) if p.const_token.is_none()
                    && p.mutability.is_some() && qualified_core_type(&p.elem, "c_void")),
            }
        }))
    .then_some((decl, derive, has_default))
}

/// Matches Flecs uses of the C {0} initializer for these records.
/// Rust's derived Default matches each scalar and thin pointer here; it
/// does not inspect padding or promise that any later FFI call is safe.
fn plan_for(
    spec: &RecordSpec,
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
        public_module(src, "entity")?
            .content
            .is_none()
            .then_some(())
    };
    if correct_module().is_none() {
        return Ok((0, 0));
    }
    let original = fs::read_to_string(&canonical)?;
    let candidate = changes
        .get(&canonical)
        .map_or(original.as_str(), |(_, current)| current.as_str());
    let Some(ast) = parse(candidate) else {
        return Ok((0, 0));
    };
    let Some((_, derive, has_default)) = prove(candidate, &ast, spec) else {
        return Ok((0, 0));
    };
    if !has_default {
        let mut rewritten = candidate.to_owned();
        rewritten.replace_range(derive.span().byte_range(), ZERO_DEFAULT);
        changes.insert(canonical.clone(), (original, rewritten));
    }

    let mut reexports = 0;
    let declaration = format!("struct {}", spec.name);
    for file in inputs {
        if file == &root || file == &canonical {
            continue;
        }
        let source = fs::read_to_string(file)?;
        if !source.contains(&declaration) {
            continue;
        }
        let candidate = changes
            .get(file)
            .map_or(source.as_str(), |(_, current)| current.as_str());
        let Some(ast) = parse(candidate) else {
            continue;
        };
        let Some((record, _, false)) = prove(candidate, &ast, spec) else {
            continue;
        };
        let Some(span) = declaration_span(&ast.items, record, candidate) else {
            continue;
        };
        let mut rewritten = candidate.to_owned();
        rewritten.replace_range(span, spec.reexport);
        changes.insert(file.clone(), (source, rewritten));
        reexports += 1;
    }
    Ok((usize::from(!has_default), reexports))
}

pub(in crate::field_readers) fn plan(
    crate_dir: &Path,
    inputs: &HashSet<PathBuf>,
    changes: &mut Changes,
) -> io::Result<((usize, usize), (usize, usize))> {
    let descriptor = plan_for(&DESCRIPTOR, crate_dir, inputs, changes)?;
    let value = plan_for(&VALUE, crate_dir, inputs, changes)?;
    Ok((descriptor, value))
}

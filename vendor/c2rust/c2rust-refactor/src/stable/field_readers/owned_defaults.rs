use super::{c_receiver, member, raw_base, signature_scalar, simple_name, zero_value, Records};
use std::collections::{BTreeMap, BTreeSet};
use syn::{
    spanned::Spanned, Expr, Fields, Item, ItemFn, ItemStruct, Member, ReturnType, Stmt, Type,
};

pub(super) fn canonical_null(expr: &Expr, pointer: &syn::TypePtr) -> bool {
    let Expr::Call(call) = expr else {
        return false;
    };
    let Expr::Path(path) = call.func.as_ref() else {
        return false;
    };
    let null = if pointer.mutability.is_some() {
        "null_mut"
    } else {
        "null"
    };
    if !call.attrs.is_empty()
        || !call.args.is_empty()
        || !path.attrs.is_empty()
        || path.qself.is_some()
        || path.path.leading_colon.is_none()
        || path.path.segments.len() != 3
        || path.path.segments[0].ident != "core"
        || path.path.segments[1].ident != "ptr"
        || path.path.segments[2].ident != null
        || !path
            .path
            .segments
            .iter()
            .take(2)
            .all(|segment| matches!(segment.arguments, syn::PathArguments::None))
    {
        return false;
    }
    match &path.path.segments[2].arguments {
        syn::PathArguments::None => true,
        syn::PathArguments::AngleBracketed(args) if args.args.len() == 1 => {
            matches!(args.args.first(), Some(syn::GenericArgument::Type(ty))
                if simple_name(ty).is_some())
        }
        _ => false,
    }
}

/// Convert a complete, pure initializer to an ordinary value constructor.
/// Only the field values are equivalent: this does not promise C padding
/// contents, allocate anything or authorize dereferences of the record.
pub(super) fn owned_default<'a>(
    function: &ItemFn,
    record: &ItemStruct,
    param: &syn::Ident,
    aliases: &BTreeSet<String>,
    source: &'a str,
) -> Option<BTreeMap<String, &'a str>> {
    let ident = record.ident.to_string();
    let name = function.sig.ident.to_string();
    let init = format!("{}_init", ident.strip_suffix("_t")?);
    let internal_init = ident
        .strip_prefix("ecs_")
        .and_then(|name| name.strip_suffix("_t"))
        .map(|name| format!("flecs_{name}_init"));
    if !(init == name || internal_init.as_ref() == Some(&name))
        || !matches!(function.sig.output, ReturnType::Default)
        || record.attrs.iter().any(|attr| {
            attr.path().is_ident("derive")
                && attr
                    .parse_args_with(
                        syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated,
                    )
                    .map_or(true, |derives| {
                        derives
                            .iter()
                            .any(|p| p.segments.last().is_some_and(|s| s.ident == "Default"))
                    })
        })
    {
        return None;
    }
    let Fields::Named(fields) = &record.fields else {
        return None;
    };
    // Callers must already be able to construct this exact value. Don't
    // bypass a private field that may encode a semantic invariant.
    if fields.named.is_empty()
        || fields.named.len() != function.block.stmts.len()
        || !fields
            .named
            .iter()
            .all(|field| matches!(field.vis, syn::Visibility::Public(_)))
    {
        return None;
    }
    let mut values = BTreeMap::new();
    for stmt in &function.block.stmts {
        let Stmt::Expr(Expr::Assign(assign), Some(_)) = stmt else {
            return None;
        };
        let Expr::Field(field) = assign.left.as_ref() else {
            return None;
        };
        let Member::Named(name) = &field.member else {
            return None;
        };
        let base = raw_base(&field.base, param)?;
        if !assign.attrs.is_empty()
            || !field.attrs.is_empty()
            || source.get(base)? != format!("(*{param})")
        {
            return None;
        }
        let ty = member(record, name)?;
        let value = assign.right.as_ref();
        let proven = match ty {
            Type::Ptr(pointer) => canonical_null(value, pointer),
            _ => signature_scalar(ty, aliases) && zero_value(value, aliases),
        };
        if !proven
            || values
                .insert(name.to_string(), source.get(value.span().byte_range())?)
                .is_some()
        {
            return None;
        }
    }
    Some(values)
}

pub(super) fn append(
    out: &mut String,
    items: &[Item],
    records: &Records<'_>,
    aliases: &BTreeSet<String>,
    source: &str,
) -> usize {
    let defaults: BTreeSet<_> = items
        .iter()
        .filter_map(|item| {
            let Item::Impl(it) = item else { return None };
            let (_, tr, _) = it.trait_.as_ref()?;
            (tr.segments.last()?.ident == "Default")
                .then(|| simple_name(&it.self_ty))
                .flatten()
        })
        .collect();
    let mut values_by_record = BTreeMap::new();
    let mut ambiguous = BTreeSet::new();
    for item in items {
        let Item::Fn(f) = item else { continue };
        let Some((record, param)) = c_receiver(f, true) else {
            continue;
        };
        if defaults.contains(&record) {
            continue;
        }
        let Some(decl) = records.get(&record) else {
            continue;
        };
        if let Some(values) = owned_default(f, decl, param, aliases, source) {
            if values_by_record.insert(record.clone(), values).is_some() {
                ambiguous.insert(record);
            }
        }
    }
    let mut defaults_count = 0;
    for (record, values) in values_by_record {
        if ambiguous.contains(&record) {
            continue;
        }
        out.push_str(&format!(
            "\nimpl ::core::default::Default for {record} {{\n    fn default() -> Self {{\n        Self {{\n"
        ));
        for (field, value) in values {
            let value = value.replace('\n', "\n            ");
            out.push_str(&format!("            {field}: {value},\n"));
        }
        out.push_str("        }\n    }\n}\n");
        defaults_count += 1;
    }
    defaults_count
}

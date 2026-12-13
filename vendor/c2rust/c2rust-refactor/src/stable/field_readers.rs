use super::{
    apply_changes, prepare,
    pure_helpers::{scalar_aliases, signature_scalar, simple_name},
    run_analysis, Changes,
};
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, io, path::Path};
use syn::{
    spanned::Spanned, Expr, Fields, FnArg, ImplItem, Item, ItemFn, ItemStruct, Member, Meta, Pat,
    ReturnType, Stmt, Type, UnOp, Visibility,
};

/// Keep only a plain C record, excluding pack/align combinations, cfgs and
/// other attributes that could make the declaration behave differently.
fn c_record(item: &ItemStruct) -> bool {
    let mut repr_c = false;
    for attr in &item.attrs {
        match &attr.meta {
            Meta::List(list) if list.path.is_ident("repr") && !repr_c => {
                if !list.parse_args::<syn::Ident>().is_ok_and(|id| id == "C") {
                    return false;
                }
                repr_c = true;
            }
            Meta::List(list) if list.path.is_ident("derive") => {}
            _ => return false,
        }
    }
    repr_c
        && matches!(item.vis, Visibility::Public(_))
        && item.generics.params.is_empty()
        && item.generics.where_clause.is_none()
        && matches!(item.fields, Fields::Named(_))
}

/// Single readable field, one raw shared-pointer input, and no other work.
/// The original unsafe entrypoint will remain byte-for-byte unchanged.
fn c_reader(function: &ItemFn) -> Option<(String, String, &Type)> {
    let sig = &function.sig;
    let [attr] = function.attrs.as_slice() else {
        return None;
    };
    if !matches!(&attr.meta, Meta::Path(path) if path.is_ident("no_mangle"))
        || !matches!(function.vis, Visibility::Public(_))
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
    let Type::Ptr(ptr) = arg.ty.as_ref() else {
        return None;
    };
    if !arg.attrs.is_empty()
        || !param.attrs.is_empty()
        || param.subpat.is_some()
        || param.by_ref.is_some()
        || ptr.const_token.is_none()
        || ptr.mutability.is_some()
    {
        return None;
    }
    let record = simple_name(&ptr.elem)?;
    let ReturnType::Type(_, output) = &sig.output else {
        return None;
    };
    let [Stmt::Expr(expr, semi)] = function.block.stmts.as_slice() else {
        return None;
    };
    let value = match expr {
        Expr::Return(r) if r.attrs.is_empty() => r.expr.as_deref()?,
        other if semi.is_none() => other,
        _ => return None,
    };
    let Expr::Field(field) = value else {
        return None;
    };
    let (Member::Named(member), Expr::Paren(base)) = (&field.member, field.base.as_ref()) else {
        return None;
    };
    let Expr::Unary(deref) = base.expr.as_ref() else {
        return None;
    };
    let Expr::Path(arg) = deref.expr.as_ref() else {
        return None;
    };
    if !field.attrs.is_empty()
        || !base.attrs.is_empty()
        || !deref.attrs.is_empty()
        || !matches!(deref.op, UnOp::Deref(_))
        || !arg.attrs.is_empty()
        || arg.qself.is_some()
        || arg.path.get_ident()? != &param.ident
    {
        return None;
    }
    let member = member.to_string();
    let expected = format!("{}_{member}", record.strip_suffix("_t")?);
    (sig.ident == expected).then_some((record, member, output))
}

fn rewrite(source: &str, items: &[Item]) -> io::Result<(String, usize)> {
    let aliases = scalar_aliases(items);
    let records: BTreeMap<_, _> = items
        .iter()
        .filter_map(|item| match item {
            Item::Struct(it) if c_record(it) => Some((it.ident.to_string(), it)),
            _ => None,
        })
        .collect();
    let mut present = BTreeSet::new();
    for item in items {
        if let Item::Impl(it) = item {
            if let Some(record) = simple_name(&it.self_ty) {
                for member in &it.items {
                    if let ImplItem::Fn(method) = member {
                        present.insert((record.clone(), method.sig.ident.to_string()));
                    }
                }
            }
        }
    }

    let mut generated: BTreeMap<String, BTreeMap<String, &str>> = BTreeMap::new();
    for item in items {
        let Item::Fn(f) = item else { continue };
        let Some((record, member, output)) = c_reader(f) else {
            continue;
        };
        if !signature_scalar(output, &aliases)
            || present.contains(&(record.clone(), member.clone()))
        {
            continue;
        }
        let Some(decl) = records.get(&record) else {
            continue;
        };
        let Fields::Named(fields) = &decl.fields else {
            continue;
        };
        let Some(field) = fields
            .named
            .iter()
            .find(|it| it.ident.as_ref().is_some_and(|id| *id == member))
        else {
            continue;
        };
        if !field.attrs.is_empty() || !signature_scalar(&field.ty, &aliases) {
            continue;
        }
        let output = source
            .get(output.span().byte_range())
            .ok_or_else(|| io::Error::other("invalid reader return type span"))?;
        let original = source
            .get(field.ty.span().byte_range())
            .ok_or_else(|| io::Error::other("invalid reader field type span"))?;
        if output != original {
            continue;
        }
        generated.entry(record).or_default().insert(member, output);
    }

    let mut out = source.to_owned();
    let mut count = 0;
    for (record, members) in generated {
        out.push_str(&format!("\nimpl {record} {{\n"));
        for (member, typ) in members {
            out.push_str(&format!(
                "    pub fn {member}(&self) -> {typ} {{\n        self.{member}\n    }}\n"
            ));
            count += 1;
        }
        out.push_str("}\n");
    }
    Ok((out, count))
}

pub(super) fn add(candidate: &Path, scratch: &Path) -> io::Result<usize> {
    let (candidate, scratch) = prepare(candidate, scratch)?;
    let (inputs, _) = run_analysis(&candidate, &scratch, "before", false)?;
    let mut changes = Changes::new();
    let mut count = 0;
    for file in inputs {
        let source = fs::read_to_string(&file)?;
        // syn spans refer to normalized text for these inputs.
        if source.starts_with('\u{feff}')
            || source.contains("\r\n")
            || source.starts_with("#!") && !source.starts_with("#![")
        {
            continue;
        }
        let parsed = syn::parse_file(&source)
            .map_err(|error| io::Error::other(format!("{}: {error}", file.display())))?;
        let (rewritten, n) = rewrite(&source, &parsed.items)?;
        if n != 0 {
            changes.insert(file, (source, rewritten));
            count += n;
        }
    }
    apply_changes(&changes, || {
        run_analysis(&candidate, &scratch, "after", false)?;
        Ok(())
    })?;
    Ok(count)
}

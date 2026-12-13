use super::{
    apply_changes, prepare,
    pure_helpers::{scalar_aliases, signature_scalar, simple_name},
    run_analysis, Changes,
};
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, io, ops::Range, path::Path};
use syn::{
    spanned::Spanned, BinOp, Expr, Fields, FnArg, ImplItem, Item, ItemFn, ItemStruct, Lit, Member,
    Meta, Pat, ReturnType, Stmt, Type, UnOp, Visibility,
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

/// One raw shared-pointer input and one value expression. The original C
/// entrypoint will remain byte-for-byte unchanged.
fn c_reader(function: &ItemFn) -> Option<(String, String, &Type, &Expr, &syn::Ident)> {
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
    let function = sig.ident.to_string();
    let method = function
        .strip_prefix(record.strip_suffix("_t")?)?
        .strip_prefix('_')?
        .to_owned();
    syn::parse_str::<syn::Ident>(&method).ok()?;
    Some((record, method, output, value, &param.ident))
}

type Records<'a> = BTreeMap<String, &'a ItemStruct>;

fn member<'a>(record: &'a ItemStruct, name: &syn::Ident) -> Option<&'a Type> {
    let Fields::Named(fields) = &record.fields else {
        return None;
    };
    fields.named.iter().find_map(|field| {
        (field.attrs.is_empty() && field.ident.as_ref() == Some(name)).then_some(&field.ty)
    })
}

fn raw_base(expr: &Expr, param: &syn::Ident) -> Option<Range<usize>> {
    let Expr::Paren(base) = expr else { return None };
    let Expr::Unary(deref) = base.expr.as_ref() else {
        return None;
    };
    let Expr::Path(arg) = deref.expr.as_ref() else {
        return None;
    };
    (base.attrs.is_empty()
        && deref.attrs.is_empty()
        && matches!(deref.op, UnOp::Deref(_))
        && arg.attrs.is_empty()
        && arg.qself.is_none()
        && arg.path.get_ident()? == param)
        .then(|| base.span().byte_range())
}

/// Permit by-value field projections only through proven local C records,
/// with no additional pointer dereference along the field chain.
fn projection<'a>(
    field: &syn::ExprField,
    record: &'a ItemStruct,
    records: &Records<'a>,
    param: &syn::Ident,
) -> Option<(&'a Type, Range<usize>)> {
    let Member::Named(name) = &field.member else {
        return None;
    };
    if !field.attrs.is_empty() {
        return None;
    }
    match field.base.as_ref() {
        Expr::Field(parent) => {
            let (parent, base) = projection(parent, record, records, param)?;
            let rec = records.get(&simple_name(parent)?)?;
            Some((member(rec, name)?, base))
        }
        base => Some((member(record, name)?, raw_base(base, param)?)),
    }
}

fn literal(expr: &syn::ExprLit) -> bool {
    expr.attrs.is_empty() && matches!(expr.lit, Lit::Bool(_) | Lit::Int(_) | Lit::Char(_))
}

fn known_const(expr: &syn::ExprPath, constants: &BTreeSet<String>) -> bool {
    expr.attrs.is_empty()
        && expr.qself.is_none()
        && expr
            .path
            .get_ident()
            .is_some_and(|id| constants.contains(&id.to_string()))
}

fn fixed_u64_mask_shift(left: &Expr, right: &Expr) -> bool {
    let Expr::Paren(left) = left else {
        return false;
    };
    let Expr::Cast(value) = left.expr.as_ref() else {
        return false;
    };
    let Type::Path(ty) = value.ty.as_ref() else {
        return false;
    };
    let Expr::Cast(count) = right else {
        return false;
    };
    let Type::Path(count_ty) = count.ty.as_ref() else {
        return false;
    };
    let Expr::Lit(n) = count.expr.as_ref() else {
        return false;
    };
    let segments = |ty: &syn::TypePath, name: &str| {
        ty.qself.is_none()
            && ty.path.leading_colon.is_some()
            && ty.path.segments.len() == 3
            && ty.path.segments[0].ident == "core"
            && ty.path.segments[1].ident == "ffi"
            && ty.path.segments[2].ident == name
            && ty
                .path
                .segments
                .iter()
                .all(|seg| matches!(seg.arguments, syn::PathArguments::None))
    };
    left.attrs.is_empty()
        && value.attrs.is_empty()
        && segments(ty, "c_ulonglong")
        && matches!(value.expr.as_ref(), Expr::Lit(e) if literal(e))
        && count.attrs.is_empty()
        && segments(count_ty, "c_int")
        && literal(n)
        && matches!(&n.lit, Lit::Int(n) if n.base10_parse::<u8>().is_ok_and(|n| n < 64))
}

fn mask_value(expr: &Expr, aliases: &BTreeSet<String>, constants: &BTreeSet<String>) -> bool {
    match expr {
        Expr::Lit(e) => literal(e),
        Expr::Path(e) => known_const(e, constants),
        Expr::Paren(e) => e.attrs.is_empty() && mask_value(&e.expr, aliases, constants),
        Expr::Cast(e) => {
            e.attrs.is_empty()
                && signature_scalar(&e.ty, aliases)
                && mask_value(&e.expr, aliases, constants)
        }
        Expr::Binary(e) => {
            e.attrs.is_empty()
                && match e.op {
                    BinOp::BitAnd(_) | BinOp::BitOr(_) | BinOp::BitXor(_) => {
                        mask_value(&e.left, aliases, constants)
                            && mask_value(&e.right, aliases, constants)
                    }
                    BinOp::Shl(_) => fixed_u64_mask_shift(&e.left, &e.right),
                    _ => false,
                }
        }
        _ => false,
    }
}

fn scalar_constants(items: &[Item], aliases: &BTreeSet<String>) -> BTreeSet<String> {
    let mut constants = BTreeSet::new();
    let mut pending = items
        .iter()
        .filter_map(|item| match item {
            Item::Const(c)
                if c.attrs.is_empty()
                    && c.generics.params.is_empty()
                    && c.generics.where_clause.is_none()
                    && signature_scalar(&c.ty, aliases) =>
            {
                Some(c)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    loop {
        let before = pending.len();
        pending.retain(|c| {
            if mask_value(&c.expr, aliases, &constants) {
                constants.insert(c.ident.to_string());
                false
            } else {
                true
            }
        });
        if pending.len() == before {
            return constants;
        }
    }
}

struct BorrowProof<'a> {
    record: &'a ItemStruct,
    records: &'a Records<'a>,
    aliases: &'a BTreeSet<String>,
    constants: &'a BTreeSet<String>,
    param: &'a syn::Ident,
}

impl BorrowProof<'_> {
    fn predicate(&self, expr: &Expr, bases: &mut Vec<Range<usize>>) -> bool {
        match expr {
            Expr::Lit(e) => literal(e),
            Expr::Path(e) => known_const(e, self.constants),
            Expr::Paren(e) => e.attrs.is_empty() && self.predicate(&e.expr, bases),
            Expr::Unary(e) => {
                e.attrs.is_empty() && matches!(e.op, UnOp::Not(_)) && self.predicate(&e.expr, bases)
            }
            Expr::Cast(e) => {
                e.attrs.is_empty()
                    && signature_scalar(&e.ty, self.aliases)
                    && self.predicate(&e.expr, bases)
            }
            Expr::Binary(e) => {
                e.attrs.is_empty()
                    && matches!(
                        e.op,
                        BinOp::BitAnd(_)
                            | BinOp::BitOr(_)
                            | BinOp::BitXor(_)
                            | BinOp::And(_)
                            | BinOp::Or(_)
                            | BinOp::Eq(_)
                            | BinOp::Ne(_)
                            | BinOp::Lt(_)
                            | BinOp::Le(_)
                            | BinOp::Gt(_)
                            | BinOp::Ge(_)
                    )
                    && self.predicate(&e.left, bases)
                    && self.predicate(&e.right, bases)
            }
            Expr::Field(f) => {
                projection(f, self.record, self.records, self.param).is_some_and(|(ty, range)| {
                    if !signature_scalar(ty, self.aliases) {
                        return false;
                    }
                    bases.push(range);
                    true
                })
            }
            Expr::MethodCall(e)
                if e.attrs.is_empty()
                    && e.method == "is_null"
                    && e.turbofish.is_none()
                    && e.args.is_empty() =>
            {
                let Expr::Field(f) = e.receiver.as_ref() else {
                    return false;
                };
                projection(f, self.record, self.records, self.param).is_some_and(|(ty, range)| {
                    if !matches!(ty, Type::Ptr(_)) {
                        return false;
                    }
                    bases.push(range);
                    true
                })
            }
            _ => false,
        }
    }

    fn scalar_reader(
        &self,
        expr: &Expr,
        output: &Type,
        method: &str,
        source: &str,
    ) -> Option<Range<usize>> {
        let field = match expr {
            Expr::Field(f)
                if source.get(self.field_type(f)?.span().byte_range())?
                    == source.get(output.span().byte_range())? =>
            {
                f
            }
            Expr::Cast(c)
                if c.attrs.is_empty()
                    && source.get(c.ty.span().byte_range())?
                        == source.get(output.span().byte_range())? =>
            {
                let Expr::Field(f) = c.expr.as_ref() else {
                    return None;
                };
                f
            }
            _ => return None,
        };
        let Member::Named(name) = &field.member else {
            return None;
        };
        if !field.attrs.is_empty()
            || name != method
            || !signature_scalar(self.field_type(field)?, self.aliases)
        {
            return None;
        }
        raw_base(&field.base, self.param)
    }

    fn field_type(&self, field: &syn::ExprField) -> Option<&Type> {
        let Member::Named(name) = &field.member else {
            return None;
        };
        member(self.record, name)
    }
}

fn render(
    source: &str,
    expr: &Expr,
    param: &syn::Ident,
    mut bases: Vec<Range<usize>>,
) -> Option<String> {
    let span = expr.span().byte_range();
    let mut out = source.get(span.clone())?.to_owned();
    let expected = format!("(*{param})");
    let mut cursor = span.end;
    bases.sort_unstable_by_key(|r| r.start);
    for range in bases.into_iter().rev() {
        if range.start < span.start || range.end > cursor || source.get(range.clone())? != expected
        {
            return None;
        }
        cursor = range.start;
        out.replace_range(range.start - span.start..range.end - span.start, "self");
    }
    Some(out)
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

    let constants = scalar_constants(items, &aliases);
    let mut generated: BTreeMap<String, BTreeMap<String, (&str, String)>> = BTreeMap::new();
    for item in items {
        let Item::Fn(f) = item else { continue };
        let Some((record, method, output, value, param)) = c_reader(f) else {
            continue;
        };
        if !signature_scalar(output, &aliases)
            || present.contains(&(record.clone(), method.clone()))
        {
            continue;
        }
        let Some(decl) = records.get(&record) else {
            continue;
        };
        let proof = BorrowProof {
            record: decl,
            records: &records,
            aliases: &aliases,
            constants: &constants,
            param,
        };
        let mut bases = Vec::new();
        if let Some(base) = proof.scalar_reader(value, output, &method, source) {
            bases.push(base);
        } else if simple_name(output).as_deref() != Some("bool")
            || !["is_", "has_", "match_"]
                .iter()
                .any(|prefix| method.starts_with(prefix))
            || !proof.predicate(value, &mut bases)
            || bases.is_empty()
        {
            continue;
        }
        let Some(rendered) = render(source, value, param, bases) else {
            continue;
        };
        let output = source
            .get(output.span().byte_range())
            .ok_or_else(|| io::Error::other("invalid reader return type span"))?;
        generated
            .entry(record)
            .or_default()
            .insert(method, (output, rendered));
    }

    let mut out = source.to_owned();
    let mut count = 0;
    for (record, members) in generated {
        out.push_str(&format!("\nimpl {record} {{\n"));
        for (member, (typ, rendered)) in members {
            let rendered = rendered.replace('\n', "\n    ");
            out.push_str(&format!(
                "    pub fn {member}(&self) -> {typ} {{\n        {rendered}\n    }}\n"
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

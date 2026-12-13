use super::{apply_changes, prepare, run_analysis, Changes};
use std::{collections::BTreeSet, fs, io, ops::Range, path::Path};
use syn::{
    BinOp, Expr, FnArg, Item, ItemFn, Lit, Pat, PathArguments, ReturnType, Stmt, Type, UnOp,
    Visibility,
};

/// Whitelist primitive scalar paths, not typedefs or user-defined types.
fn scalar(ty: &Type) -> bool {
    let Type::Path(ty) = ty else {
        return false;
    };
    if ty.qself.is_some()
        || !ty
            .path
            .segments
            .iter()
            .all(|seg| matches!(seg.arguments, PathArguments::None))
    {
        return false;
    }
    let names = ty
        .path
        .segments
        .iter()
        .map(|seg| seg.ident.to_string())
        .collect::<Vec<_>>();
    match names.as_slice() {
        [one] if ty.path.leading_colon.is_none() => matches!(
            one.as_str(),
            "bool"
                | "char"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
        ),
        [core, ffi, name] if ty.path.leading_colon.is_some() && core == "core" && ffi == "ffi" => {
            matches!(
                name.as_str(),
                "c_char"
                    | "c_schar"
                    | "c_uchar"
                    | "c_short"
                    | "c_ushort"
                    | "c_int"
                    | "c_uint"
                    | "c_long"
                    | "c_ulong"
                    | "c_longlong"
                    | "c_ulonglong"
            )
        }
        _ => false,
    }
}

fn ffi_integer_cast_receiver(expr: &Expr) -> bool {
    match expr {
        Expr::Paren(e) if e.attrs.is_empty() => ffi_integer_cast_receiver(&e.expr),
        Expr::Cast(e) if e.attrs.is_empty() => {
            matches!(e.ty.as_ref(), Type::Path(ty) if ty.path.leading_colon.is_some())
                && scalar(&e.ty)
        }
        _ => false,
    }
}

fn scalar_literal(value: &syn::ExprLit) -> bool {
    value.attrs.is_empty() && matches!(value.lit, Lit::Bool(_) | Lit::Char(_) | Lit::Int(_))
}

fn literal_const(expr: &Expr, aliases: &BTreeSet<String>) -> bool {
    match expr {
        Expr::Lit(e) => scalar_literal(e),
        Expr::Cast(e) => {
            e.attrs.is_empty()
                && signature_scalar(&e.ty, aliases)
                && matches!(e.expr.as_ref(), Expr::Lit(lit) if scalar_literal(lit))
        }
        _ => false,
    }
}

fn scalar_pattern(pattern: &Pat) -> bool {
    match pattern {
        Pat::Lit(p) => scalar_literal(p),
        Pat::Wild(p) => p.attrs.is_empty(),
        Pat::Or(p) => p.attrs.is_empty() && p.cases.iter().all(scalar_pattern),
        _ => false,
    }
}

fn pure_block(block: &syn::Block, values: &BTreeSet<String>, aliases: &BTreeSet<String>) -> bool {
    block.stmts.iter().enumerate().all(|(index, stmt)| {
        let Stmt::Expr(expr, semi) = stmt else {
            return false;
        };
        // Permit control statements before the tail, but no bindings or items.
        (matches!(
            expr,
            Expr::Return(_) | Expr::If(_) | Expr::Match(_) | Expr::Block(_)
        ) || (index + 1 == block.stmts.len() && semi.is_none()))
            && pure(expr, values, aliases)
    })
}

/// No free calls, statics, pointer coercions, bindings, dereferences, or macros.
/// Admit only the total integer intrinsic on an explicit canonical FFI integer
/// cast, so a trait method or locally shadowable type is not mistaken for it.
fn pure(expr: &Expr, params: &BTreeSet<String>, aliases: &BTreeSet<String>) -> bool {
    match expr {
        Expr::Lit(e) => scalar_literal(e),
        Expr::Return(e) => {
            e.attrs.is_empty()
                && e.expr
                    .as_deref()
                    .is_some_and(|value| pure(value, params, aliases))
        }
        Expr::Block(e) => {
            e.attrs.is_empty() && e.label.is_none() && pure_block(&e.block, params, aliases)
        }
        Expr::If(e) => {
            e.attrs.is_empty()
                && pure(&e.cond, params, aliases)
                && pure_block(&e.then_branch, params, aliases)
                && e.else_branch
                    .as_ref()
                    .is_none_or(|(_, expr)| pure(expr, params, aliases))
        }
        Expr::Match(e) => {
            e.attrs.is_empty()
                && pure(&e.expr, params, aliases)
                && e.arms.iter().all(|arm| {
                    arm.attrs.is_empty()
                        && arm.guard.is_none()
                        && scalar_pattern(&arm.pat)
                        && pure(&arm.body, params, aliases)
                })
        }
        Expr::Path(e) => {
            e.attrs.is_empty()
                && e.qself.is_none()
                && e.path
                    .get_ident()
                    .is_some_and(|id| params.contains(&id.to_string()))
        }
        Expr::Paren(e) => e.attrs.is_empty() && pure(&e.expr, params, aliases),
        Expr::Unary(e) => {
            e.attrs.is_empty()
                && matches!(e.op, UnOp::Not(_) | UnOp::Neg(_))
                && pure(&e.expr, params, aliases)
        }
        Expr::Cast(e) => {
            e.attrs.is_empty() && signature_scalar(&e.ty, aliases) && pure(&e.expr, params, aliases)
        }
        Expr::MethodCall(e) => {
            e.attrs.is_empty()
                && e.method == "trailing_zeros"
                && e.turbofish.is_none()
                && e.args.is_empty()
                && ffi_integer_cast_receiver(&e.receiver)
                && pure(&e.receiver, params, aliases)
        }
        Expr::Binary(e) => {
            e.attrs.is_empty()
                && matches!(
                    e.op,
                    BinOp::Eq(_)
                        | BinOp::Ne(_)
                        | BinOp::Lt(_)
                        | BinOp::Le(_)
                        | BinOp::Gt(_)
                        | BinOp::Ge(_)
                        | BinOp::And(_)
                        | BinOp::Or(_)
                        | BinOp::BitXor(_)
                        | BinOp::BitAnd(_)
                        | BinOp::BitOr(_)
                )
                && pure(&e.left, params, aliases)
                && pure(&e.right, params, aliases)
        }
        _ => false,
    }
}

fn signature_scalar(ty: &Type, aliases: &BTreeSet<String>) -> bool {
    scalar(ty)
        || matches!(ty, Type::Path(path) if path.qself.is_none()
            && path.path.get_ident().is_some_and(|id| aliases.contains(&id.to_string())))
}

fn approved_qualifier(
    function: &ItemFn,
    aliases: &BTreeSet<String>,
    constants: &BTreeSet<String>,
) -> Option<Range<usize>> {
    let sig = &function.sig;
    let qualifier = sig.unsafety.as_ref()?;
    // A standalone compiler inline hint does not change callable visibility,
    // type checking or linkage. Preserve it; other attributes are not proven.
    let supported_attrs = match function.attrs.as_slice() {
        [] => true,
        [attr] => matches!(&attr.meta, syn::Meta::Path(path) if path.is_ident("inline")),
        _ => false,
    };
    if !matches!(function.vis, Visibility::Inherited)
        || !supported_attrs
        || sig.asyncness.is_some()
        || sig.constness.is_some()
        || sig.variadic.is_some()
        || !sig.generics.params.is_empty()
        || sig.generics.where_clause.is_some()
        || sig.abi.as_ref()?.name.as_ref()?.value() != "C"
    {
        return None;
    }
    if !matches!(&sig.output, ReturnType::Type(_, ty) if signature_scalar(ty, aliases)) {
        return None;
    }
    let mut params = constants.clone();
    for arg in &sig.inputs {
        let FnArg::Typed(arg) = arg else {
            return None;
        };
        let Pat::Ident(pat) = arg.pat.as_ref() else {
            return None;
        };
        if !signature_scalar(&arg.ty, aliases)
            || !arg.attrs.is_empty()
            || !pat.attrs.is_empty()
            || pat.subpat.is_some()
            || pat.by_ref.is_some()
            || !params.insert(pat.ident.to_string())
        {
            return None;
        }
    }
    pure_block(&function.block, &params, aliases).then(|| qualifier.span.byte_range())
}

fn collect(items: &[Item], ranges: &mut Vec<Range<usize>>) {
    // Close only over unconditional aliases in this exact module. An alias
    // becomes eligible only if it resolves to an already known scalar; cycles,
    // imports, qualified aliases and non-scalar endpoints are never admitted.
    let mut pending = items
        .iter()
        .filter_map(|item| match item {
            Item::Type(alias)
                if alias.attrs.is_empty()
                    && alias.generics.params.is_empty()
                    && alias.generics.where_clause.is_none() =>
            {
                Some(alias)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut aliases = BTreeSet::new();
    loop {
        let before = pending.len();
        pending.retain(|alias| {
            if signature_scalar(&alias.ty, &aliases) {
                aliases.insert(alias.ident.to_string());
                false
            } else {
                true
            }
        });
        if pending.len() == before {
            break;
        }
    }
    // A selected constant has a scalar type and a self-contained literal
    // initializer. Never follow imports, macros, cfgs, statics or const chains.
    let constants = items
        .iter()
        .filter_map(|item| match item {
            Item::Const(c)
                if c.attrs.is_empty()
                    && c.generics.params.is_empty()
                    && c.generics.where_clause.is_none()
                    && signature_scalar(&c.ty, &aliases)
                    && literal_const(&c.expr, &aliases) =>
            {
                Some(c.ident.to_string())
            }
            _ => None,
        })
        .collect();
    for item in items {
        match item {
            Item::Fn(f) => ranges.extend(approved_qualifier(f, &aliases, &constants)),
            Item::Mod(m) if m.attrs.is_empty() => {
                if let Some((_, nested)) = &m.content {
                    collect(nested, ranges);
                }
            }
            _ => {}
        }
    }
}

pub(super) fn make_safe(crate_dir: &Path, scratch: &Path) -> io::Result<usize> {
    let (crate_dir, scratch) = prepare(crate_dir, scratch)?;
    let (inputs, _) = run_analysis(&crate_dir, &scratch, "before", false)?;
    let mut changes = Changes::new();
    let mut count = 0;
    for file in inputs {
        let original = fs::read_to_string(&file)?;
        // proc-macro2 normalizes these inputs; don't use its offsets here.
        if original.starts_with('\u{feff}')
            || original.contains("\r\n")
            || original.starts_with("#!") && !original.starts_with("#![")
        {
            continue;
        }
        let parsed = syn::parse_file(&original)
            .map_err(|error| io::Error::other(format!("{}: {error}", file.display())))?;
        let mut ranges = Vec::new();
        collect(&parsed.items, &mut ranges);
        if ranges.is_empty() {
            continue;
        }
        ranges.sort_unstable_by_key(|range| range.start);
        let mut rewritten = original.clone();
        let mut cursor = original.len();
        for range in ranges.into_iter().rev() {
            if range.end > cursor || original.get(range.clone()) != Some("unsafe") {
                return Err(io::Error::other(format!(
                    "unexpected qualifier range in {}",
                    file.display()
                )));
            }
            cursor = range.start;
            let separator = usize::from(original.as_bytes().get(range.end) == Some(&b' '));
            rewritten.replace_range(range.start..range.end + separator, "");
            count += 1;
        }
        changes.insert(file, (original, rewritten));
    }
    apply_changes(&changes, || {
        run_analysis(&crate_dir, &scratch, "after", false)?;
        Ok(())
    })?;
    Ok(count)
}

use super::{
    c_receiver, member, raw_base, simple_name,
    vector_records::{aliases, known_type_namespace, resolve_alias},
    Records,
};
use std::collections::{BTreeMap, BTreeSet};
use syn::{BinOp, Expr, Fields, Item, ItemFn, Lit, Member, ReturnType, Stmt, Type, Visibility};

fn signed_count(ty: &Type, aliases: &BTreeMap<String, &Type>) -> bool {
    resolve_alias(ty, aliases).and_then(simple_name).as_deref() == Some("i32")
}

fn integer(expr: &Expr, value: u8, aliases: &BTreeMap<String, &Type>) -> bool {
    match expr {
        Expr::Lit(e) if e.attrs.is_empty() => {
            matches!(&e.lit, Lit::Int(n) if (n.suffix().is_empty() || n.suffix() == "i32")
                && n.base10_parse::<u8>().ok() == Some(value))
        }
        Expr::Cast(e) if e.attrs.is_empty() && signed_count(&e.ty, aliases) => {
            integer(&e.expr, value, aliases)
        }
        _ => false,
    }
}

fn count_field(expr: &Expr, param: &syn::Ident) -> bool {
    matches!(expr, Expr::Field(f)
        if f.attrs.is_empty()
        && matches!(&f.member, Member::Named(name) if name == "count")
        && raw_base(&f.base, param).is_some())
}

fn is_null(expr: &Expr, param: &syn::Ident) -> bool {
    let Expr::MethodCall(check) = expr else {
        return false;
    };
    check.attrs.is_empty()
        && check.method == "is_null"
        && check.args.is_empty()
        && check.turbofish.is_none()
        && matches!(check.receiver.as_ref(), Expr::Path(p)
            if p.attrs.is_empty() && p.qself.is_none() && p.path.get_ident() == Some(param))
}

fn checked_count(
    function: &ItemFn,
    records: &Records<'_>,
    aliases: &BTreeMap<String, &Type>,
) -> Option<()> {
    let (receiver, param) = c_receiver(function, false)?;
    if receiver != "ecs_sparse_t" || function.sig.ident != "flecs_sparse_count" {
        return None;
    }
    let decl = records.get(&receiver)?;
    let Fields::Named(fields) = &decl.fields else {
        return None;
    };
    if !fields.named.iter().any(|f| {
        matches!(f.vis, Visibility::Public(_)) && f.ident.as_ref().is_some_and(|id| id == "count")
    }) {
        return None;
    }
    let ReturnType::Type(_, output) = &function.sig.output else {
        return None;
    };
    if !signed_count(output, aliases)
        || !signed_count(member(decl, &syn::parse_str("count").ok()?)?, aliases)
    {
        return None;
    }
    let [Stmt::Expr(Expr::If(guard), _), Stmt::Expr(Expr::Return(result), _)] =
        function.block.stmts.as_slice()
    else {
        return None;
    };
    let Expr::Binary(choice) = guard.cond.as_ref() else {
        return None;
    };
    let Expr::Binary(zero) = choice.right.as_ref() else {
        return None;
    };
    let [Stmt::Expr(Expr::Return(empty), _)] = guard.then_branch.stmts.as_slice() else {
        return None;
    };
    let Expr::Binary(subtract) = result.expr.as_deref()? else {
        return None;
    };
    (guard.attrs.is_empty()
        && guard.else_branch.is_none()
        && choice.attrs.is_empty()
        && matches!(choice.op, BinOp::Or(_))
        && is_null(&choice.left, param)
        && zero.attrs.is_empty()
        && matches!(zero.op, BinOp::Eq(_))
        && count_field(&zero.left, param)
        && integer(&zero.right, 0, aliases)
        && empty.attrs.is_empty()
        && integer(empty.expr.as_deref()?, 0, aliases)
        && result.attrs.is_empty()
        && subtract.attrs.is_empty()
        && matches!(subtract.op, BinOp::Sub(_))
        && count_field(&subtract.left, param)
        && integer(&subtract.right, 1, aliases))
    .then_some(())
}

pub(super) fn append(
    out: &mut String,
    items: &[Item],
    records: &Records<'_>,
    present: &BTreeSet<(String, String)>,
    generated: &BTreeMap<String, BTreeMap<String, (&str, String)>>,
    source: &str,
) -> usize {
    if !items
        .iter()
        .any(|item| matches!(item, Item::Fn(f) if f.sig.ident == "flecs_sparse_count"))
        || !known_type_namespace(source, items)
        || items.iter().any(|item| match item {
            Item::Type(t) => t.ident == "i32" || !t.attrs.is_empty(),
            Item::Trait(t) => t.ident == "i32",
            Item::TraitAlias(t) => t.ident == "i32",
            _ => false,
        })
        || present.contains(&("ecs_sparse_t".to_owned(), "checked_len".to_owned()))
        || generated
            .get("ecs_sparse_t")
            .is_some_and(|members| members.contains_key("checked_len"))
    {
        return 0;
    }
    let aliases = aliases(items);
    if !items
        .iter()
        .any(|item| matches!(item, Item::Fn(f) if checked_count(f, records, &aliases).is_some()))
    {
        return 0;
    }
    out.push_str(
        "\nimpl ecs_sparse_t {\n    /// Number of occupied slots, or `None` if the stored count is invalid.\n    /// This does not inspect or dereference the sparse storage.\n    pub fn checked_len(&self) -> ::core::option::Option<usize> {\n        let count = if self.count == 0 { 0 } else { self.count.checked_sub(1)? };\n        <::core::primitive::usize as ::core::convert::TryFrom<_>>::try_from(count).ok()\n    }\n}\n",
    );
    1
}

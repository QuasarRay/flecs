use super::{c_receiver, member, owned_defaults::canonical_null, raw_base, simple_name, Records};
use std::collections::{BTreeMap, BTreeSet};
use syn::{Expr, Item, ItemFn, Member, ReturnType, Stmt, Type, UnOp};

fn returned_value(stmts: &[Stmt]) -> Option<&Expr> {
    let [Stmt::Expr(Expr::Return(r), _)] = stmts else {
        return None;
    };
    r.attrs.is_empty().then_some(r.expr.as_deref()?)
}

/// Prove the nullable C getter returns either null or the address of the
/// table's embedded type. A safe shared receiver makes the null arm
/// unreachable; the returned borrow must be tied to that receiver.
/// Leave the exported C function intact, including its null behavior.
pub(super) fn table_type(function: &ItemFn, records: &Records<'_>) -> Option<()> {
    let (receiver, param) = c_receiver(function, false)?;
    if receiver != "ecs_table_t" || function.sig.ident != "ecs_table_get_type" {
        return None;
    }
    let ReturnType::Type(_, output) = &function.sig.output else {
        return None;
    };
    let Type::Ptr(output) = output.as_ref() else {
        return None;
    };
    if output.const_token.is_none()
        || output.mutability.is_some()
        || simple_name(&output.elem).as_deref() != Some("ecs_type_t")
        || !records.contains_key("ecs_type_t")
    {
        return None;
    }
    let [Stmt::Expr(Expr::If(select), _)] = function.block.stmts.as_slice() else {
        return None;
    };
    let Expr::Unary(test) = select.cond.as_ref() else {
        return None;
    };
    let Expr::MethodCall(check) = test.expr.as_ref() else {
        return None;
    };
    let Expr::Path(arg) = check.receiver.as_ref() else {
        return None;
    };
    if !select.attrs.is_empty()
        || !test.attrs.is_empty()
        || !matches!(test.op, UnOp::Not(_))
        || !check.attrs.is_empty()
        || check.method != "is_null"
        || check.turbofish.is_some()
        || !check.args.is_empty()
        || !arg.attrs.is_empty()
        || arg.qself.is_some()
        || arg.path.get_ident()? != param
    {
        return None;
    }
    let Expr::RawAddr(addr) = returned_value(&select.then_branch.stmts)? else {
        return None;
    };
    let Expr::Field(field) = addr.expr.as_ref() else {
        return None;
    };
    let Member::Named(name) = &field.member else {
        return None;
    };
    let Expr::Block(other) = select.else_branch.as_ref()?.1.as_ref() else {
        return None;
    };
    if !addr.attrs.is_empty()
        || !matches!(addr.mutability, syn::PointerMutability::Const(_))
        || !field.attrs.is_empty()
        || name != "type_0"
        || simple_name(member(records.get(&receiver)?, name)?).as_deref() != Some("ecs_type_t")
        || raw_base(&field.base, param).is_none()
        || !other.attrs.is_empty()
        || other.label.is_some()
        || !canonical_null(returned_value(&other.block.stmts)?, output)
    {
        return None;
    }
    Some(())
}

pub(super) fn append(
    out: &mut String,
    items: &[Item],
    records: &Records<'_>,
    present: &BTreeSet<(String, String)>,
    generated: &BTreeMap<String, BTreeMap<String, (&str, String)>>,
) -> usize {
    if present.contains(&("ecs_table_t".to_owned(), "table_type".to_owned()))
        || generated
            .get("ecs_table_t")
            .is_some_and(|members| members.contains_key("table_type"))
        || !items
            .iter()
            .any(|item| matches!(item, Item::Fn(f) if table_type(f, records).is_some()))
    {
        return 0;
    }
    out.push_str(
        "\nimpl ecs_table_t {\n    pub fn table_type(&self) -> &ecs_type_t {\n        &self.type_0\n    }\n}\n",
    );
    1
}

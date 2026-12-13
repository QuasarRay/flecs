use super::{integer, parse, RECORD, REEXPORT};
use crate::field_readers::{c_reader, c_receiver, count_reset, raw_base};
use crate::pure_helpers::{scalar_aliases, simple_name};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use syn::{
    spanned::Spanned,
    visit::{self, Visit},
    Expr, ForeignItem, Item, Member, Pat, Stmt, Type,
};

type Scalar<'a> = BTreeMap<String, &'a Type>;
#[derive(Clone)]
pub(super) enum Operation {
    Read {
        field: &'static str,
        result: &'static str,
    },
    Clear {
        zero: String,
    },
}

type Providers = BTreeMap<String, Operation>;

fn aliases(items: &[Item]) -> Scalar<'_> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Type(t)
                if t.attrs.is_empty()
                    && t.generics.params.is_empty()
                    && t.generics.where_clause.is_none() =>
            {
                Some((t.ident.to_string(), t.ty.as_ref()))
            }
            _ => None,
        })
        .collect()
}

pub(super) fn providers(source: &str, items: &[Item], layout: [&'static str; 2]) -> Providers {
    let aliases = aliases(items);
    let mut found = BTreeMap::new();
    for item in items {
        let Item::Fn(f) = item else { continue };
        let Some((record, method, output, Expr::Field(field), param)) = c_reader(f) else {
            continue;
        };
        let Member::Named(name) = &field.member else {
            continue;
        };
        let (field_name, expected) = match method.as_str() {
            "count" => ("count", layout[0]),
            "size" => ("size", layout[1]),
            _ => continue,
        };
        if record == RECORD
            && name == field_name
            && field.attrs.is_empty()
            && integer(output, &aliases) == Some(expected)
            && raw_base(&field.base, param)
                .and_then(|span| source.get(span))
                .is_some_and(|text| text == format!("(*{param})"))
        {
            found.insert(
                f.sig.ident.to_string(),
                Operation::Read {
                    field: field_name,
                    result: expected,
                },
            );
        }
    }
    if let Some(decl) = super::record(items, RECORD) {
        let scalars = scalar_aliases(items);
        for item in items {
            let Item::Fn(f) = item else { continue };
            if f.sig.ident != "ecs_vec_clear" {
                continue;
            }
            let Some((ty, param)) = c_receiver(f, true) else {
                continue;
            };
            if ty != RECORD {
                continue;
            }
            let Some(reset) = count_reset(f, decl, param, &scalars, source) else {
                continue;
            };
            let Some(zero) = reset.strip_prefix("self.count = ") else {
                continue;
            };
            if zero.contains("//") || zero.contains("/*") {
                continue;
            }
            found.insert(
                f.sig.ident.to_string(),
                Operation::Clear {
                    zero: zero.to_owned(),
                },
            );
        }
    }
    found
}

fn declarations(items: &[Item], providers: &Providers) -> Providers {
    let aliases = aliases(items);
    let mut found = BTreeMap::new();
    for item in items {
        let Item::ForeignMod(m) = item else { continue };
        if !m.attrs.is_empty() || m.abi.name.as_ref().is_none_or(|name| name.value() != "C") {
            continue;
        }
        for item in &m.items {
            let ForeignItem::Fn(f) = item else { continue };
            let name = f.sig.ident.to_string();
            let Some(operation) = providers.get(&name) else {
                continue;
            };
            let Some(syn::FnArg::Typed(arg)) = f.sig.inputs.first() else {
                continue;
            };
            let Type::Ptr(ptr) = arg.ty.as_ref() else {
                continue;
            };
            let matches_signature = match (operation, &f.sig.output) {
                (Operation::Read { result, .. }, syn::ReturnType::Type(_, output)) => {
                    ptr.const_token.is_some()
                        && ptr.mutability.is_none()
                        && integer(output, &aliases) == Some(*result)
                }
                (Operation::Clear { .. }, syn::ReturnType::Default) => {
                    ptr.mutability.is_some() && ptr.const_token.is_none()
                }
                _ => false,
            };
            if f.attrs.is_empty()
                && f.sig.inputs.len() == 1
                && f.sig.generics.params.is_empty()
                && f.sig.generics.where_clause.is_none()
                && f.sig.variadic.is_none()
                && arg.attrs.is_empty()
                && simple_name(&ptr.elem).as_deref() == Some(RECORD)
                && matches_signature
            {
                found.insert(name, operation.clone());
            }
        }
    }
    found
}

#[derive(Default)]
struct Body<'a> {
    bindings: BTreeMap<String, usize>,
    calls: Vec<&'a syn::ExprCall>,
    block_locals: Vec<(String, Range<usize>)>,
    statement_calls: BTreeSet<usize>,
    skip: bool,
}

impl<'a> Visit<'a> for Body<'a> {
    fn visit_pat_ident(&mut self, ident: &'a syn::PatIdent) {
        *self.bindings.entry(ident.ident.to_string()).or_default() += 1;
        visit::visit_pat_ident(self, ident);
    }

    fn visit_expr_call(&mut self, call: &'a syn::ExprCall) {
        self.calls.push(call);
        visit::visit_expr_call(self, call);
    }

    fn visit_block(&mut self, block: &'a syn::Block) {
        let block_end = block.span().byte_range().end;
        for stmt in &block.stmts {
            if let Stmt::Local(local) = stmt {
                if let Some(name) = local_name(local) {
                    self.block_locals
                        .push((name, local.span().byte_range().end..block_end));
                }
            }
        }
        visit::visit_block(self, block);
    }

    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let Stmt::Expr(Expr::Call(call), Some(_)) = stmt {
            self.statement_calls.insert(call.span().byte_range().start);
        }
        visit::visit_stmt(self, stmt);
    }

    fn visit_item(&mut self, _: &'a Item) {
        // A local item may shadow either the C symbol or the vector type.
        self.skip = true;
    }

    fn visit_macro(&mut self, _: &'a syn::Macro) {
        // The token body may manufacture bindings or names we cannot resolve.
        self.skip = true;
    }

    fn visit_attribute(&mut self, _: &'a syn::Attribute) {
        // Prevent conditional bindings (including in parameter patterns).
        self.skip = true;
    }
}

fn local_name(local: &syn::Local) -> Option<String> {
    let Pat::Type(pat) = &local.pat else {
        return None;
    };
    let Pat::Ident(id) = pat.pat.as_ref() else {
        return None;
    };
    let init = local.init.as_ref()?;
    if id.by_ref.is_some()
        || id.subpat.is_some()
        || init.diverge.is_some()
        || simple_name(&pat.ty).as_deref() != Some(RECORD)
    {
        return None;
    }
    Some(id.ident.to_string())
}

fn simple_path(expr: &Expr) -> Option<String> {
    let Expr::Path(p) = expr else { return None };
    (p.qself.is_none() && p.attrs.is_empty())
        .then(|| p.path.get_ident().map(ToString::to_string))
        .flatten()
}

fn plan_body(
    f: &syn::ItemFn,
    declarations: &Providers,
    source: &str,
) -> Vec<(Range<usize>, String)> {
    if !f
        .attrs
        .iter()
        .all(|attr| attr.path().is_ident("no_mangle") || attr.path().is_ident("inline"))
    {
        return Vec::new();
    }
    let mut body = Body::default();
    body.visit_signature(&f.sig);
    body.visit_block(&f.block);
    if body.skip {
        return Vec::new();
    }
    let locals: BTreeMap<_, _> = body
        .block_locals
        .into_iter()
        .filter(|(name, _)| body.bindings.get(name) == Some(&1))
        .collect();
    body.calls
        .into_iter()
        .filter_map(|call| {
            if !call.attrs.is_empty() || call.args.len() != 1 {
                return None;
            }
            let callee = simple_path(&call.func)?;
            let operation = declarations.get(&callee)?;
            if body.bindings.contains_key(&callee) {
                return None;
            }
            let Expr::RawAddr(addr) = call.args.first()? else {
                return None;
            };
            if !addr.attrs.is_empty() {
                return None;
            }
            let name = simple_path(&addr.expr)?;
            let range = call.span().byte_range();
            let scope = locals.get(&name)?;
            if !scope.contains(&range.start) || range.end > scope.end {
                return None;
            }
            let text = source.get(range.clone())?;
            if text.contains("//") || text.contains("/*") {
                return None;
            }
            let replacement = match operation {
                Operation::Read { field, .. } => format!("{name}.{field}"),
                Operation::Clear { zero }
                    if matches!(addr.mutability, syn::PointerMutability::Mut(_))
                        && body.statement_calls.contains(&range.start) =>
                {
                    format!("{name}.count = {zero}")
                }
                _ => return None,
            };
            Some((range, replacement))
        })
        .collect()
}

/// Replace a proven scalar operation on an initialized place with a
/// field read or an assignment. The local must belong to a containing
/// lexical block. Never introduce a reference over potentially aliased
/// memory or rewrite calls on pointees or array elements.
pub(super) fn rewrite(source: &str, providers: &Providers) -> Option<(String, usize)> {
    if !source.contains(REEXPORT) {
        return None;
    }
    let parsed = parse(source)?;
    if !super::known_type_namespace(source, &parsed.items) {
        return None;
    }
    let reexport = parsed.items.iter().any(|item| {
        matches!(item, Item::Use(it) if it.attrs.is_empty()
            && source.get(it.span().byte_range()) == Some(REEXPORT))
    });
    if !reexport {
        return None;
    }
    let declarations = declarations(&parsed.items, providers);
    if declarations.is_empty() {
        return None;
    }
    let mut edits = Vec::new();
    for item in &parsed.items {
        if let Item::Fn(f) = item {
            edits.extend(plan_body(f, &declarations, source));
        }
    }
    let mut current = source.to_owned();
    edits.sort_unstable_by_key(|(span, _)| span.start);
    let mut end = source.len();
    let count = edits.len();
    for (span, value) in edits.into_iter().rev() {
        if span.end > end {
            return None;
        }
        end = span.start;
        current.replace_range(span, &value);
    }
    Some((current, count))
}

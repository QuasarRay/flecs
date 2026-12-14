mod checked_count;
mod inline_borrow;
mod owned_defaults;
mod vector_records;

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

/// One raw record pointer in an unadorned C ABI entrypoint.
fn c_receiver(function: &ItemFn, exclusive: bool) -> Option<(String, &syn::Ident)> {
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
        || ptr.mutability.is_some() != exclusive
        || ptr.const_token.is_some() == exclusive
    {
        return None;
    }
    Some((simple_name(&ptr.elem)?, &param.ident))
}

fn c_method_name(function: &ItemFn, record: &str) -> Option<String> {
    let name = function.sig.ident.to_string();
    let method = name
        .strip_prefix(record.strip_suffix("_t")?)?
        .strip_prefix('_')?
        .to_owned();
    syn::parse_str::<syn::Ident>(&method).ok()?;
    Some(method)
}

// Rust's raw pointer inherent predicate. Check the same bare parameter,
// with no type arguments, argument evaluation, or custom call.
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

fn null_only_statement(stmt: &Stmt, param: &syn::Ident) -> bool {
    let select = match stmt {
        Stmt::Expr(Expr::If(select), _) => select,
        Stmt::Expr(Expr::Block(block), _) if block.attrs.is_empty() => {
            let [Stmt::Expr(Expr::If(select), _)] = block.block.stmts.as_slice() else {
                return false;
            };
            select
        }
        _ => return false,
    };
    if !select.attrs.is_empty() {
        return false;
    }
    if is_null(&select.cond, param) {
        return select.else_branch.is_none();
    }
    // C2Rust may produce a labeled, inverted assertion block. On a
    // non-null input its then block must be empty, with all side effects
    // restricted to the discarded else arm.
    let Expr::Unary(test) = select.cond.as_ref() else {
        return false;
    };
    test.attrs.is_empty()
        && matches!(test.op, UnOp::Not(_))
        && is_null(&test.expr, param)
        && select.then_branch.stmts.is_empty()
        && select.else_branch.as_ref().is_some_and(|(_, arm)|
            matches!(arm.as_ref(), Expr::Block(b) if b.attrs.is_empty() && b.label.is_none()))
}

/// One raw shared-pointer input and one value expression. The original C
/// entrypoint will remain byte-for-byte unchanged.
fn c_reader(function: &ItemFn) -> Option<(String, String, &Type, &Expr, &syn::Ident)> {
    let (record, param) = c_receiver(function, false)?;
    let method = c_method_name(function, &record)?;
    let ReturnType::Type(_, output) = &function.sig.output else {
        return None;
    };
    let (Stmt::Expr(expr, semi), prefix) = function.block.stmts.split_last()? else {
        return None;
    };
    if !prefix.is_empty()
        && (record != "ecs_table_t"
            || !matches!(method.as_str(), "count" | "size")
            || prefix.len() > 2
            || !prefix.iter().all(|stmt| null_only_statement(stmt, param)))
    {
        return None;
    }
    let value = match expr {
        Expr::Return(r) if r.attrs.is_empty() => r.expr.as_deref()?,
        other if semi.is_none() => other,
        _ => return None,
    };
    Some((record, method, output, value, param))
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

type Callees = BTreeMap<String, (String, String)>;
type Edit = (Range<usize>, String);

struct BorrowProof<'a> {
    record: &'a ItemStruct,
    records: &'a Records<'a>,
    aliases: &'a BTreeSet<String>,
    constants: &'a BTreeSet<String>,
    param: &'a syn::Ident,
    source: &'a str,
    callees: &'a Callees,
}

impl BorrowProof<'_> {
    fn predicate(&self, expr: &Expr, edits: &mut Vec<Edit>) -> bool {
        match expr {
            Expr::Lit(e) => literal(e),
            Expr::Path(e) => known_const(e, self.constants),
            Expr::Paren(e) => e.attrs.is_empty() && self.predicate(&e.expr, edits),
            Expr::Unary(e) => {
                e.attrs.is_empty() && matches!(e.op, UnOp::Not(_)) && self.predicate(&e.expr, edits)
            }
            Expr::Cast(e) => {
                e.attrs.is_empty()
                    && signature_scalar(&e.ty, self.aliases)
                    && self.predicate(&e.expr, edits)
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
                    && self.predicate(&e.left, edits)
                    && self.predicate(&e.right, edits)
            }
            Expr::Field(f) => {
                projection(f, self.record, self.records, self.param).is_some_and(|(ty, range)| {
                    if !signature_scalar(ty, self.aliases) {
                        return false;
                    }
                    self.read_base(range).is_some_and(|edit| {
                        edits.push(edit);
                        true
                    })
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
                    self.read_base(range).is_some_and(|edit| {
                        edits.push(edit);
                        true
                    })
                })
            }
            Expr::Call(call) => self.proven_call(call).is_some_and(|edit| {
                edits.push(edit);
                true
            }),
            _ => false,
        }
    }

    fn read_base(&self, range: Range<usize>) -> Option<Edit> {
        (self.source.get(range.clone())? == format!("(*{})", self.param))
            .then(|| (range, "self".to_owned()))
    }

    /// Compose only with an exact predicate that this same invocation has
    /// already proven and emitted. Borrow a named embedded record, never
    /// a pointee, foreign or user-provided method, or mutable address.
    fn proven_call(&self, call: &syn::ExprCall) -> Option<Edit> {
        if !call.attrs.is_empty() || call.args.len() != 1 {
            return None;
        }
        let Expr::Path(callee) = call.func.as_ref() else {
            return None;
        };
        if !callee.attrs.is_empty() || callee.qself.is_some() {
            return None;
        }
        let (record, method) = self.callees.get(&callee.path.get_ident()?.to_string())?;
        let Expr::RawAddr(addr) = call.args.first()? else {
            return None;
        };
        if !addr.attrs.is_empty() || !matches!(addr.mutability, syn::PointerMutability::Const(_)) {
            return None;
        }
        let Expr::Field(field) = addr.expr.as_ref() else {
            return None;
        };
        let (ty, base) = projection(field, self.record, self.records, self.param)?;
        if simple_name(ty).as_ref()? != record {
            return None;
        }
        let rendered = render(self.source, &addr.expr, vec![self.read_base(base)?])?;
        // Use the exact inherent method rather than a same-named trait method.
        Some((
            call.span().byte_range(),
            format!("{record}::{method}(&{rendered})"),
        ))
    }

    fn scalar_reader(
        &self,
        expr: &Expr,
        output: &Type,
        method: &str,
        source: &str,
    ) -> Option<Range<usize>> {
        let (field, cast) = match expr {
            Expr::Field(f) => (f, None),
            Expr::Cast(c) if c.attrs.is_empty() => {
                let Expr::Field(f) = c.expr.as_ref() else {
                    return None;
                };
                (f, Some(c.ty.as_ref()))
            }
            _ => return None,
        };
        let Member::Named(name) = &field.member else {
            return None;
        };
        let (ty, base) = projection(field, self.record, self.records, self.param)?;
        if name != method
            || !signature_scalar(ty, self.aliases)
            || source.get(cast.unwrap_or(ty).span().byte_range())?
                != source.get(output.span().byte_range())?
        {
            return None;
        }
        Some(base)
    }
}

fn render(source: &str, expr: &Expr, mut edits: Vec<Edit>) -> Option<String> {
    let span = expr.span().byte_range();
    let mut out = source.get(span.clone())?.to_owned();
    let mut cursor = span.end;
    edits.sort_unstable_by_key(|(r, _)| r.start);
    for (range, replacement) in edits.into_iter().rev() {
        if range.start < span.start || range.end > cursor || source.get(range.clone()).is_none() {
            return None;
        }
        cursor = range.start;
        out.replace_range(
            range.start - span.start..range.end - span.start,
            &replacement,
        );
    }
    Some(out)
}

fn zero_value(expr: &Expr, aliases: &BTreeSet<String>) -> bool {
    match expr {
        Expr::Lit(e) => {
            e.attrs.is_empty()
                && matches!(&e.lit, Lit::Int(n) if n.base10_parse::<u128>().is_ok_and(|value| value == 0))
        }
        Expr::Cast(e) => {
            e.attrs.is_empty() && signature_scalar(&e.ty, aliases) && zero_value(&e.expr, aliases)
        }
        _ => false,
    }
}

/// A safe clear adds no new writes: initialized Rust callers can already
/// assign to this public scalar field. Do not copy pointer writes, multiple
/// statements, nested projections, or calls into a safe method.
fn count_reset(
    function: &ItemFn,
    record: &ItemStruct,
    param: &syn::Ident,
    aliases: &BTreeSet<String>,
    source: &str,
) -> Option<String> {
    if !matches!(function.sig.output, ReturnType::Default) {
        return None;
    }
    let [Stmt::Expr(expr @ Expr::Assign(assign), Some(_))] = function.block.stmts.as_slice() else {
        return None;
    };
    let Expr::Field(field) = assign.left.as_ref() else {
        return None;
    };
    let Member::Named(name) = &field.member else {
        return None;
    };
    let Fields::Named(fields) = &record.fields else {
        return None;
    };
    if !assign.attrs.is_empty()
        || !field.attrs.is_empty()
        || name != "count"
        || !fields.named.iter().any(|field| {
            field.ident.as_ref() == Some(name)
                && field.attrs.is_empty()
                && matches!(field.vis, Visibility::Public(_))
                && signature_scalar(&field.ty, aliases)
        })
        || !zero_value(&assign.right, aliases)
    {
        return None;
    }
    let base = raw_base(&field.base, param)?;
    if source.get(base.clone())? != format!("(*{param})") {
        return None;
    }
    render(source, expr, vec![(base, "self".to_owned())])
}

fn rewrite(
    source: &str,
    items: &[Item],
) -> io::Result<(String, usize, usize, usize, usize, usize)> {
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
    let mut callees = Callees::new();
    loop {
        let mut progress = false;
        for item in items {
            let Item::Fn(f) = item else { continue };
            let Some((record, method, output, value, param)) = c_reader(f) else {
                continue;
            };
            if !signature_scalar(output, &aliases)
                || present.contains(&(record.clone(), method.clone()))
                || generated
                    .get(&record)
                    .is_some_and(|members| members.contains_key(&method))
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
                source,
                callees: &callees,
            };
            let bool_output = simple_name(output).as_deref() == Some("bool");
            let mut edits = Vec::new();
            if let Some(base) = proof.scalar_reader(value, output, &method, source) {
                let Some(edit) = proof.read_base(base) else {
                    continue;
                };
                edits.push(edit);
            } else if !bool_output
                || !["is_", "has_", "match_"]
                    .iter()
                    .any(|prefix| method.starts_with(prefix))
                || !proof.predicate(value, &mut edits)
                || edits.is_empty()
            {
                continue;
            }
            let Some(rendered) = render(source, value, edits) else {
                continue;
            };
            let output = source
                .get(output.span().byte_range())
                .ok_or_else(|| io::Error::other("invalid reader return type span"))?;
            if bool_output {
                callees.insert(f.sig.ident.to_string(), (record.clone(), method.clone()));
            }
            progress = true;
            generated
                .entry(record)
                .or_default()
                .insert(method, (output, rendered));
        }

        if !progress {
            break;
        }
    }
    let mut resets = BTreeMap::new();
    for item in items {
        let Item::Fn(f) = item else { continue };
        let Some((record, param)) = c_receiver(f, true) else {
            continue;
        };
        let Some(method) = c_method_name(f, &record) else {
            continue;
        };
        if method != "clear"
            || present.contains(&(record.clone(), method.clone()))
            || generated
                .get(&record)
                .is_some_and(|members| members.contains_key(&method))
        {
            continue;
        }
        let Some(decl) = records.get(&record) else {
            continue;
        };
        if let Some(rendered) = count_reset(f, decl, param, &aliases, source) {
            resets.insert(record, rendered);
        }
    }

    let mut out = source.to_owned();
    let counts = checked_count::append(&mut out, items, &records, &present, &generated, source);
    let borrows = inline_borrow::append(&mut out, items, &records, &present, &generated);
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
    let resets_count = resets.len();
    for (record, rendered) in resets {
        let rendered = rendered.replace('\n', "\n    ");
        out.push_str(&format!(
            "\nimpl {record} {{\n    pub fn clear(&mut self) {{\n        {rendered};\n    }}\n}}\n"
        ));
    }
    let defaults_count = owned_defaults::append(&mut out, items, &records, &aliases, source);
    Ok((out, count, resets_count, defaults_count, borrows, counts))
}

pub(super) struct RefactorReport {
    pub count: usize,
    pub resets_count: usize,
    pub defaults_count: usize,
    pub reexports: usize,
    pub reads: usize,
    pub bitsets: usize,
    pub query_terms: usize,
    pub borrows_count: usize,
    pub allocators: usize,
    pub block_allocators: usize,
    pub checked_counts: usize,
    pub table_types: usize,
    pub time_methods: usize,
    pub time_reexports: usize,
    pub time_entrypoints: usize,
    pub poly_headers: usize,
    pub entity_defaults: usize,
    pub entity_descriptors: usize,
    pub value_defaults: usize,
    pub value_records: usize,
}

pub(super) fn add(candidate: &Path, scratch: &Path) -> io::Result<RefactorReport> {
    let (candidate, scratch) = prepare(candidate, scratch)?;
    let (inputs, _) = run_analysis(&candidate, &scratch, "before", false)?;
    let mut changes = Changes::new();
    let mut count = 0;
    let mut resets_count = 0;
    let mut defaults_count = 0;
    let mut borrows_count = 0;
    let mut checked_counts = 0;
    for file in &inputs {
        let source = fs::read_to_string(file)?;
        // syn spans refer to normalized text for these inputs.
        if source.starts_with('\u{feff}')
            || source.contains("\r\n")
            || source.starts_with("#!") && !source.starts_with("#![")
        {
            continue;
        }
        let parsed = syn::parse_file(&source)
            .map_err(|error| io::Error::other(format!("{}: {error}", file.display())))?;
        let (rewritten, n, resets, defaults, borrows, counts) = rewrite(&source, &parsed.items)?;
        if n != 0 || resets != 0 || defaults != 0 || borrows != 0 || counts != 0 {
            changes.insert(file.clone(), (source, rewritten));
            count += n;
            resets_count += resets;
            defaults_count += defaults;
            borrows_count += borrows;
            checked_counts += counts;
        }
    }
    let (reexports, reads) = vector_records::plan(&candidate, &inputs, &mut changes)?;
    let bitsets = vector_records::plan_bitsets(&candidate, &inputs, &mut changes)?;
    let query_terms = vector_records::plan_query_terms(&candidate, &inputs, &mut changes)?;
    let (allocators, block_allocators) =
        vector_records::plan_allocators(&candidate, &inputs, &mut changes)?;
    let table_types = vector_records::plan_table_types(&candidate, &inputs, &mut changes)?;
    let (time_methods, time_reexports, time_entrypoints) =
        vector_records::plan_time_records(&candidate, &inputs, &mut changes)?;
    let poly_headers = vector_records::plan_poly_headers(&candidate, &inputs, &mut changes)?;
    let ((entity_defaults, entity_descriptors), (value_defaults, value_records)) = vector_records::plan_entity_desc(&candidate, &inputs, &mut changes)?;
    apply_changes(&changes, || {
        run_analysis(&candidate, &scratch, "after", false)?;
        Ok(())
    })?;
    Ok(RefactorReport {
        count,
        resets_count,
        defaults_count,
        reexports,
        reads,
        bitsets,
        query_terms,
        borrows_count,
        allocators,
        block_allocators,
        checked_counts,
        table_types,
        time_methods,
        time_reexports,
        time_entrypoints,
        poly_headers,
        entity_defaults,
        entity_descriptors,
        value_defaults,
        value_records,
    })
}

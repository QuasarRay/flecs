use super::*;

#[derive(Copy, Clone, Debug)]
pub enum VaPart {
    Start(CDeclId),
    End(CDeclId),
    Copy(CDeclId),
}

macro_rules! match_or {
    ([$e:expr] $p:pat => $r:tt) => {
        let $r = match $e {
            $p => $r,
            _ => return None,
        };
    };
    ([$e:expr] $p:pat if $g:expr => $r:tt) => {
        let $r = match $e {
            $p if $g => $r,
            _ => return None,
        };
    };
}

impl<'c> Translation<'c> {
    /// Modern Rust owns each va_list, whereas SysV's array parameter borrows
    /// the original cursor through C array decay. Model that borrow explicitly.
    pub fn modern_x86_va_list(&self) -> bool {
        let types = self.type_converter.borrow();
        types.modern_x86_va_list || types.stable_x86_va_list
    }

    pub fn stable_x86_va_list(&self) -> bool {
        self.type_converter.borrow().stable_x86_va_list
    }

    pub fn convert_modern_va_list_place(
        &self,
        ctx: ExprContext,
        expr: CExprId,
    ) -> TranslationResult<WithStmts<Box<Expr>>> {
        let CExprKind::ImplicitCast(_, operand, CastKind::ArrayToPointerDecay, _, _) =
            self.ast_context[expr].kind
        else {
            return Err(TranslationError::generic("expected local va_list storage"));
        };
        self.convert_expr(ctx, operand, None)
    }

    /// Returns true iff `va_start`, `va_end`, or `va_copy` may be called on `decl_id`.
    pub fn is_va_decl(&self, decl_id: CDeclId) -> bool {
        let fn_ctx = self.function_context.borrow();
        if let Some(ref decls) = fn_ctx.va_list_decl_ids {
            decls.contains(&decl_id)
        } else {
            false
        }
    }

    pub fn match_vastart(&self, expr: CExprId) -> Option<CDeclId> {
        // struct-based va_list (e.g. x86_64)
        fn match_vastart_struct(ast_context: &TypedAstContext, expr: CExprId) -> Option<CDeclId> {
            match_or! { [ast_context[expr].kind]
            CExprKind::ImplicitCast(_, e, _, _, _) => e }
            match_or! { [ast_context[e].kind]
            CExprKind::DeclRef(_, va_id, _) => va_id }
            Some(va_id)
        }

        // struct-based va_list (e.g. x86_64) where va_list is accessed as a struct member
        // supporting this pattern is necessary to transpile apache httpd
        fn match_vastart_struct_member(
            ast_context: &TypedAstContext,
            expr: CExprId,
        ) -> Option<CDeclId> {
            match_or! { [ast_context[expr].kind]
            CExprKind::ImplicitCast(_, me, _, _, _) => me }
            match_or! { [ast_context[me].kind]
            CExprKind::Member(_, e, _, _, _) => e }
            match_or! { [ast_context[e].kind]
            CExprKind::DeclRef(_, va_id, _) => va_id }
            Some(va_id)
        }

        // struct-based va_list (e.g. x86_64) where va_list is accessed as a member of a struct pointer
        // supporting this pattern is necessary to transpile [graphviz](https://gitlab.com/graphviz/graphviz/-/blob/5.0.0/lib/sfio/sftable.c#L321)
        fn match_vastart_struct_pointer_member(
            ast_context: &TypedAstContext,
            expr: CExprId,
        ) -> Option<CDeclId> {
            match_or! { [ast_context[expr].kind]
            CExprKind::ImplicitCast(_, me, _, _, _) => me }
            match_or! { [ast_context[me].kind]
            CExprKind::Member(_, ie, _, _, _) => ie }
            match_or! { [ast_context[ie].kind]
            CExprKind::ImplicitCast(_, e, _, _, _) => e }
            match_or! { [ast_context[e].kind]
            CExprKind::DeclRef(_, va_id, _) => va_id }
            Some(va_id)
        }

        // char pointer-based va_list (e.g. x86)
        fn match_vastart_pointer(ast_context: &TypedAstContext, expr: CExprId) -> Option<CDeclId> {
            match_or! { [ast_context[expr].kind]
            CExprKind::DeclRef(_, va_id, _) => va_id }
            Some(va_id)
        }

        match_vastart_struct(&self.ast_context, expr)
            .or_else(|| match_vastart_pointer(&self.ast_context, expr))
            .or_else(|| match_vastart_struct_member(&self.ast_context, expr))
            .or_else(|| match_vastart_struct_pointer_member(&self.ast_context, expr))
    }

    pub fn match_vaend(&self, expr: CExprId) -> Option<CDeclId> {
        self.match_vastart(expr)
    }

    pub fn match_vacopy(&self, dst_expr: CExprId, src_expr: CExprId) -> Option<(CDeclId, CDeclId)> {
        let dst_id = self.match_vastart(dst_expr);
        let src_id = self.match_vastart(src_expr);
        if let (Some(did), Some(sid)) = (dst_id, src_id) {
            return Some((did, sid));
        }
        None
    }

    pub fn match_vacopy_destination(&self, dst: CExprId, src: CExprId) -> Option<CDeclId> {
        if self.modern_x86_va_list()
            && self.ast_context[src].kind.get_type()
                .is_some_and(|ty| self.ast_context.is_va_list(ty))
        {
            // Moving a view through a C record does not make it an owned
            // cursor. For this broader source form, require local destination storage.
            if let CExprKind::ImplicitCast(_, operand, CastKind::ArrayToPointerDecay, _, _) =
                self.ast_context[dst].kind
            {
                if let CExprKind::DeclRef(_, id, _) = self.ast_context[operand].kind {
                    if matches!(self.ast_context[id].kind, CDeclKind::Variable {
                        has_static_duration: false, has_thread_duration: false, ..
                    }) {
                        return Some(id);
                    }
                }
            }
        }
        self.match_vacopy(dst, src).map(|(destination, _)| destination)
    }

    pub fn is_modern_va_list_array_pointer(&self, ty: CTypeId) -> bool {
        self.modern_x86_va_list()
            && self.ast_context.get_pointee_qual_type(ty).is_some_and(|pointee| {
                self.ast_context.is_va_list(pointee.ctype)
                    && matches!(self.ast_context.resolve_type(pointee.ctype).kind,
                        CTypeKind::ConstantArray(_, 1))
            })
    }

    pub fn match_vapart(&self, expr: CExprId) -> Option<VaPart> {
        match_or! { [self.ast_context[expr].kind]
        CExprKind::Call(_, func, ref args) => (func, args) }
        match_or! { [self.ast_context[func].kind]
        CExprKind::ImplicitCast(_, fexp, CastKind::BuiltinFnToFnPtr, _, _) => fexp }
        match_or! { [self.ast_context[fexp].kind]
        CExprKind::DeclRef(_, decl_id, _) => decl_id }
        match_or! { [self.ast_context[decl_id].kind]
        CDeclKind::Function { ref name, .. } => name }
        match name as &str {
            "__builtin_va_start" => {
                if args.len() != 2 {
                    return None;
                }
                self.match_vastart(args[0]).map(VaPart::Start)
            }

            "__builtin_va_copy" => {
                if args.len() != 2 {
                    return None;
                }
                self.match_vacopy_destination(args[0], args[1]).map(VaPart::Copy)
            }

            "__builtin_va_end" => {
                if args.len() != 1 {
                    return None;
                }
                self.match_vaend(args[0]).map(VaPart::End)
            }

            _ => None,
        }
    }

    pub fn convert_vaarg(
        &self,
        ctx: ExprContext,
        ty: CQualTypeId,
        val_id: CExprId,
    ) -> TranslationResult<WithStmts<Box<Expr>>> {
        if self.stable_x86_va_list() {
            return Err(TranslationError::generic("stable variadic bridge does not yet support va_arg extraction"));
        }
        if self.tcfg.translate_valist {
            let mut val = self.convert_expr(ctx.used(), val_id, None)?;
            if self.modern_x86_va_list() {
                val = val.map(|val| mk().unary_expr(UnOp::Deref(Default::default()), val));
            }

            // The current implementation of the C-variadics feature doesn't allow us to
            // return `Option<fn(...) -> _>` from `VaList::arg`, so we detect function pointers
            // and construct the corresponding unsafe type `* mut fn(...) -> _`.
            let fn_ptr_ty: Option<Box<Type>> = {
                let resolved_ctype = self.ast_context.resolve_type(ty.ctype);
                if let CTypeKind::Pointer(p) = resolved_ctype.kind {
                    // ty is a pointer type
                    let resolved_ctype = self.ast_context.resolve_type(p.ctype);
                    if let CTypeKind::Function(ret, ref params, is_variadic, is_noreturn, _) =
                        resolved_ctype.kind
                    {
                        // ty is a function pointer type -> build Rust unsafe function pointer type
                        let opt_ret = if is_noreturn { None } else { Some(ret) };

                        let fn_ty = self.type_converter.borrow_mut().convert_function(
                            &self.ast_context,
                            opt_ret,
                            params,
                            is_variadic,
                        )?;

                        let m = if p.qualifiers.is_const {
                            Mutability::Immutable
                        } else {
                            Mutability::Mutable
                        };
                        Some(mk().set_mutbl(m).ptr_ty(fn_ty))
                    } else {
                        None
                    }
                } else {
                    None
                }
            };

            let have_fn_ptr = fn_ptr_ty.is_some();
            let mut arg_ty = fn_ptr_ty.unwrap_or_else(|| self.convert_type(ty.ctype).unwrap());

            let mut real_arg_ty = None;
            if self
                .ast_context
                .get_pointee_qual_type(ty.ctype)
                .map_or(false, |ty| {
                    self.ast_context.is_forward_declared_type(ty.ctype)
                })
            {
                real_arg_ty = Some(arg_ty.clone());
                arg_ty = mk()
                    .mutbl()
                    .ptr_ty(mk().abs_path_ty(vec!["core", "ffi", "c_void"]));
            }

            val.and_then(|val| {
                let path = mk().path_segment_with_args(
                    mk().ident(if self.modern_x86_va_list() { "next_arg" } else { "arg" }),
                    mk().angle_bracketed_args(vec![arg_ty]),
                );
                let mut val = mk().method_call_expr(val, path, vec![]);
                if let Some(ty) = real_arg_ty {
                    val = mk().cast_expr(val, ty);
                }

                if ctx.is_unused() {
                    Ok(WithStmts::new(
                        vec![mk().semi_stmt(val)],
                        self.panic_or_err("convert_vaarg unused"),
                    ))
                } else {
                    let val = if have_fn_ptr {
                        // transmute result of call to `arg` when expecting a function pointer
                        transmute_expr(mk().infer_ty(), mk().infer_ty(), val)
                    } else {
                        val
                    };

                    Ok(WithStmts::new_val(val))
                }
            })
        } else {
            Err(format_err!("Variable argument list translation is not enabled.").into())
        }
    }

    /// Update the current function context by i) enabling the C variadics feature, ii) naming the
    /// Rust function argument that corresponds to the ellipsis in the original C function, and iii)
    /// building a list of variable declarations to be translated into `VaListImpl`s. Returns the
    /// name of the `VaList` function argument for convenience.
    pub fn register_va_decls(&self, body: CStmtId) -> String {
        if !self.stable_x86_va_list() {
            self.use_feature("c_variadic");
        }

        let va_list_arg_name = self.renamer.borrow_mut().pick_name("args");

        // collect `va_list` variables that are `va_start`ed, `va_end`ed, or `va_copied`.
        let mut va_list_decl_ids: IndexSet<CDeclId> = IndexSet::new();

        for s in DFExpr::new(&self.ast_context, body.into()) {
            if let SomeId::Expr(e) = s {
                if let Some(part) = self.match_vapart(e) {
                    let id = match part {
                        VaPart::Start(va_id) | VaPart::End(va_id) => va_id,
                        VaPart::Copy(dst_va_id) => dst_va_id,
                    };
                    va_list_decl_ids.insert(id);
                }
            }
        }

        // update current function context
        let mut fn_ctx = self.function_context.borrow_mut();
        fn_ctx.va_list_arg_name = Some(va_list_arg_name.clone());
        fn_ctx.va_list_decl_ids = Some(va_list_decl_ids);

        va_list_arg_name
    }
}

impl Translation<'_> {
    /// Lower a restricted native entry point while preserving variadic calls
    /// into it from both generated Rust and foreign C.
    pub(super) fn convert_native_variadic_definition(
        &self,
        ctx: ExprContext,
        span: Span,
        symbol: &str,
        rust_name: &str,
        decl: CDeclId,
        arguments: &[(CDeclId, String, CQualTypeId)],
        result: Option<CQualTypeId>,
        body: CStmtId,
        public: bool,
        inline: bool,
        attrs: &IndexSet<c_ast::Attribute>,
    ) -> TranslationResult<ConvertedDecl> {
        use crate::stable_varargs::{emit_shim, AbiType};

        if self.tcfg.modern_x86_va_list
            || !self.ast_context.target.starts_with("x86_64-")
            || !self.ast_context.target.contains("-linux")
            || self.ast_context.target.ends_with("x32")
            || !matches!(self.ast_context.va_list_kind, BuiltinVaListKind::X86_64ABIBuiltinVaList)
            || inline
            || attrs.iter().any(|a| matches!(a, c_ast::Attribute::Weak | c_ast::Attribute::Section(_) | c_ast::Attribute::Alias(_)))
        {
            return Err(TranslationError::generic(
                "stable variadic bridge requires an ordinary external definition on Linux x86-64 LP64",
            ));
        }
        let abi = |ty: CQualTypeId| match self.ast_context.resolve_type(ty.ctype).kind {
            CTypeKind::Void => Ok(AbiType::Void),
            // Clang's fixed-width typedefs have already been pulled back to
            // dedicated CTypeKinds. The Linux x86-64 LP64 ABI passes these as
            // the same sized and signed scalar values as the C spellings here.
            CTypeKind::Int | CTypeKind::Int32 => Ok(AbiType::Int),
            CTypeKind::UInt | CTypeKind::UInt32 => Ok(AbiType::UInt),
            CTypeKind::Long | CTypeKind::Int64 => Ok(AbiType::Long),
            CTypeKind::ULong | CTypeKind::UInt64 => Ok(AbiType::ULong),
            CTypeKind::LongLong => Ok(AbiType::LongLong),
            CTypeKind::ULongLong => Ok(AbiType::ULongLong),
            CTypeKind::Float => Ok(AbiType::Float),
            CTypeKind::Double => Ok(AbiType::Double),
            CTypeKind::Pointer(_) => Ok(AbiType::Ptr),
            ref kind => Err(format_err!(
                "unsupported signature type for stable variadic bridge: {kind:?}"
            ).into()),
        };
        let result_abi = abi(result.ok_or_else(|| TranslationError::generic(
            "stable variadic bridge does not yet support noreturn functions",
        ))?)?;
        let fixed: Vec<_> = arguments.iter().map(|(_, _, ty)| abi(*ty))
            .collect::<TranslationResult<_>>()?;
        // Each C translation unit can have its own static function with this
        // spelling. Put the shim and callback in a disjoint linker namespace.
        let wrapper = if public {
            symbol.to_owned()
        } else {
            format!("__c2rust_variadic_tu_{}_{symbol}", self.stable_shim_namespace)
        };
        let callback = format!("__c2rust_stable_variadic_body_{wrapper}");
        if self.ast_context.iter_decls().any(|(_, decl)| {
            matches!(&decl.kind, CDeclKind::Function { name, .. } if name == &callback)
        }) {
            return Err(TranslationError::generic("native variadic callback symbol already exists"));
        }
        let shim = emit_shim(&wrapper, &callback, result_abi, &fixed)
            .map_err(TranslationError::generic)?;
        let ConvertedDecl::Item(rust_body) = self.convert_function(
            ctx, span, decl, true, false, false, false, false, &callback, &callback,
            arguments, result, Some(body), attrs, true,
        )? else {
            return Err(TranslationError::generic("native variadic body did not produce an item"));
        };
        let ConvertedDecl::ForeignItem(mut decl) = self.convert_function(
            ctx, span, decl, public, false, false, true, true, rust_name, &wrapper,
            arguments, result, None, attrs, false,
        )? else {
            return Err(TranslationError::generic("native variadic wrapper lacks a declaration"));
        };
        if public {
            if let ForeignItem::Fn(decl) = &mut *decl {
                decl.vis = syn::parse_quote!(pub);
            }
        }
        let foreign: Item = syn::parse_quote!(extern "C" { #decl });
        self.stable_shims.borrow_mut().push(shim);
        Ok(ConvertedDecl::Items(vec![rust_body, Box::new(foreign)]))
    }
}

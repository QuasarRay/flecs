use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn abort() -> !;
    fn ecs_vec_init_w_dbg_info(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
        type_name: *const ::core::ffi::c_char,
    );
    fn ecs_vec_fini(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    );
    fn ecs_vec_clear(vec: *mut ecs_vec_t);
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_remove_last(vec: *mut ecs_vec_t);
    fn ecs_vec_set_count(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    );
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_vec_last(vec: *const ecs_vec_t, size: ecs_size_t) -> *mut ::core::ffi::c_void;
    fn flecs_stack_alloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_get_cursor(stack: *mut ecs_stack_t) -> *mut ecs_stack_cursor_t;
    fn ecs_strbuf_append(
        buffer: *mut ecs_strbuf_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendint(buffer: *mut ecs_strbuf_t, v: int64_t);
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    fn ecs_strbuf_reset(buffer: *mut ecs_strbuf_t);
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_type_info_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_type_info_dtor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_type_info_copy(
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_move_dtor(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsVariable: ecs_entity_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_ensure_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_modified_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    );
    fn ecs_set_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
        ptr: *const ::core::ffi::c_void,
    );
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_table(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_table_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn ecs_search(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
        component_out: *mut ecs_id_t,
    ) -> int32_t;
    fn ecs_log_(
        level: int32_t,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_abort_(
        error_code: int32_t,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    static mut FLECS_IDEcsScriptConstVarID_: ecs_entity_t;
    static mut FLECS_IDEcsScriptMutVarID_: ecs_entity_t;
    fn ecs_script_future_release(future: *mut ecs_script_future_t);
    fn ecs_script_vars_pop(vars: *mut ecs_script_vars_t) -> *mut ecs_script_vars_t;
    fn ecs_script_vars_declare(
        vars: *mut ecs_script_vars_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_var_t;
    fn ecs_script_vars_from_sp(
        vars: *const ecs_script_vars_t,
        sp: int32_t,
    ) -> *mut ecs_script_var_t;
    fn ecs_ptr_to_str(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        data: *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_char;
    static FLECS_IDecs_bool_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    fn ecs_meta_cursor(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ecs_meta_cursor_t;
    fn ecs_meta_next(cursor: *mut ecs_meta_cursor_t) -> ::core::ffi::c_int;
    fn ecs_meta_member(
        cursor: *mut ecs_meta_cursor_t,
        name: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ecs_meta_key(
        cursor: *mut ecs_meta_cursor_t,
        key: *const ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn ecs_meta_push(cursor: *mut ecs_meta_cursor_t) -> ::core::ffi::c_int;
    fn ecs_meta_pop(cursor: *mut ecs_meta_cursor_t) -> ::core::ffi::c_int;
    fn ecs_meta_set_value(
        cursor: *mut ecs_meta_cursor_t,
        value: *const ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_new(
        world: *mut ecs_world_t,
        type_0: ecs_entity_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_ptr_new_w_type_info(
        world: *mut ecs_world_t,
        ti: *const ecs_type_info_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_ptr_free_w_type_info(
        world: *mut ecs_world_t,
        ti: *const ecs_type_info_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_copy_w_type_info(
        world: *const ecs_world_t,
        ti: *const ecs_type_info_t,
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_copy(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    static mut FLECS_IDEcsScriptVisitorID_: ecs_entity_t;
    fn flecs_script_state_mark(
        state: *mut ecs_script_state_t,
        region: *const ecs_script_region_t,
        visit: int32_t,
    );
    fn flecs_expr_visit_error_(
        script: *const ecs_script_t,
        node: *const ::core::ffi::c_void,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_value_copy_to(
        world: *mut ecs_world_t,
        dst: *mut ecs_value_t,
        src: *const ecs_expr_value_t,
    ) -> ::core::ffi::c_int;
    fn flecs_value_binary(
        script: *const ecs_script_t,
        node: *const ecs_expr_node_t,
        left: *const ecs_value_t,
        right: *const ecs_value_t,
        out: *mut ecs_value_t,
        operator: ecs_token_kind_t,
    ) -> ::core::ffi::c_int;
    fn flecs_value_unary(
        script: *const ecs_script_t,
        expr: *const ecs_value_t,
        out: *mut ecs_value_t,
        operator: ecs_token_kind_t,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_format_value(
        script: *const ecs_script_t,
        node: *const ecs_expr_node_t,
        value: *const ecs_value_t,
        format: *const ecs_expr_format_t,
        width: int32_t,
        precision: int32_t,
        buf: *mut ecs_strbuf_t,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_storage_size(type_0: ecs_entity_t) -> ecs_size_t;
    fn flecs_expr_identifier_set(
        script: *const ecs_script_t,
        node: *const ecs_expr_identifier_t,
        entity: ecs_entity_t,
        out: *const ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_var_check(
        script: *const ecs_script_t,
        node: *const ecs_expr_variable_t,
        var: *const ecs_script_var_t,
    ) -> *const ecs_script_var_t;
    fn flecs_expr_element_get(
        script: *const ecs_script_t,
        node: *const ecs_expr_element_t,
        kind: ecs_type_kind_t,
        expr: *const ecs_value_t,
        index: *const ecs_value_t,
        out: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_component_get(
        script: *const ecs_script_t,
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_expr_element_t,
        entity: ecs_entity_t,
        component: ecs_entity_t,
    ) -> *const ::core::ffi::c_void;
    fn flecs_expr_has_eval(
        script: *const ecs_script_t,
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_expr_has_t,
        entity: ecs_entity_t,
    ) -> bool;
    fn flecs_expr_template_ref_value(
        script: *const ecs_script_t,
        node: *const ecs_expr_function_t,
        ref_0: *const ecs_script_template_ref_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_expr_range_eval(
        world: *mut ecs_world_t,
        type_0: ecs_entity_t,
        from: int32_t,
        to: int32_t,
        out: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_script_new(
        world: *mut ecs_world_t,
        script: *mut ecs_script_t,
    ) -> ecs_entity_t;
    fn flecs_expr_swizzle_set(
        cur: *mut ecs_meta_cursor_t,
        swizzle: *const ecs_expr_swizzle_t,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_script_runtime_get(world: *mut ecs_world_t) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_acquire_call(
        r: *mut ecs_script_runtime_t,
    ) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_release_call(
        r: *mut ecs_script_runtime_t,
        call: *mut ecs_script_runtime_t,
    );
    fn flecs_script_scope_add_ids(
        v: *mut ecs_script_eval_visitor_t,
        entity: ecs_entity_t,
        scope: *mut ecs_script_scope_t,
        ids: *const ecs_id_t,
        count: int32_t,
    );
    fn flecs_script_eval_entity_enter_w_name(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_entity_t,
        name: *const ecs_value_t,
        state: *mut flecs_script_entity_state_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_entity_leave(
        v: *mut ecs_script_eval_visitor_t,
        state: *mut flecs_script_entity_state_t,
    );
    fn flecs_script_eval_with_leave(
        v: *mut ecs_script_eval_visitor_t,
        state: *const flecs_script_with_state_t,
    );
    fn flecs_script_eval_pair_scope_leave(
        v: *mut ecs_script_eval_visitor_t,
        state: *const flecs_script_pair_scope_state_t,
    );
    fn flecs_script_eval_error_(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_node_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_script_get_type_info(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ::core::ffi::c_void,
        id: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn flecs_script_assign_value(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_assign_t,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_script_lookup_name(
        v: *mut ecs_script_eval_visitor_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn flecs_script_eval_id_resolve(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ::core::ffi::c_void,
        id: *const ecs_script_id_t,
        first_name: *const ::core::ffi::c_char,
        second_name: *const ::core::ffi::c_char,
        index: int32_t,
        out: *mut ecs_id_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_interface_id(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ::core::ffi::c_void,
        id: *const ecs_script_id_t,
        out: *mut ecs_id_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_tag_id(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_tag_t,
        id: ecs_id_t,
        resolved: bool,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_with_tag_id(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_tag_t,
        id: ecs_id_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_component_check(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_component_t,
        id: ecs_id_t,
        resolved: bool,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_partial_check(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_component_t,
        id: ecs_id_t,
        check_released: bool,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_component_visit(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_component_t,
        id: ecs_id_t,
        visitor: *const EcsScriptVisitor,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_component_add(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_component_t,
        id: ecs_id_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_value_to_bool(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ::core::ffi::c_void,
        value: *const ecs_value_t,
        out: *mut bool,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_visit_init(
        script: *const ecs_script_impl_t,
        v: *mut ecs_script_eval_visitor_t,
        desc: *const ecs_script_eval_desc_t,
    );
    fn flecs_script_eval_visit_fini(
        v: *mut ecs_script_eval_visitor_t,
        desc: *const ecs_script_eval_desc_t,
    );
    fn flecs_script_eval_cleanup(v: *mut ecs_script_eval_visitor_t, dirty: bool);
    fn flecs_script_eval_node(
        v: *mut ecs_script_visit_t,
        node: *mut ecs_script_node_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_symbol_entity(
        v: *const ecs_script_eval_visitor_t,
        slot: int32_t,
    ) -> ecs_entity_t;
    fn flecs_script_for_prepare(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_for_t,
        state: *mut flecs_script_for_state_t,
    );
    fn flecs_script_for_init(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_for_t,
        state: *mut flecs_script_for_state_t,
        collection: *const ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_for_next(state: *mut flecs_script_for_state_t) -> bool;
    fn flecs_script_with_append(
        v: *mut ecs_script_eval_visitor_t,
        ti: *const ecs_type_info_t,
    ) -> *mut ecs_value_t;
    fn flecs_script_get_src(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
    ) -> ecs_entity_t;
    fn flecs_script_track_component(
        v: *mut ecs_script_eval_visitor_t,
        component_slot: int32_t,
        component: ecs_id_t,
    );
    fn flecs_script_computed_store(
        v: *mut ecs_script_eval_visitor_t,
        slot: *mut ecs_script_computed_t,
        index: int32_t,
        ti: *const ecs_type_info_t,
        value: *const ::core::ffi::c_void,
    ) -> bool;
    fn flecs_script_eval_pair_elem(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ::core::ffi::c_void,
        name: *const *const ::core::ffi::c_char,
        str: *const ::core::ffi::c_char,
        eval: ecs_entity_t,
        symbol: int32_t,
        sp: int32_t,
        out: *mut ecs_entity_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_await_call(
        v: *mut ecs_script_eval_visitor_t,
        stmt: *const ecs_script_node_t,
        expr: *mut ecs_expr_node_t,
    ) -> *mut ecs_expr_function_t;
    fn flecs_script_await_launch(
        world: *mut ecs_world_t,
        async_0: *mut flecs_script_async_state_t,
        call: *const ecs_expr_function_t,
        argv: *mut ecs_value_t,
    );
    fn flecs_script_catch(
        v: *mut ecs_script_eval_visitor_t,
        state: *mut flecs_script_async_state_t,
        node: *const ecs_script_try_t,
    ) -> int32_t;
    fn flecs_script_await_poll(
        v: *mut ecs_script_eval_visitor_t,
        async_0: *mut flecs_script_async_state_t,
        stmt: *const ecs_script_node_t,
        ready: *mut *mut ecs_script_future_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_async_fini(state: *mut flecs_script_async_state_t);
    fn flecs_script_report_throw(
        v: *mut ecs_script_eval_visitor_t,
        state: *mut flecs_script_async_state_t,
    );
    fn flecs_script_user_function_bind(
        v: *mut ecs_script_eval_visitor_t,
        uf: *const ecs_script_user_function_t,
        argc: int32_t,
        argv: *const ecs_value_t,
        named: bool,
    );
    fn flecs_script_template_ref_set(
        world: *mut ecs_world_t,
        ref_0: *mut ecs_script_template_ref_t,
        type_0: ecs_entity_t,
        value: *mut ::core::ffi::c_void,
    );
    fn flecs_script_template_ref_apply(
        world: *mut ecs_world_t,
        ref_0: *const ecs_script_template_ref_t,
        ti: *const ecs_type_info_t,
        dst: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_script_ir_ensure(script: *mut ecs_script_impl_t) -> *mut ecs_script_ir_t;
    fn flecs_script_ir_entry(
        ir: *const ecs_script_ir_t,
        node: *const ::core::ffi::c_void,
    ) -> *const ecs_script_ir_entry_t;
    fn flecs_script_vars_push(
        parent: *mut ecs_script_vars_t,
        stack: *mut ecs_stack_t,
        allocator: *mut ecs_allocator_t,
    ) -> *mut ecs_script_vars_t;
    fn flecs_script_global_var_get(
        world: *const ecs_world_t,
        var: ecs_entity_t,
        component: *mut ecs_id_t,
    ) -> ecs_value_t;
    fn flecs_struct_is_derived_from(
        world: *const ecs_world_t,
        derived: ecs_entity_t,
        base: ecs_entity_t,
    ) -> bool;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type int8_t = __int8_t;
pub type int16_t = __int16_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type ecs_flags8_t = uint8_t;
pub type ecs_flags16_t = uint16_t;
pub type ecs_flags32_t = uint32_t;
pub type ecs_flags64_t = uint64_t;
pub type ecs_size_t = int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_allocator_t {
    pub chunks: ecs_block_allocator_t,
    pub sizes: ecs_sparse_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_sparse_t {
    pub dense: ecs_vec_t,
    pub pages: ecs_vec_t,
    pub size: ecs_size_t,
    pub count: int32_t,
    pub max_id: uint64_t,
    pub allocator: *mut ecs_allocator_t,
    pub page_allocator: *mut ecs_block_allocator_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_block_allocator_t {
    pub data_size: int32_t,
    pub chunk_size: int32_t,
    pub chunks_per_block: int32_t,
    pub block_size: int32_t,
    pub head: *mut ecs_block_allocator_chunk_header_t,
    pub block_head: *mut ecs_block_allocator_block_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_block_allocator_block_t {
    pub memory: *mut ::core::ffi::c_void,
    pub next: *mut ecs_block_allocator_block_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_block_allocator_chunk_header_t {
    pub next: *mut ecs_block_allocator_chunk_header_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_vec_t {
    pub array: *mut ::core::ffi::c_void,
    pub count: int32_t,
    pub size: int32_t,
}
pub type ecs_id_t = uint64_t;
pub type ecs_entity_t = ecs_id_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_type_t {
    pub array: *mut ecs_id_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_world_t {
    pub hdr: ecs_header_t,
    pub id_index_lo: *mut *mut ecs_component_record_t,
    pub id_index_hi: ecs_map_t,
    pub type_info: ecs_map_t,
    pub locked_components: ecs_map_t,
    pub locked_entities: ecs_map_t,
    pub cr_wildcard: *mut ecs_component_record_t,
    pub cr_wildcard_wildcard: *mut ecs_component_record_t,
    pub cr_any: *mut ecs_component_record_t,
    pub cr_isa_wildcard: *mut ecs_component_record_t,
    pub cr_childof_0: *mut ecs_component_record_t,
    pub cr_childof_wildcard: *mut ecs_component_record_t,
    pub cr_identifier_name: *mut ecs_component_record_t,
    pub cr_non_fragmenting_head: *mut ecs_component_record_t,
    pub cr_flag_count: int32_t,
    pub non_fragmenting_child_count: int32_t,
    pub has_dirty_state: bool,
    pub self_0: *mut ecs_world_t,
    pub observable: ecs_observable_t,
    pub event_id: int32_t,
    pub table_version: [uint32_t; 256],
    pub non_trivial_lookup: [ecs_flags8_t; 256],
    pub non_trivial_set: [ecs_flags8_t; 256],
    pub store: ecs_store_t,
    pub pipeline: ecs_entity_t,
    pub aliases: ecs_hashmap_t,
    pub symbols: ecs_hashmap_t,
    pub stages: *mut *mut ecs_stage_t,
    pub stage_count: int32_t,
    pub component_ids: ecs_vec_t,
    pub prefab_child_indices: ecs_map_t,
    pub on_commands: ecs_on_commands_action_t,
    pub on_commands_active: ecs_on_commands_action_t,
    pub on_commands_ctx: *mut ::core::ffi::c_void,
    pub on_commands_ctx_active: *mut ::core::ffi::c_void,
    pub worker_cond: ecs_os_cond_t,
    pub sync_cond: ecs_os_cond_t,
    pub sync_mutex: ecs_os_mutex_t,
    pub workers_running: int32_t,
    pub workers_waiting: int32_t,
    pub pq: *mut ecs_pipeline_state_t,
    pub workers_use_task_api: bool,
    pub exclusive_access: ecs_os_thread_id_t,
    pub exclusive_thread_name: *const ::core::ffi::c_char,
    pub world_start_time: ecs_time_t,
    pub frame_start_time: ecs_time_t,
    pub fps_sleep: ::core::ffi::c_float,
    pub info: ecs_world_info_t,
    pub flags: ecs_flags32_t,
    pub allocators: ecs_world_allocators_t,
    pub allocator: ecs_allocator_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub binding_ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub binding_ctx_free: ecs_ctx_free_t,
    pub fini_actions: ecs_vec_t,
}
pub type ecs_ctx_free_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_world_allocators_t {
    pub component_record: ecs_block_allocator_t,
    pub pair_record: ecs_block_allocator_t,
    pub sparse_chunk: ecs_block_allocator_t,
    pub tree_spawner: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_world_info_t {
    pub last_component_id: ecs_entity_t,
    pub delta_time_raw: ::core::ffi::c_float,
    pub delta_time: ::core::ffi::c_float,
    pub time_scale: ::core::ffi::c_float,
    pub target_fps: ::core::ffi::c_float,
    pub frame_time_total: ::core::ffi::c_float,
    pub system_time_total: ::core::ffi::c_float,
    pub emit_time_total: ::core::ffi::c_float,
    pub merge_time_total: ::core::ffi::c_float,
    pub rematch_time_total: ::core::ffi::c_float,
    pub world_time_total: ::core::ffi::c_double,
    pub world_time_total_raw: ::core::ffi::c_double,
    pub frame_count_total: int64_t,
    pub merge_count_total: int64_t,
    pub eval_comp_monitors_total: int64_t,
    pub rematch_count_total: int64_t,
    pub id_create_total: int64_t,
    pub id_delete_total: int64_t,
    pub table_create_total: int64_t,
    pub table_delete_total: int64_t,
    pub pipeline_build_count_total: int64_t,
    pub systems_ran_total: int64_t,
    pub observers_ran_total: int64_t,
    pub queries_ran_total: int64_t,
    pub tag_id_count: int32_t,
    pub component_id_count: int32_t,
    pub pair_id_count: int32_t,
    pub table_count: int32_t,
    pub creation_time: uint32_t,
    pub cmd: C2RustUnnamed,
    pub name_prefix: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub add_count: int64_t,
    pub remove_count: int64_t,
    pub delete_count: int64_t,
    pub clear_count: int64_t,
    pub set_count: int64_t,
    pub ensure_count: int64_t,
    pub modified_count: int64_t,
    pub discard_count: int64_t,
    pub event_count: int64_t,
    pub other_count: int64_t,
    pub batched_entity_count: int64_t,
    pub batched_command_count: int64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_time_t {
    pub sec: uint32_t,
    pub nanosec: uint32_t,
}
pub type ecs_os_thread_id_t = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_pipeline_state_t {
    pub query: *mut ecs_query_t,
    pub ops: ecs_vec_t,
    pub systems: ecs_vec_t,
    pub last_system: ecs_entity_t,
    pub match_count: int32_t,
    pub rebuild_count: int32_t,
    pub cur_op: *mut ecs_pipeline_op_t,
    pub cur_i: int32_t,
    pub ran_since_merge: int32_t,
    pub immediate: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_pipeline_op_t {
    pub offset: int32_t,
    pub count: int32_t,
    pub time_spent: ::core::ffi::c_double,
    pub commands_enqueued: int64_t,
    pub multi_threaded: bool,
    pub immediate: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_t {
    pub hdr: ecs_header_t,
    pub terms: *mut ecs_term_t,
    pub sizes: *mut int32_t,
    pub ids: *mut ecs_id_t,
    pub bloom_filter: uint64_t,
    pub flags: ecs_flags32_t,
    pub var_count: int8_t,
    pub term_count: int8_t,
    pub field_count: int8_t,
    pub fixed_fields: ecs_flags32_t,
    pub var_fields: ecs_flags32_t,
    pub static_id_fields: ecs_flags32_t,
    pub data_fields: ecs_flags32_t,
    pub write_fields: ecs_flags32_t,
    pub read_fields: ecs_flags32_t,
    pub row_fields: ecs_flags32_t,
    pub shared_readonly_fields: ecs_flags32_t,
    pub set_fields: ecs_flags32_t,
    pub cache_kind: ecs_query_cache_kind_t,
    pub vars: *mut *mut ::core::ffi::c_char,
    pub ctx: *mut ::core::ffi::c_void,
    pub binding_ctx: *mut ::core::ffi::c_void,
    pub entity: ecs_entity_t,
    pub stage: *mut ecs_world_t,
    pub world: *mut ecs_world_t,
    pub eval_count: int32_t,
}
pub type ecs_query_cache_kind_t = ::core::ffi::c_uint;
pub const EcsQueryCacheNone: ecs_query_cache_kind_t = 3;
pub const EcsQueryCacheAll: ecs_query_cache_kind_t = 2;
pub const EcsQueryCacheAuto: ecs_query_cache_kind_t = 1;
pub const EcsQueryCacheDefault: ecs_query_cache_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_term_t {
    pub id: ecs_id_t,
    pub src: ecs_term_ref_t,
    pub first: ecs_term_ref_t,
    pub second: ecs_term_ref_t,
    pub trav: ecs_entity_t,
    pub inout: int16_t,
    pub oper: int16_t,
    pub field_index: int8_t,
    pub flags_: ecs_flags16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_term_ref_t {
    pub id: ecs_entity_t,
    pub name: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_header_t {
    pub type_0: int32_t,
    pub refcount: int32_t,
    pub mixins: *mut ecs_mixins_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_mixins_t {
    pub type_name: *const ::core::ffi::c_char,
    pub elems: [ecs_size_t; 4],
}
pub type ecs_os_mutex_t = uintptr_t;
pub type ecs_os_cond_t = uintptr_t;
pub type ecs_on_commands_action_t = Option<
    unsafe extern "C" fn(
        *const ecs_stage_t,
        *const ecs_vec_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stage_t {
    pub hdr: ecs_header_t,
    pub id: int32_t,
    pub cmd: *mut ecs_commands_t,
    pub cmd_root: ecs_commands_t,
    pub ensure_add: *const ecs_stage_ensure_t,
    pub thread_ctx: *mut ecs_world_t,
    pub world: *mut ecs_world_t,
    pub thread: ecs_os_thread_t,
    pub post_frame_actions: ecs_vec_t,
    pub scope: ecs_entity_t,
    pub base: ecs_entity_t,
    pub lookup_path: *const ecs_entity_t,
    pub system: ecs_entity_t,
    pub allocators: ecs_stage_allocators_t,
    pub allocator: ecs_allocator_t,
    pub variables: ecs_vec_t,
    pub operations: ecs_vec_t,
    pub runtime: *mut ecs_script_runtime_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_runtime_t {
    pub parent: *mut ecs_script_runtime_t,
    pub allocator: *mut ecs_allocator_t,
    pub expr_stack: *mut ecs_expr_stack_t,
    pub stack: ecs_stack_t,
    pub using: ecs_vec_t,
    pub with: ecs_vec_t,
    pub annot: ecs_vec_t,
    pub pending_resolves: ecs_vec_t,
    pub ir_vms: ecs_vec_t,
    pub call_runtimes: ecs_vec_t,
    pub pending: ecs_vec_t,
    pub pending_marker: bool,
    pub pending_active: bool,
    pub async_tasks: ecs_vec_t,
    pub async_progressing: bool,
    pub current_tag: ecs_id_t,
    pub error_name: *mut ::core::ffi::c_char,
    pub include_depth: int32_t,
    pub include_nesting: int32_t,
    pub template_depth: int32_t,
    pub eval_depth: int32_t,
    pub resolving: bool,
    pub error: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stack_t {
    pub first: *mut ecs_stack_page_t,
    pub tail_page: *mut ecs_stack_page_t,
    pub tail_cursor: *mut ecs_stack_cursor_t,
    pub cursor_count: int32_t,
    pub oversized_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stack_cursor_t {
    pub prev: *mut ecs_stack_cursor_t,
    pub page: *mut ecs_stack_page_t,
    pub sp: int16_t,
    pub is_free: bool,
    pub owner: *mut ecs_stack_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stack_page_t {
    pub data: *mut ::core::ffi::c_void,
    pub next: *mut ecs_stack_page_t,
    pub sp: int16_t,
    pub id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_stack_t {
    pub values: [ecs_expr_value_t; 256],
    pub frames: [ecs_expr_stack_frame_t; 256],
    pub stack: ecs_stack_t,
    pub frame: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_stack_frame_t {
    pub page: *mut ecs_stack_page_t,
    pub page_sp: int32_t,
    pub sp: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_value_t {
    pub value: ecs_value_t,
    pub type_info: *const ecs_type_info_t,
    pub owned: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_type_info_t {
    pub size: ecs_size_t,
    pub alignment: ecs_size_t,
    pub hooks: ecs_type_hooks_t,
    pub component: ecs_entity_t,
    pub name: *const ::core::ffi::c_char,
    pub refcount: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_type_hooks_t {
    pub ctor: ecs_xtor_t,
    pub dtor: ecs_xtor_t,
    pub copy: ecs_copy_t,
    pub move_0: ecs_move_t,
    pub copy_ctor: ecs_copy_t,
    pub move_ctor: ecs_move_t,
    pub ctor_move_dtor: ecs_move_t,
    pub move_dtor: ecs_move_t,
    pub cmp: ecs_cmp_t,
    pub equals: ecs_equals_t,
    pub flags: ecs_flags32_t,
    pub on_add: ecs_iter_action_t,
    pub on_set: ecs_iter_action_t,
    pub on_remove: ecs_iter_action_t,
    pub on_replace: ecs_iter_action_t,
    pub on_validate: ecs_on_validate_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub binding_ctx: *mut ::core::ffi::c_void,
    pub lifecycle_ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub binding_ctx_free: ecs_ctx_free_t,
    pub lifecycle_ctx_free: ecs_ctx_free_t,
}
pub type ecs_on_validate_t = Option<
    unsafe extern "C" fn(
        *mut ecs_world_t,
        ecs_entity_t,
        *mut ::core::ffi::c_void,
    ) -> bool,
>;
pub type ecs_iter_action_t = Option<unsafe extern "C" fn(*mut ecs_iter_t) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_iter_t {
    pub stage: *mut ecs_world_t,
    pub world: *mut ecs_world_t,
    pub offset: int32_t,
    pub count: int32_t,
    pub entities: *const ecs_entity_t,
    pub ptrs: *mut *mut ::core::ffi::c_void,
    pub trs: *mut *const ecs_table_record_t,
    pub columns: *const int16_t,
    pub sizes: *const ecs_size_t,
    pub table: *mut ecs_table_t,
    pub other_table: *mut ecs_table_t,
    pub ids: *mut ecs_id_t,
    pub sources: *mut ecs_entity_t,
    pub constrained_vars: ecs_flags64_t,
    pub set_fields: ecs_flags32_t,
    pub ref_fields: ecs_flags32_t,
    pub row_fields: ecs_flags32_t,
    pub up_fields: ecs_flags32_t,
    pub system: ecs_entity_t,
    pub event: ecs_entity_t,
    pub event_id: ecs_id_t,
    pub event_cur: int32_t,
    pub field_count: int8_t,
    pub term_index: int8_t,
    pub query: *const ecs_query_t,
    pub param: *mut ::core::ffi::c_void,
    pub ctx: *mut ::core::ffi::c_void,
    pub binding_ctx: *mut ::core::ffi::c_void,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub delta_time: ::core::ffi::c_float,
    pub delta_system_time: ::core::ffi::c_float,
    pub frame_offset: int32_t,
    pub flags: ecs_flags32_t,
    pub interrupted_by: ecs_entity_t,
    pub priv_: ecs_iter_private_t,
    pub next: ecs_iter_next_action_t,
    pub callback: ecs_iter_action_t,
    pub fini: ecs_iter_fini_action_t,
    pub chain_it: *mut ecs_iter_t,
}
pub type ecs_iter_fini_action_t = Option<unsafe extern "C" fn(*mut ecs_iter_t) -> ()>;
pub type ecs_iter_next_action_t = Option<unsafe extern "C" fn(*mut ecs_iter_t) -> bool>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_iter_private_t {
    pub iter: C2RustUnnamed_0,
    pub entity_iter: *mut ::core::ffi::c_void,
    pub stack_cursor: *mut ecs_stack_cursor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub query: ecs_query_iter_t,
    pub page: ecs_page_iter_t,
    pub worker: ecs_worker_iter_t,
    pub each: ecs_each_iter_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_each_iter_t {
    pub it: ecs_table_cache_iter_t,
    pub ids: ecs_id_t,
    pub sources: ecs_entity_t,
    pub sizes: ecs_size_t,
    pub columns: int16_t,
    pub trs: *const ecs_table_record_t,
    pub cr: *mut ecs_component_record_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_component_record_t {
    pub cache: ecs_table_cache_t,
    pub id: ecs_id_t,
    pub flags: ecs_flags32_t,
    pub str_0: *mut ::core::ffi::c_char,
    pub type_info: *const ecs_type_info_t,
    pub sparse: *mut ::core::ffi::c_void,
    pub dont_fragment_with: ecs_type_t,
    pub pair: *mut ecs_pair_record_t,
    pub non_fragmenting: ecs_id_record_elem_t,
    pub refcount: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_id_record_elem_t {
    pub prev: *mut ecs_component_record_t,
    pub next: *mut ecs_component_record_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_pair_record_t {
    pub name_index: *mut ecs_hashmap_t,
    pub ordered_children: ecs_vec_t,
    pub non_fragmenting_child_count: int32_t,
    pub disabled_children: int32_t,
    pub prefab_children: int32_t,
    pub depth: int32_t,
    pub first: ecs_id_record_elem_t,
    pub second: ecs_id_record_elem_t,
    pub trav: ecs_id_record_elem_t,
    pub parent: *mut ecs_component_record_t,
    pub reachable: ecs_reachable_cache_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_reachable_cache_t {
    pub generation: int32_t,
    pub current: int32_t,
    pub ids: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_hashmap_t {
    pub hash: ecs_hash_value_action_t,
    pub compare: ecs_compare_action_t,
    pub key_size: ecs_size_t,
    pub value_size: ecs_size_t,
    pub value_offset: ecs_size_t,
    pub bucket_size: ecs_size_t,
    pub impl_0: ecs_map_t,
}
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct ecs_map_t {
    pub buckets: *mut ecs_bucket_t,
    pub bucket_count: int32_t,
    #[bitfield(name = "count", ty = "::core::ffi::c_uint", bits = "0..=25")]
    #[bitfield(name = "bucket_shift", ty = "::core::ffi::c_uint", bits = "26..=31")]
    pub count_bucket_shift: [u8; 4],
    pub allocator: *mut ecs_allocator_t,
    pub change_count: int32_t,
    pub last_iterated: ecs_map_key_t,
}
pub type ecs_map_key_t = ecs_map_data_t;
pub type ecs_map_data_t = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_bucket_t {
    pub first: *mut ecs_bucket_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_bucket_entry_t {
    pub key: ecs_map_key_t,
    pub value: ecs_map_val_t,
    pub next: *mut ecs_bucket_entry_t,
}
pub type ecs_map_val_t = ecs_map_data_t;
pub type ecs_compare_action_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_hash_value_action_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_cache_t {
    pub index: ecs_map_t,
    pub records: ecs_vec_t,
    pub queryable_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_record_t {
    pub hdr: ecs_table_cache_hdr_t,
    pub index: int16_t,
    pub count: int16_t,
    pub column: int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_cache_hdr_t {
    pub cr: *mut ecs_component_record_t,
    pub table: *mut ecs_table_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_t {
    pub id: uint64_t,
    pub flags: ecs_flags32_t,
    pub column_count: int16_t,
    pub version: uint16_t,
    pub bloom_filter: uint64_t,
    pub trait_flags: ecs_flags32_t,
    pub keep: int16_t,
    pub childof_index: int16_t,
    pub type_0: ecs_type_t,
    pub data: ecs_data_t,
    pub node: ecs_graph_node_t,
    pub component_map: *mut int16_t,
    pub dirty_state: *mut int32_t,
    pub column_map: *mut int16_t,
    pub _: *mut ecs_table__t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table__t {
    pub hash: uint64_t,
    pub lock: int32_t,
    pub traversable_count: int32_t,
    pub generation: uint16_t,
    pub record_count: int16_t,
    pub inherited_start: int16_t,
    pub bs_count: int16_t,
    pub bs_offset: int16_t,
    pub bs_columns: *mut ecs_bitset_t,
    pub records: *mut ecs_table_record_t,
    pub incoming: [ecs_vec_t; 2],
    pub parent: C2RustUnnamed_1,
    pub name_column: int16_t,
    pub doc_name_column: int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub world: *mut ecs_world_t,
    pub id: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_bitset_t {
    pub data: *mut uint64_t,
    pub count: int32_t,
    pub size: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_graph_node_t {
    pub add: ecs_graph_edges_t,
    pub remove: ecs_graph_edges_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_graph_edges_t {
    pub data: *mut ecs_graph_edge_t,
    pub count: int32_t,
    pub shift: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_graph_edge_t {
    pub id: ecs_id_t,
    pub to: *mut ecs_table_t,
    pub diff: *mut ecs_table_diff_t,
    pub flags: ecs_flags32_t,
    pub incoming: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_diff_t {
    pub added: ecs_type_t,
    pub removed: ecs_type_t,
    pub added_flags: ecs_flags32_t,
    pub removed_flags: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_data_t {
    pub entities: *mut ecs_entity_t,
    pub columns: *mut ecs_column_t,
    pub overrides: *mut ecs_table_overrides_t,
    pub count: int32_t,
    pub size: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_overrides_t {
    pub refs: *mut ecs_ref_t,
    pub count: int32_t,
    pub size: ecs_size_t,
    pub bases: [ecs_table_override_base_t; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_override_base_t {
    pub pair: *const ecs_pair_record_t,
    pub generation: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_ref_t {
    pub entity: ecs_entity_t,
    pub table_id: uint64_t,
    pub table_version_fast: uint32_t,
    pub table_version: uint16_t,
    pub ptr: *mut ::core::ffi::c_void,
    pub id: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_column_t {
    pub data: *mut ::core::ffi::c_void,
    pub ti: *mut ecs_type_info_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_cache_iter_t {
    pub elems: *const ecs_table_cache_elem_t,
    pub remaining: int32_t,
    pub cur: *const ecs_table_cache_elem_t,
    pub flags: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_cache_elem_t {
    pub table: *mut ecs_table_t,
    pub tr: *mut ecs_table_record_t,
    pub column: int16_t,
    pub index: int16_t,
    pub count: int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_worker_iter_t {
    pub index: int32_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_page_iter_t {
    pub offset: int32_t,
    pub limit: int32_t,
    pub remaining: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_iter_t {
    pub vars: *mut ecs_var_t,
    pub query_vars: *const ecs_query_var_t,
    pub ops: *const ecs_query_op_t,
    pub op_ctx: *mut ecs_query_op_ctx_t,
    pub written: *mut uint64_t,
    pub profile: *mut ecs_query_op_profile_t,
    pub op: int16_t,
    pub group: *mut ecs_query_cache_group_t,
    pub tables: *mut ecs_vec_t,
    pub all_tables: *mut ecs_vec_t,
    pub elem: *mut ecs_query_cache_match_t,
    pub cur: int32_t,
    pub all_cur: int32_t,
    pub iter_single_group: bool,
    pub trivial: ecs_query_trivial_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_trivial_ctx_t {
    pub it: ecs_table_cache_iter_t,
    pub tr: *const ecs_table_record_t,
    pub start_from: int32_t,
    pub first_to_eval: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_cache_match_t {
    pub base: ecs_query_triv_cache_match_t,
    pub _trs: *mut *const ecs_table_record_t,
    pub _offset: int32_t,
    pub _count: int32_t,
    pub _ids: *mut ecs_id_t,
    pub _sources: *mut ecs_entity_t,
    pub _up_fields: ecs_flags32_t,
    pub _monitor: *mut int32_t,
    pub wildcard_matches: *mut ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_triv_cache_match_t {
    pub table: *mut ecs_table_t,
    pub columns: *mut int16_t,
    pub set_fields: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_cache_group_t {
    pub tables: ecs_vec_t,
    pub info: ecs_query_group_info_t,
    pub next: *mut ecs_query_cache_group_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_group_info_t {
    pub id: uint64_t,
    pub match_count: int32_t,
    pub table_count: int32_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_op_profile_t {
    pub count: [int32_t; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_op_ctx_t {
    pub is: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub all: ecs_query_all_ctx_t,
    pub and_: ecs_query_and_ctx_t,
    pub xfrom: ecs_query_xfrom_ctx_t,
    pub up: ecs_query_up_ctx_t,
    pub trav: ecs_query_trav_ctx_t,
    pub ids: ecs_query_ids_ctx_t,
    pub eq: ecs_query_eq_ctx_t,
    pub each: ecs_query_each_ctx_t,
    pub setthis: ecs_query_setthis_ctx_t,
    pub ctrl: ecs_query_ctrl_ctx_t,
    pub trivial: ecs_query_trivial_ctx_t,
    pub sparse_trivial: ecs_query_sparse_trivial_ctx_t,
    pub membereq: ecs_query_membereq_ctx_t,
    pub toggle: ecs_query_toggle_ctx_t,
    pub sparse: ecs_query_sparse_ctx_t,
    pub tree: ecs_query_tree_ctx_t,
    pub tree_pre: ecs_query_tree_pre_ctx_t,
    pub tree_up: ecs_query_tree_up_ctx_t,
    pub tree_wildcard: ecs_query_tree_wildcard_ctx_t,
    pub optional: ecs_query_optional_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_optional_ctx_t {
    pub range: ecs_table_range_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_range_t {
    pub table: *mut ecs_table_t,
    pub offset: int32_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_tree_wildcard_ctx_t {
    pub cr: *mut ecs_component_record_t,
    pub it: ecs_table_cache_iter_t,
    pub entities: *mut ecs_entity_t,
    pub count: int32_t,
    pub cur: int32_t,
    pub state: ecs_query_tree_iter_state_t,
}
pub type ecs_query_tree_iter_state_t = ::core::ffi::c_uint;
pub const EcsQueryTreeIterEntities: ecs_query_tree_iter_state_t = 3;
pub const EcsQueryTreeIterTables: ecs_query_tree_iter_state_t = 2;
pub const EcsQueryTreeIterNext: ecs_query_tree_iter_state_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_tree_up_ctx_t {
    pub is: C2RustUnnamed_3,
    pub tgt: ecs_entity_t,
    pub range: ecs_table_range_t,
    pub cur: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub and_: ecs_query_table_iter_ctx_t,
    pub up_: ecs_query_up_ctx_t,
    pub tree_: ecs_query_tree_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_tree_ctx_t {
    pub and_: ecs_query_table_iter_ctx_t,
    pub cr: *mut ecs_component_record_t,
    pub tgt: ecs_entity_t,
    pub entities: *mut ecs_entity_t,
    pub parents: *const EcsParent,
    pub range: ecs_table_range_t,
    pub cur: int32_t,
    pub state: ecs_query_tree_iter_state_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsParent {
    pub value: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_table_iter_ctx_t {
    pub cr: *mut ecs_component_record_t,
    pub it: ecs_table_cache_iter_t,
    pub column: int16_t,
    pub remaining: int16_t,
    pub non_fragmenting: bool,
    pub prev_table: *mut ecs_table_t,
    pub prev_tr: *const ecs_table_record_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_up_ctx_t {
    pub is: C2RustUnnamed_4,
    pub impl_0: *mut ecs_query_up_impl_t,
    pub trav: ecs_entity_t,
    pub with: ecs_id_t,
    pub cr_with: *mut ecs_component_record_t,
    pub cr_trav: *mut ecs_component_record_t,
    pub parents: *const EcsParent,
    pub range: ecs_table_range_t,
    pub cur: int32_t,
    pub cur_count: int32_t,
    pub match_inherited: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_up_impl_t {
    pub table: *mut ecs_table_t,
    pub row: int32_t,
    pub end: int32_t,
    pub matched: ecs_id_t,
    pub entities: *mut ecs_entity_t,
    pub entities_cur: int32_t,
    pub entities_count: int32_t,
    pub down: *mut ecs_trav_down_t,
    pub cache_elem: int32_t,
    pub cache: ecs_trav_up_cache_t,
    pub last_down_table: *mut ecs_table_t,
    pub start_down_walk: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_trav_up_cache_t {
    pub src: ecs_map_t,
    pub down: ecs_trav_down_t,
    pub up: ecs_trav_up_t,
    pub with: ecs_id_t,
    pub dir: ecs_trav_direction_t,
}
pub type ecs_trav_direction_t = ::core::ffi::c_uint;
pub const EcsTravDown: ecs_trav_direction_t = 2;
pub const EcsTravUp: ecs_trav_direction_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_trav_up_t {
    pub src: ecs_entity_t,
    pub id: ecs_id_t,
    pub tr: *mut ecs_table_record_t,
    pub ready: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_trav_down_t {
    pub elems: ecs_vec_t,
    pub ready: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub and_: ecs_query_table_iter_ctx_t,
    pub sparse_: ecs_query_sparse_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_sparse_ctx_t {
    pub and_: ecs_query_table_iter_ctx_t,
    pub sparse: *mut ecs_sparse_t,
    pub range: ecs_table_range_t,
    pub id: ecs_id_t,
    pub cur: int32_t,
    pub self_0: bool,
    pub cr: *mut ecs_component_record_t,
    pub prev_range: ecs_table_range_t,
    pub prev_cur: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_tree_pre_ctx_t {
    pub is: C2RustUnnamed_5,
    pub state: ecs_query_tree_iter_state_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub and_: ecs_query_table_iter_ctx_t,
    pub up_: ecs_query_up_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_toggle_ctx_t {
    pub range: ecs_table_range_t,
    pub cur: int32_t,
    pub block_index: int32_t,
    pub block: ecs_flags64_t,
    pub prev_set_fields: ecs_flags32_t,
    pub optional_not: bool,
    pub has_bitset: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_membereq_ctx_t {
    pub each: ecs_query_each_ctx_t,
    pub data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_each_ctx_t {
    pub row: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_sparse_trivial_ctx_t {
    pub sparse: *mut *mut ecs_sparse_t,
    pub lead_sparse: *mut ecs_sparse_t,
    pub entities: *mut ecs_entity_t,
    pub cur: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_ctrl_ctx_t {
    pub op_index: ecs_query_lbl_t,
    pub field_id: ecs_id_t,
    pub is_set: bool,
}
pub type ecs_query_lbl_t = int16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_setthis_ctx_t {
    pub range: ecs_table_range_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_eq_ctx_t {
    pub range: ecs_table_range_t,
    pub index: int32_t,
    pub name_col: int16_t,
    pub redo: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_ids_ctx_t {
    pub cur: *mut ecs_component_record_t,
    pub components_it: ecs_components_iter_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_components_iter_t {
    pub lo: int32_t,
    pub hi: bool,
    pub map_it: ecs_map_iter_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_map_iter_t {
    pub map: *const ecs_map_t,
    pub bucket: *mut ecs_bucket_t,
    pub entry: *mut ecs_bucket_entry_t,
    pub res: *mut ecs_map_data_t,
    pub change_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_trav_ctx_t {
    pub and_: ecs_query_table_iter_ctx_t,
    pub index: int32_t,
    pub offset: int32_t,
    pub count: int32_t,
    pub cache: ecs_trav_cache_t,
    pub yield_reflexive: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_trav_cache_t {
    pub id: ecs_id_t,
    pub cr: *mut ecs_component_record_t,
    pub entities: ecs_vec_t,
    pub up: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_xfrom_ctx_t {
    pub and_: ecs_query_table_iter_ctx_t,
    pub type_id: ecs_entity_t,
    pub type_0: *mut ecs_type_t,
    pub first_id_index: int32_t,
    pub cur_id_index: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_and_ctx_t {
    pub cr: *mut ecs_component_record_t,
    pub it: ecs_table_cache_iter_t,
    pub column: int16_t,
    pub remaining: int16_t,
    pub non_fragmenting: bool,
    pub prev_table: *mut ecs_table_t,
    pub prev_tr: *const ecs_table_record_t,
    pub df_cr: *mut ecs_component_record_t,
    pub cur: int32_t,
    pub row: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_all_ctx_t {
    pub cur: int32_t,
    pub dummy_tr: ecs_table_record_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_op_t {
    pub kind: uint8_t,
    pub flags: ecs_flags8_t,
    pub field_index: int8_t,
    pub term_index: int8_t,
    pub prev: ecs_query_lbl_t,
    pub next: ecs_query_lbl_t,
    pub other: ecs_query_lbl_t,
    pub match_flags: ecs_flags16_t,
    pub src: ecs_query_ref_t,
    pub first: ecs_query_ref_t,
    pub second: ecs_query_ref_t,
    pub written: ecs_flags64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union ecs_query_ref_t {
    pub var: ecs_var_id_t,
    pub entity: ecs_entity_t,
}
pub type ecs_var_id_t = uint8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_var_t {
    pub kind: int8_t,
    pub anonymous: bool,
    pub id: ecs_var_id_t,
    pub table_id: ecs_var_id_t,
    pub base_id: ecs_var_id_t,
    pub name: *const ::core::ffi::c_char,
    pub lookup: *const ::core::ffi::c_char,
    pub label: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_var_t {
    pub range: ecs_table_range_t,
    pub entity: ecs_entity_t,
}
pub type ecs_equals_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        *const ecs_type_info_t,
    ) -> bool,
>;
pub type ecs_cmp_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        *const ecs_type_info_t,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_move_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
        int32_t,
        *const ecs_type_info_t,
    ) -> (),
>;
pub type ecs_copy_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        int32_t,
        *const ecs_type_info_t,
    ) -> (),
>;
pub type ecs_xtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, int32_t, *const ecs_type_info_t) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_value_t {
    pub type_0: ecs_entity_t,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stage_allocators_t {
    pub iter_stack: ecs_stack_t,
    pub cmd_entry_chunk: ecs_block_allocator_t,
    pub query_impl: ecs_block_allocator_t,
    pub query_cache: ecs_block_allocator_t,
}
pub type ecs_os_thread_t = uintptr_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stage_ensure_t {
    pub entity: ecs_entity_t,
    pub ids: ecs_type_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_commands_t {
    pub prev: *mut ecs_commands_t,
    pub next: *mut ecs_commands_t,
    pub queue: ecs_vec_t,
    pub stack: ecs_stack_t,
    pub entries: ecs_sparse_t,
    pub entity: ecs_entity_t,
    pub entry: ecs_cmd_entry_t,
    pub cursor: int32_t,
    pub has_remove: bool,
    pub second_entity: ecs_entity_t,
    pub second_entry: ecs_cmd_entry_t,
    pub last_entity: ecs_entity_t,
    pub last_entry: *mut ecs_cmd_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_entry_t {
    pub first: int32_t,
    pub last: int32_t,
    pub removed: ecs_id_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_store_t {
    pub entity_index: ecs_entity_index_t,
    pub tables: ecs_sparse_t,
    pub table_map: ecs_hashmap_t,
    pub root: ecs_table_t,
    pub records: ecs_vec_t,
    pub marked_ids: ecs_vec_t,
    pub deleted_components: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_entity_index_t {
    pub dense: ecs_vec_t,
    pub pages: ecs_vec_t,
    pub ranges: ecs_vec_t,
    pub active_range: *mut ecs_entity_range_t,
    pub alive_count: int32_t,
    pub max_id: uint32_t,
    pub allocator: *mut ecs_allocator_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_entity_range_t {
    pub min: uint32_t,
    pub max: uint32_t,
    pub cur: uint32_t,
    pub recycled: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_observable_t {
    pub on_add: ecs_event_record_t,
    pub on_remove: ecs_event_record_t,
    pub on_set: ecs_event_record_t,
    pub on_wildcard: ecs_event_record_t,
    pub on_table_create: ecs_event_record_t,
    pub on_table_delete: ecs_event_record_t,
    pub events: ecs_sparse_t,
    pub global_observers: ecs_vec_t,
    pub last_observer_id: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_event_record_t {
    pub any: *mut ecs_event_id_record_t,
    pub wildcard: *mut ecs_event_id_record_t,
    pub wildcard_pair: *mut ecs_event_id_record_t,
    pub event_ids: ecs_map_t,
    pub event_ids_filter: uint64_t,
    pub event: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_event_id_record_t {
    pub self_0: ecs_map_t,
    pub self_up: ecs_map_t,
    pub up: ecs_map_t,
    pub observer_count: int32_t,
    pub up_notify_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_strbuf_list_elem {
    pub count: int32_t,
    pub separator: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_strbuf_t {
    pub content: *mut ::core::ffi::c_char,
    pub length: ecs_size_t,
    pub size: ecs_size_t,
    pub list_stack: [ecs_strbuf_list_elem; 32],
    pub list_sp: int32_t,
    pub small_string: [::core::ffi::c_char; 512],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type ecs_os_dl_t = uintptr_t;
pub type ecs_os_proc_t = Option<unsafe extern "C" fn() -> ()>;
pub type ecs_os_api_init_t = Option<unsafe extern "C" fn() -> ()>;
pub type ecs_os_api_fini_t = Option<unsafe extern "C" fn() -> ()>;
pub type ecs_os_api_malloc_t = Option<
    unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void,
>;
pub type ecs_os_api_free_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type ecs_os_api_realloc_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        ecs_size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type ecs_os_api_calloc_t = Option<
    unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void,
>;
pub type ecs_os_api_strdup_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char,
>;
pub type ecs_os_thread_callback_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
>;
pub type ecs_os_api_thread_new_t = Option<
    unsafe extern "C" fn(
        ecs_os_thread_callback_t,
        *mut ::core::ffi::c_void,
    ) -> ecs_os_thread_t,
>;
pub type ecs_os_api_thread_join_t = Option<
    unsafe extern "C" fn(ecs_os_thread_t) -> *mut ::core::ffi::c_void,
>;
pub type ecs_os_api_thread_self_t = Option<unsafe extern "C" fn() -> ecs_os_thread_id_t>;
pub type ecs_os_api_ainc_t = Option<unsafe extern "C" fn(*mut int32_t) -> int32_t>;
pub type ecs_os_api_lainc_t = Option<unsafe extern "C" fn(*mut int64_t) -> int64_t>;
pub type ecs_os_api_mutex_new_t = Option<unsafe extern "C" fn() -> ecs_os_mutex_t>;
pub type ecs_os_api_mutex_lock_t = Option<unsafe extern "C" fn(ecs_os_mutex_t) -> ()>;
pub type ecs_os_api_mutex_free_t = Option<unsafe extern "C" fn(ecs_os_mutex_t) -> ()>;
pub type ecs_os_api_cond_new_t = Option<unsafe extern "C" fn() -> ecs_os_cond_t>;
pub type ecs_os_api_cond_free_t = Option<unsafe extern "C" fn(ecs_os_cond_t) -> ()>;
pub type ecs_os_api_cond_signal_t = Option<unsafe extern "C" fn(ecs_os_cond_t) -> ()>;
pub type ecs_os_api_cond_broadcast_t = Option<unsafe extern "C" fn(ecs_os_cond_t) -> ()>;
pub type ecs_os_api_cond_wait_t = Option<
    unsafe extern "C" fn(ecs_os_cond_t, ecs_os_mutex_t) -> (),
>;
pub type ecs_os_api_sleep_t = Option<unsafe extern "C" fn(int32_t, int32_t) -> ()>;
pub type ecs_os_api_get_time_t = Option<unsafe extern "C" fn(*mut ecs_time_t) -> ()>;
pub type ecs_os_api_now_t = Option<unsafe extern "C" fn() -> uint64_t>;
pub type ecs_os_api_log_t = Option<
    unsafe extern "C" fn(
        int32_t,
        *const ::core::ffi::c_char,
        int32_t,
        *const ::core::ffi::c_char,
    ) -> (),
>;
pub type ecs_os_api_abort_t = Option<unsafe extern "C" fn() -> ()>;
pub type ecs_os_api_dlopen_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> ecs_os_dl_t,
>;
pub type ecs_os_api_dlproc_t = Option<
    unsafe extern "C" fn(ecs_os_dl_t, *const ::core::ffi::c_char) -> ecs_os_proc_t,
>;
pub type ecs_os_api_dlclose_t = Option<unsafe extern "C" fn(ecs_os_dl_t) -> ()>;
pub type ecs_os_api_module_to_path_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char,
>;
pub type ecs_os_api_fopen_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> *mut FILE,
>;
pub type ecs_os_api_fclose_t = Option<unsafe extern "C" fn(*mut FILE) -> ()>;
pub type ecs_os_api_fread_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t,
>;
pub type ecs_os_api_fwrite_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t,
>;
pub type ecs_os_api_mkdir_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
>;
pub type ecs_os_api_remove_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
>;
pub type ecs_os_api_perf_trace_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        size_t,
        *const ::core::ffi::c_char,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_os_api_t {
    pub init_: ecs_os_api_init_t,
    pub fini_: ecs_os_api_fini_t,
    pub malloc_: ecs_os_api_malloc_t,
    pub realloc_: ecs_os_api_realloc_t,
    pub calloc_: ecs_os_api_calloc_t,
    pub free_: ecs_os_api_free_t,
    pub strdup_: ecs_os_api_strdup_t,
    pub thread_new_: ecs_os_api_thread_new_t,
    pub thread_join_: ecs_os_api_thread_join_t,
    pub thread_self_: ecs_os_api_thread_self_t,
    pub task_new_: ecs_os_api_thread_new_t,
    pub task_join_: ecs_os_api_thread_join_t,
    pub ainc_: ecs_os_api_ainc_t,
    pub adec_: ecs_os_api_ainc_t,
    pub lainc_: ecs_os_api_lainc_t,
    pub ladec_: ecs_os_api_lainc_t,
    pub mutex_new_: ecs_os_api_mutex_new_t,
    pub mutex_free_: ecs_os_api_mutex_free_t,
    pub mutex_lock_: ecs_os_api_mutex_lock_t,
    pub mutex_unlock_: ecs_os_api_mutex_lock_t,
    pub cond_new_: ecs_os_api_cond_new_t,
    pub cond_free_: ecs_os_api_cond_free_t,
    pub cond_signal_: ecs_os_api_cond_signal_t,
    pub cond_broadcast_: ecs_os_api_cond_broadcast_t,
    pub cond_wait_: ecs_os_api_cond_wait_t,
    pub sleep_: ecs_os_api_sleep_t,
    pub now_: ecs_os_api_now_t,
    pub get_time_: ecs_os_api_get_time_t,
    pub log_: ecs_os_api_log_t,
    pub abort_: ecs_os_api_abort_t,
    pub dlopen_: ecs_os_api_dlopen_t,
    pub dlproc_: ecs_os_api_dlproc_t,
    pub dlclose_: ecs_os_api_dlclose_t,
    pub module_to_dl_: ecs_os_api_module_to_path_t,
    pub module_to_etc_: ecs_os_api_module_to_path_t,
    pub fopen_: ecs_os_api_fopen_t,
    pub fclose_: ecs_os_api_fclose_t,
    pub fread_: ecs_os_api_fread_t,
    pub fwrite_: ecs_os_api_fwrite_t,
    pub mkdir_: ecs_os_api_mkdir_t,
    pub rmdir_: ecs_os_api_remove_t,
    pub remove_: ecs_os_api_remove_t,
    pub perf_trace_push_: ecs_os_api_perf_trace_t,
    pub perf_trace_pop_: ecs_os_api_perf_trace_t,
    pub log_level_: int32_t,
    pub log_indent_: int32_t,
    pub log_last_error_: int32_t,
    pub log_last_timestamp_: int64_t,
    pub flags_: ecs_flags32_t,
    pub log_out_: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_t {
    pub script: *mut ecs_script_impl_t,
    pub props: ecs_script_template_vars_t,
    pub muts: ecs_script_template_vars_t,
    pub node: *mut ecs_script_template_node_t,
    pub using_: ecs_vec_t,
    pub vars: *mut ecs_script_vars_t,
    pub capture_sp: ecs_vec_t,
    pub capture_input: ecs_vec_t,
    pub members: ecs_vec_t,
    pub type_info: *const ecs_type_info_t,
    pub annot: ecs_vec_t,
    pub refs: ecs_vec_t,
    pub async_input: uint64_t,
    pub symbol_offset: int32_t,
    pub symbol_count: int32_t,
    pub root_symbol: int32_t,
    pub input_count: int32_t,
    pub computed_count: int32_t,
    pub scope_count: int32_t,
    pub component_count: int32_t,
    pub for_count: int32_t,
    pub inherited_count: int32_t,
    pub inherited_mut_count: int32_t,
    pub base: ecs_entity_t,
    pub parent_type: ecs_entity_t,
    pub parent_sp: int32_t,
    pub refcount: int32_t,
    pub generation: int32_t,
    pub non_fragmenting_parent: bool,
    pub has_interface_members: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_vars_t {
    pub parent: *mut ecs_script_vars_t,
    pub sp: int32_t,
    pub var_index: ecs_hashmap_t,
    pub vars: ecs_vec_t,
    pub world: *const ecs_world_t,
    pub stack: *mut ecs_stack_t,
    pub cursor: *mut ecs_stack_cursor_t,
    pub allocator: *mut ecs_allocator_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_node_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub base: *const ::core::ffi::c_char,
    pub eval_base: ecs_entity_t,
    pub parent: *const ::core::ffi::c_char,
    pub eval_parent: ecs_entity_t,
    pub scope: *mut ecs_script_scope_t,
    pub symbol: int32_t,
    pub symbol_offset: int32_t,
    pub symbol_count: int32_t,
    pub root_symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_scope_t {
    pub node: ecs_script_node_t,
    pub stmts: ecs_vec_t,
    pub parent: *mut ecs_script_scope_t,
    pub alternative: *mut ecs_script_scope_t,
    pub open: *const ::core::ffi::c_char,
    pub scope_slot: int32_t,
    pub components: ecs_vec_t,
    pub set_components: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_node_t {
    pub kind: ecs_script_node_kind_t,
    pub alloc_size: ecs_size_t,
    pub pos: *const ::core::ffi::c_char,
    pub end: *const ::core::ffi::c_char,
    pub input: uint64_t,
    pub direct_input: uint64_t,
    pub internal: uint64_t,
    pub direct_internal: uint64_t,
    pub skip: bool,
    pub region: int32_t,
}
pub type ecs_script_node_kind_t = ::core::ffi::c_uint;
pub const EcsAstAssign: ecs_script_node_kind_t = 26;
pub const EcsAstWhile: ecs_script_node_kind_t = 25;
pub const EcsAstAsync: ecs_script_node_kind_t = 24;
pub const EcsAstContinue: ecs_script_node_kind_t = 23;
pub const EcsAstTry: ecs_script_node_kind_t = 22;
pub const EcsAstAwait: ecs_script_node_kind_t = 21;
pub const EcsAstFunction: ecs_script_node_kind_t = 20;
pub const EcsAstInclude: ecs_script_node_kind_t = 19;
pub const EcsAstFor: ecs_script_node_kind_t = 18;
pub const EcsAstIf: ecs_script_node_kind_t = 17;
pub const EcsAstPairScope: ecs_script_node_kind_t = 16;
pub const EcsAstEntity: ecs_script_node_kind_t = 15;
pub const EcsAstExportMut: ecs_script_node_kind_t = 14;
pub const EcsAstExportConst: ecs_script_node_kind_t = 13;
pub const EcsAstConst: ecs_script_node_kind_t = 12;
pub const EcsAstMut: ecs_script_node_kind_t = 11;
pub const EcsAstProp: ecs_script_node_kind_t = 10;
pub const EcsAstTemplate: ecs_script_node_kind_t = 9;
pub const EcsAstAnnotation: ecs_script_node_kind_t = 8;
pub const EcsAstModule: ecs_script_node_kind_t = 7;
pub const EcsAstUsing: ecs_script_node_kind_t = 6;
pub const EcsAstWith: ecs_script_node_kind_t = 5;
pub const EcsAstWithComponent: ecs_script_node_kind_t = 4;
pub const EcsAstWithTag: ecs_script_node_kind_t = 3;
pub const EcsAstComponent: ecs_script_node_kind_t = 2;
pub const EcsAstTag: ecs_script_node_kind_t = 1;
pub const EcsAstScope: ecs_script_node_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_vars_t {
    pub type_0: ecs_entity_t,
    pub defaults: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_impl_t {
    pub pub_0: ecs_script_t,
    pub entity: ecs_entity_t,
    pub allocator: ecs_allocator_t,
    pub root: *mut ecs_script_scope_t,
    pub expr: *mut ecs_expr_node_t,
    pub token_buffer: *mut ::core::ffi::c_char,
    pub token_remaining: *mut ::core::ffi::c_char,
    pub next_token: *const ::core::ffi::c_char,
    pub token_buffer_size: int32_t,
    pub refcount: int32_t,
    pub task_refcount: int32_t,
    pub async_tasks: ecs_vec_t,
    pub refs: ecs_vec_t,
    pub run_refs: ecs_vec_t,
    pub state: ecs_script_state_t,
    pub regions: ecs_vec_t,
    pub unresolved_refs: ecs_vec_t,
    pub unresolved_component_refs: ecs_vec_t,
    pub skip_unknown_warned: ecs_vec_t,
    pub ir: *mut ecs_script_ir_t,
    pub entity_index: ecs_map_t,
    pub entity_index_visit: int32_t,
    pub entity_index_valid: bool,
    pub line_index: ecs_vec_t,
    pub line_index_code: *const ::core::ffi::c_char,
    pub line_index_len: int32_t,
    pub input_count: int32_t,
    pub evaluating: bool,
    pub compiled: bool,
    pub skip_unknown: bool,
    pub ir_enabled: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_t {
    pub ops: ecs_vec_t,
    pub ids: ecs_vec_t,
    pub catches: ecs_vec_t,
    pub entries: ecs_vec_t,
    pub entry_index: ecs_map_t,
    pub root_entry: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_state_t {
    pub symbol_slots: ecs_vec_t,
    pub component_slots: ecs_vec_t,
    pub scope_slots: ecs_vec_t,
    pub for_slots: ecs_vec_t,
    pub computed: ecs_vec_t,
    pub visit: int32_t,
    pub initialized: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_node_t {
    pub kind: ecs_expr_node_kind_t,
    pub alloc_size: ecs_size_t,
    pub type_0: ecs_entity_t,
    pub type_info: *const ecs_type_info_t,
    pub pos: *const ::core::ffi::c_char,
    pub end: *const ::core::ffi::c_char,
}
pub type ecs_expr_node_kind_t = ::core::ffi::c_uint;
pub const EcsExprScript: ecs_expr_node_kind_t = 22;
pub const EcsExprNew: ecs_expr_node_kind_t = 21;
pub const EcsExprRange: ecs_expr_node_kind_t = 20;
pub const EcsExprMatch: ecs_expr_node_kind_t = 19;
pub const EcsExprCastNumber: ecs_expr_node_kind_t = 18;
pub const EcsExprCast: ecs_expr_node_kind_t = 17;
pub const EcsExprHas: ecs_expr_node_kind_t = 16;
pub const EcsExprComponent: ecs_expr_node_kind_t = 15;
pub const EcsExprElement: ecs_expr_node_kind_t = 14;
pub const EcsExprSwizzle: ecs_expr_node_kind_t = 13;
pub const EcsExprMember: ecs_expr_node_kind_t = 12;
pub const EcsExprTemplate: ecs_expr_node_kind_t = 11;
pub const EcsExprMethod: ecs_expr_node_kind_t = 10;
pub const EcsExprFunction: ecs_expr_node_kind_t = 9;
pub const EcsExprGlobalVariable: ecs_expr_node_kind_t = 8;
pub const EcsExprVariable: ecs_expr_node_kind_t = 7;
pub const EcsExprIdentifier: ecs_expr_node_kind_t = 6;
pub const EcsExprBinary: ecs_expr_node_kind_t = 5;
pub const EcsExprUnary: ecs_expr_node_kind_t = 4;
pub const EcsExprEmptyInitializer: ecs_expr_node_kind_t = 3;
pub const EcsExprInitializer: ecs_expr_node_kind_t = 2;
pub const EcsExprInterpolatedString: ecs_expr_node_kind_t = 1;
pub const EcsExprValue: ecs_expr_node_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_t {
    pub world: *mut ecs_world_t,
    pub name: *const ::core::ffi::c_char,
    pub code: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_ref_t {
    pub type_0: ecs_entity_t,
    pub value: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_var_t {
    pub name: *const ::core::ffi::c_char,
    pub value: ecs_value_t,
    pub type_info: *const ecs_type_info_t,
    pub sp: int32_t,
    pub is_const: bool,
    pub owned: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_function_ctx_t {
    pub world: *mut ecs_world_t,
    pub function: ecs_entity_t,
    pub entity: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
}
pub type ecs_function_callback_t = Option<
    unsafe extern "C" fn(
        *const ecs_function_ctx_t,
        int32_t,
        *const ecs_value_t,
        *mut ecs_value_t,
    ) -> (),
>;
pub type ecs_vector_function_callback_t = Option<
    unsafe extern "C" fn(
        *const ecs_function_ctx_t,
        int32_t,
        *const ecs_value_t,
        *mut ecs_value_t,
        int32_t,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_eval_desc_t {
    pub runtime: *mut ecs_script_runtime_t,
    pub skip_unknown: bool,
    pub ir: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_future_t {
    pub type_0: ecs_entity_t,
    pub value: ecs_value_t,
    pub error: *mut ::core::ffi::c_char,
    pub error_id: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub cancel: ecs_async_function_cancel_t,
    pub function_ctx: ecs_function_ctx_t,
    pub mutex: ecs_os_mutex_t,
    pub refs: int32_t,
    pub status: ecs_script_future_status_t,
}
pub type ecs_script_future_status_t = ::core::ffi::c_uint;
pub const EcsScriptFutureCancelled: ecs_script_future_status_t = 3;
pub const EcsScriptFutureRejected: ecs_script_future_status_t = 2;
pub const EcsScriptFutureResolved: ecs_script_future_status_t = 1;
pub const EcsScriptFuturePending: ecs_script_future_status_t = 0;
pub type ecs_async_function_cancel_t = Option<
    unsafe extern "C" fn(*const ecs_function_ctx_t, *mut ecs_script_future_t) -> (),
>;
pub type ecs_async_function_callback_t = Option<
    unsafe extern "C" fn(
        *const ecs_function_ctx_t,
        int32_t,
        *const ecs_value_t,
        *mut ecs_script_future_t,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptConstVar {
    pub value: ecs_value_t,
    pub type_info: *const ecs_type_info_t,
}
pub type ecs_type_kind_t = ::core::ffi::c_uint;
pub const EcsTypeKindLast: ecs_type_kind_t = 8;
pub const EcsValueType: ecs_type_kind_t = 8;
pub const EcsMapType: ecs_type_kind_t = 7;
pub const EcsOpaqueType: ecs_type_kind_t = 6;
pub const EcsVectorType: ecs_type_kind_t = 5;
pub const EcsArrayType: ecs_type_kind_t = 4;
pub const EcsStructType: ecs_type_kind_t = 3;
pub const EcsEnumType: ecs_type_kind_t = 2;
pub const EcsBitmaskType: ecs_type_kind_t = 1;
pub const EcsPrimitiveType: ecs_type_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_serializer_t {
    pub value: Option<
        unsafe extern "C" fn(
            *const ecs_serializer_t,
            ecs_entity_t,
            *const ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub member: Option<
        unsafe extern "C" fn(
            *const ecs_serializer_t,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub world: *const ecs_world_t,
    pub ctx: *mut ::core::ffi::c_void,
}
pub type ecs_meta_serialize_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_meta_serialize_member_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_meta_serialize_element_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
        size_t,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsOpaque {
    pub as_type: ecs_entity_t,
    pub serialize: ecs_meta_serialize_t,
    pub serialize_member: ecs_meta_serialize_member_t,
    pub serialize_element: ecs_meta_serialize_element_t,
    pub assign_bool: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> ()>,
    pub assign_char: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, ::core::ffi::c_char) -> (),
    >,
    pub assign_int: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, int64_t) -> (),
    >,
    pub assign_uint: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, uint64_t) -> (),
    >,
    pub assign_float: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, ::core::ffi::c_double) -> (),
    >,
    pub assign_string: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char) -> (),
    >,
    pub assign_entity: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut ecs_world_t,
            ecs_entity_t,
        ) -> (),
    >,
    pub assign_id: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ecs_world_t, ecs_id_t) -> (),
    >,
    pub assign_null: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub clear: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub ensure_element: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub ensure_member: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub count: Option<unsafe extern "C" fn(*const ::core::ffi::c_void) -> size_t>,
    pub resize: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> ()>,
}
pub type ecs_meta_op_kind_t = ::core::ffi::c_uint;
pub const EcsMetaTypeOpKindLast: ecs_meta_op_kind_t = 32;
pub const EcsOpId: ecs_meta_op_kind_t = 32;
pub const EcsOpEntity: ecs_meta_op_kind_t = 31;
pub const EcsOpString: ecs_meta_op_kind_t = 30;
pub const EcsOpIPtr: ecs_meta_op_kind_t = 29;
pub const EcsOpUPtr: ecs_meta_op_kind_t = 28;
pub const EcsOpF64: ecs_meta_op_kind_t = 27;
pub const EcsOpF32: ecs_meta_op_kind_t = 26;
pub const EcsOpI64: ecs_meta_op_kind_t = 25;
pub const EcsOpI32: ecs_meta_op_kind_t = 24;
pub const EcsOpI16: ecs_meta_op_kind_t = 23;
pub const EcsOpI8: ecs_meta_op_kind_t = 22;
pub const EcsOpU64: ecs_meta_op_kind_t = 21;
pub const EcsOpU32: ecs_meta_op_kind_t = 20;
pub const EcsOpU16: ecs_meta_op_kind_t = 19;
pub const EcsOpU8: ecs_meta_op_kind_t = 18;
pub const EcsOpByte: ecs_meta_op_kind_t = 17;
pub const EcsOpChar: ecs_meta_op_kind_t = 16;
pub const EcsOpBool: ecs_meta_op_kind_t = 15;
pub const EcsOpPrimitive: ecs_meta_op_kind_t = 14;
pub const EcsOpBitmask: ecs_meta_op_kind_t = 13;
pub const EcsOpEnum: ecs_meta_op_kind_t = 12;
pub const EcsOpOpaqueValue: ecs_meta_op_kind_t = 11;
pub const EcsOpScope: ecs_meta_op_kind_t = 10;
pub const EcsOpForward: ecs_meta_op_kind_t = 9;
pub const EcsOpOpaqueVector: ecs_meta_op_kind_t = 8;
pub const EcsOpOpaqueArray: ecs_meta_op_kind_t = 7;
pub const EcsOpOpaqueStruct: ecs_meta_op_kind_t = 6;
pub const EcsOpPop: ecs_meta_op_kind_t = 5;
pub const EcsOpPushValue: ecs_meta_op_kind_t = 4;
pub const EcsOpPushMap: ecs_meta_op_kind_t = 3;
pub const EcsOpPushVector: ecs_meta_op_kind_t = 2;
pub const EcsOpPushArray: ecs_meta_op_kind_t = 1;
pub const EcsOpPushStruct: ecs_meta_op_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_meta_op_t {
    pub kind: ecs_meta_op_kind_t,
    pub underlying_kind: ecs_meta_op_kind_t,
    pub offset: ecs_size_t,
    pub name: *const ::core::ffi::c_char,
    pub elem_size: ecs_size_t,
    pub op_count: int16_t,
    pub member_index: int16_t,
    pub type_0: ecs_entity_t,
    pub type_info: *const ecs_type_info_t,
    pub is: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub members: *mut ecs_hashmap_t,
    pub constants: *mut ecs_map_t,
    pub opaque: ecs_meta_serialize_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_meta_scope_t {
    pub type_0: ecs_entity_t,
    pub ops: *mut ecs_meta_op_t,
    pub ops_count: int16_t,
    pub ops_cur: int16_t,
    pub prev_depth: int16_t,
    pub ptr: *mut ::core::ffi::c_void,
    pub opaque: *const EcsOpaque,
    pub members: *mut ecs_hashmap_t,
    pub is_collection: bool,
    pub is_map: bool,
    pub is_value: bool,
    pub is_empty_scope: bool,
    pub is_moved_scope: bool,
    pub elem: int32_t,
    pub elem_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_meta_cursor_t {
    pub world: *const ecs_world_t,
    pub scope: [ecs_meta_scope_t; 32],
    pub depth: int16_t,
    pub valid: bool,
    pub is_primitive_scope: bool,
    pub lookup_action: Option<
        unsafe extern "C" fn(
            *mut ecs_world_t,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_void,
        ) -> ecs_entity_t,
    >,
    pub lookup_ctx: *mut ::core::ffi::c_void,
}
pub type ecs_token_kind_t = ::core::ffi::c_uint;
pub const EcsTokLast: ecs_token_kind_t = 166;
pub const EcsTokKeywordScript: ecs_token_kind_t = 165;
pub const EcsTokKeywordWhile: ecs_token_kind_t = 164;
pub const EcsTokKeywordAsync: ecs_token_kind_t = 163;
pub const EcsTokKeywordContinue: ecs_token_kind_t = 162;
pub const EcsTokKeywordCatch: ecs_token_kind_t = 161;
pub const EcsTokKeywordTry: ecs_token_kind_t = 160;
pub const EcsTokKeywordAwait: ecs_token_kind_t = 159;
pub const EcsTokKeywordFn: ecs_token_kind_t = 158;
pub const EcsTokKeywordInclude: ecs_token_kind_t = 157;
pub const EcsTokKeywordModule: ecs_token_kind_t = 156;
pub const EcsTokKeywordTemplate: ecs_token_kind_t = 155;
pub const EcsTokKeywordIn: ecs_token_kind_t = 154;
pub const EcsTokKeywordFor: ecs_token_kind_t = 153;
pub const EcsTokKeywordElse: ecs_token_kind_t = 152;
pub const EcsTokKeywordIf: ecs_token_kind_t = 151;
pub const EcsTokKeywordExport: ecs_token_kind_t = 150;
pub const EcsTokKeywordNew: ecs_token_kind_t = 149;
pub const EcsTokKeywordMatch: ecs_token_kind_t = 148;
pub const EcsTokKeywordConst: ecs_token_kind_t = 147;
pub const EcsTokKeywordMut: ecs_token_kind_t = 146;
pub const EcsTokKeywordProp: ecs_token_kind_t = 145;
pub const EcsTokKeywordUsing: ecs_token_kind_t = 144;
pub const EcsTokKeywordWith: ecs_token_kind_t = 143;
pub const EcsTokNumber: ecs_token_kind_t = 142;
pub const EcsTokString: ecs_token_kind_t = 141;
pub const EcsTokIdentifier: ecs_token_kind_t = 140;
pub const EcsTokArrow: ecs_token_kind_t = 139;
pub const EcsTokHasBracketOpen: ecs_token_kind_t = 138;
pub const EcsTokShiftRight: ecs_token_kind_t = 137;
pub const EcsTokShiftLeft: ecs_token_kind_t = 136;
pub const EcsTokRange: ecs_token_kind_t = 135;
pub const EcsTokMatch: ecs_token_kind_t = 134;
pub const EcsTokOr: ecs_token_kind_t = 133;
pub const EcsTokAnd: ecs_token_kind_t = 132;
pub const EcsTokLtEq: ecs_token_kind_t = 131;
pub const EcsTokGtEq: ecs_token_kind_t = 130;
pub const EcsTokNeq: ecs_token_kind_t = 129;
pub const EcsTokEq: ecs_token_kind_t = 128;
pub const EcsTokLt: ecs_token_kind_t = 60;
pub const EcsTokGt: ecs_token_kind_t = 62;
pub const EcsTokChar: ecs_token_kind_t = 39;
pub const EcsTokNewline: ecs_token_kind_t = 10;
pub const EcsTokAnnotation: ecs_token_kind_t = 64;
pub const EcsTokOptional: ecs_token_kind_t = 63;
pub const EcsTokNot: ecs_token_kind_t = 33;
pub const EcsTokBitwiseAnd: ecs_token_kind_t = 38;
pub const EcsTokBitwiseOr: ecs_token_kind_t = 124;
pub const EcsTokMod: ecs_token_kind_t = 37;
pub const EcsTokDiv: ecs_token_kind_t = 47;
pub const EcsTokMul: ecs_token_kind_t = 42;
pub const EcsTokSub: ecs_token_kind_t = 45;
pub const EcsTokAdd: ecs_token_kind_t = 43;
pub const EcsTokAssign: ecs_token_kind_t = 61;
pub const EcsTokColon: ecs_token_kind_t = 58;
pub const EcsTokSemiColon: ecs_token_kind_t = 59;
pub const EcsTokComma: ecs_token_kind_t = 44;
pub const EcsTokMember: ecs_token_kind_t = 46;
pub const EcsTokBracketClose: ecs_token_kind_t = 93;
pub const EcsTokBracketOpen: ecs_token_kind_t = 91;
pub const EcsTokParenClose: ecs_token_kind_t = 41;
pub const EcsTokParenOpen: ecs_token_kind_t = 40;
pub const EcsTokScopeClose: ecs_token_kind_t = 125;
pub const EcsTokScopeOpen: ecs_token_kind_t = 123;
pub const EcsTokUnknown: ecs_token_kind_t = 1;
pub const EcsTokEnd: ecs_token_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_entity_t {
    pub node: ecs_script_node_t,
    pub parent: *mut ecs_script_entity_t,
    pub kind: *const ::core::ffi::c_char,
    pub name: *const ::core::ffi::c_char,
    pub kind_w_expr: bool,
    pub non_fragmenting_parent: bool,
    pub tree_annot: bool,
    pub type_index: int32_t,
    pub base_count: int32_t,
    pub scope: *mut ecs_script_scope_t,
    pub name_expr: *mut ecs_expr_node_t,
    pub eval: ecs_entity_t,
    pub eval_kind: ecs_entity_t,
    pub kind_symbol: int32_t,
    pub kind_sp: int32_t,
    pub symbol: int32_t,
    pub is_type: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_visitor_ctx_t {
    pub world: *mut ecs_world_t,
    pub entity: ecs_entity_t,
    pub kind: ecs_entity_t,
    pub initializer: *mut ecs_expr_initializer_t,
    pub eval: *mut ecs_script_eval_visitor_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_eval_visitor_t {
    pub base: ecs_script_visit_t,
    pub world: *mut ecs_world_t,
    pub r: *mut ecs_script_runtime_t,
    pub template: *mut ecs_script_template_t,
    pub instance_template: *mut ecs_script_template_t,
    pub template_entity: ecs_entity_t,
    pub template_instance: ecs_entity_t,
    pub body_template: ecs_entity_t,
    pub script_entity: ecs_entity_t,
    pub script_tag: ecs_id_t,
    pub module: ecs_entity_t,
    pub parent: ecs_entity_t,
    pub entity: *mut flecs_script_entity_state_t,
    pub with_relationship: ecs_entity_t,
    pub with_relationship_sp: int32_t,
    pub is_with_scope: bool,
    pub vars: *mut ecs_script_vars_t,
    pub type_visitor: *mut ::core::ffi::c_void,
    pub input: uint64_t,
    pub internal: uint64_t,
    pub state: *mut ecs_script_state_t,
    pub run_refs: *mut ecs_vec_t,
    pub symbol_offset: int32_t,
    pub visit: int32_t,
    pub scope_slot: int32_t,
    pub for_slot: int32_t,
    pub force: bool,
    pub id_ref: *const ecs_script_template_ref_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_entity_state_t {
    pub node: *mut ecs_script_entity_t,
    pub eval: ecs_entity_t,
    pub eval_kind: ecs_entity_t,
    pub prev_entity: *mut flecs_script_entity_state_t,
    pub prev_template_entity: ecs_entity_t,
    pub prev_force: bool,
    pub prev_is_with_scope: bool,
    pub symbol: int32_t,
    pub for_slot: int32_t,
    pub created: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_visit_t {
    pub script: *mut ecs_script_impl_t,
    pub nodes: [*mut ecs_script_node_t; 132],
    pub prev: *mut ecs_script_node_t,
    pub next: *mut ecs_script_node_t,
    pub depth: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_initializer_t {
    pub node: ecs_expr_node_t,
    pub elements: ecs_vec_t,
    pub type_info: *const ecs_type_info_t,
    pub is_collection: bool,
    pub is_dynamic: bool,
    pub is_partial: bool,
}
pub type ecs_script_visitor_action_t = Option<
    unsafe extern "C" fn(*const ecs_script_visitor_ctx_t) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptVisitor {
    pub visit: ecs_script_visitor_action_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_region_t {
    pub scope_first: int32_t,
    pub scope_count: int32_t,
    pub for_first: int32_t,
    pub for_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_computed_t {
    pub ptr: *mut ::core::ffi::c_void,
    pub ti: *const ecs_type_info_t,
    pub valid: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_function_calldata_t {
    pub function: ecs_entity_t,
    pub is: C2RustUnnamed_7,
    pub vector_elem_count: int32_t,
    pub async_callback: ecs_async_function_callback_t,
    pub async_cancel: ecs_async_function_cancel_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub callback: ecs_function_callback_t,
    pub vector_callback: ecs_vector_function_callback_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_id_t {
    pub first: *const ::core::ffi::c_char,
    pub second: *const ::core::ffi::c_char,
    pub flag: ecs_id_t,
    pub eval: ecs_id_t,
    pub first_eval: ecs_entity_t,
    pub second_eval: ecs_entity_t,
    pub first_sp: int32_t,
    pub second_sp: int32_t,
    pub first_symbol: int32_t,
    pub second_symbol: int32_t,
    pub interface: ecs_entity_t,
    pub first_expr: *mut ecs_expr_node_t,
    pub second_expr: *mut ecs_expr_node_t,
    pub index_expr: *mut ecs_expr_node_t,
    pub index_sp: int32_t,
    pub dynamic: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_tag_t {
    pub node: ecs_script_node_t,
    pub id: ecs_script_id_t,
    pub component_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_component_t {
    pub node: ecs_script_node_t,
    pub id: ecs_script_id_t,
    pub expr: *mut ecs_expr_node_t,
    pub value_pos: *const ::core::ffi::c_char,
    pub value_end: *const ::core::ffi::c_char,
    pub component_slot: int32_t,
    pub is_collection: bool,
    pub is_partial: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_pair_scope_t {
    pub node: ecs_script_node_t,
    pub id: ecs_script_id_t,
    pub scope: *mut ecs_script_scope_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_annot_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub expr: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_var_node_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub type_0: *const ::core::ffi::c_char,
    pub type_is_template: bool,
    pub type_is_vector: bool,
    pub expr: *mut ecs_expr_node_t,
    pub eval_type: ecs_entity_t,
    pub eval_interface: ecs_entity_t,
    pub sp: int32_t,
    pub symbol: int32_t,
    pub computed: int32_t,
    pub base_member: int32_t,
    pub is_await: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_try_t {
    pub node: ecs_script_node_t,
    pub try_scope: *mut ecs_script_scope_t,
    pub catches: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_assign_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub expr: *mut ecs_expr_node_t,
    pub eval_type: ecs_entity_t,
    pub component: ecs_entity_t,
    pub global: ecs_entity_t,
    pub offset: int32_t,
    pub sp: int32_t,
    pub parent: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_for_t {
    pub node: ecs_script_node_t,
    pub loop_vars: [*const ::core::ffi::c_char; 3],
    pub loop_var_sp: [int32_t; 3],
    pub loop_var_count: int32_t,
    pub from: *mut ecs_expr_node_t,
    pub to: *mut ecs_expr_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub scope: *mut ecs_script_scope_t,
    pub for_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_function_node_t {
    pub node: ecs_script_node_t,
    pub return_type_node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub return_type: *const ::core::ffi::c_char,
    pub params: ecs_vec_t,
    pub body: *mut ecs_script_scope_t,
    pub return_expr: *mut ecs_expr_node_t,
    pub eval_return_type: ecs_entity_t,
    pub symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_format_t {
    pub pos: *const ::core::ffi::c_char,
    pub width: *mut ecs_expr_node_t,
    pub precision: *mut ecs_expr_node_t,
    pub fill: ::core::ffi::c_char,
    pub alignment: ::core::ffi::c_char,
    pub notation: ::core::ffi::c_char,
    pub sign: bool,
    pub leading_zero: bool,
    pub is_present: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_variable_t {
    pub node: ecs_expr_node_t,
    pub name: *const ::core::ffi::c_char,
    pub global: ecs_entity_t,
    pub global_component: ecs_id_t,
    pub sp: int32_t,
    pub owns_name: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_identifier_t {
    pub node: ecs_expr_node_t,
    pub value: *const ::core::ffi::c_char,
    pub expr: *mut ecs_expr_node_t,
    pub symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_unary_t {
    pub node: ecs_expr_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub operator: ecs_token_kind_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_binary_t {
    pub node: ecs_expr_node_t,
    pub left: *mut ecs_expr_node_t,
    pub right: *mut ecs_expr_node_t,
    pub operator: ecs_token_kind_t,
    pub vector_type: ecs_entity_t,
    pub vector_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_swizzle_t {
    pub node: ecs_expr_node_t,
    pub left: *mut ecs_expr_node_t,
    pub name: *const ::core::ffi::c_char,
    pub count: int32_t,
    pub elem_size: ecs_size_t,
    pub src: [uint16_t; 16],
    pub dst: [uint16_t; 16],
    pub expand: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_function_t {
    pub node: ecs_expr_node_t,
    pub left: *mut ecs_expr_node_t,
    pub args: *mut ecs_expr_initializer_t,
    pub function_name: *const ::core::ffi::c_char,
    pub calldata: ecs_function_calldata_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_element_t {
    pub node: ecs_expr_node_t,
    pub left: *mut ecs_expr_node_t,
    pub index: *mut ecs_expr_node_t,
    pub dyn_input: uint64_t,
    pub elem_size: ecs_size_t,
    pub elem_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_has_t {
    pub node: ecs_expr_node_t,
    pub left: *mut ecs_expr_node_t,
    pub first: *mut ecs_expr_node_t,
    pub second: *mut ecs_expr_node_t,
    pub id: ecs_id_t,
    pub dyn_input: uint64_t,
}
pub type flecs_expr_cast_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_cast_t {
    pub node: ecs_expr_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub cast: flecs_expr_cast_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_match_element_t {
    pub compare: *mut ecs_expr_node_t,
    pub expr: *mut ecs_expr_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_match_t {
    pub node: ecs_expr_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub elements: ecs_vec_t,
    pub any: ecs_expr_match_element_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_range_t {
    pub node: ecs_expr_node_t,
    pub from: *mut ecs_expr_node_t,
    pub to: *mut ecs_expr_node_t,
}
pub type flecs_expr_num_class_t = ::core::ffi::c_uint;
pub const EcsExprNumChar: flecs_expr_num_class_t = 4;
pub const EcsExprNumFloat: flecs_expr_num_class_t = 3;
pub const EcsExprNumUnsigned: flecs_expr_num_class_t = 2;
pub const EcsExprNumSigned: flecs_expr_num_class_t = 1;
pub const EcsExprNumNone: flecs_expr_num_class_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_with_value_t {
    pub value: ecs_value_t,
    pub ti: *const ecs_type_info_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_scope_state_t {
    pub parent: ecs_entity_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_with_state_t {
    pub cursor: *mut ecs_stack_cursor_t,
    pub with_count: int32_t,
    pub force: bool,
    pub is_with_scope: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_pair_scope_state_t {
    pub with_relationship: ecs_entity_t,
    pub second: ecs_entity_t,
    pub with_relationship_sp: int32_t,
    pub force: bool,
}
pub type flecs_script_for_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptForMap: flecs_script_for_kind_t = 3;
pub const FlecsScriptForVector: flecs_script_for_kind_t = 2;
pub const FlecsScriptForArray: flecs_script_for_kind_t = 1;
pub const FlecsScriptForRange: flecs_script_for_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_for_state_t {
    pub kind: flecs_script_for_kind_t,
    pub vars: *mut ecs_script_vars_t,
    pub var_base: int32_t,
    pub elem_var: int32_t,
    pub key_var: int32_t,
    pub index_var: int32_t,
    pub var_types: [ecs_entity_t; 3],
    pub index: int32_t,
    pub from: int32_t,
    pub count: int32_t,
    pub elem_size: ecs_size_t,
    pub key_size: ecs_size_t,
    pub elems: *mut ::core::ffi::c_void,
    pub collection: ecs_value_t,
    pub map_it: ecs_map_iter_t,
    pub for_slot: int32_t,
    pub force: bool,
}
pub type flecs_script_run_status_t = ::core::ffi::c_uint;
pub const FlecsScriptRunSuspended: flecs_script_run_status_t = 2;
pub const FlecsScriptRunError: flecs_script_run_status_t = 1;
pub const FlecsScriptRunDone: flecs_script_run_status_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_async_state_t {
    pub future: *mut ecs_script_future_t,
    pub entity: ecs_entity_t,
    pub thrown: *mut ecs_script_future_t,
    pub throw_node: *const ecs_script_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_user_function_t {
    pub script: *mut ecs_script_t,
    pub node: *mut ecs_script_function_node_t,
    pub refs: ecs_vec_t,
    pub using: ecs_vec_t,
}
pub type ecs_script_ir_op_kind_t = ::core::ffi::c_uint;
pub const EcsIrOpKindLast: ecs_script_ir_op_kind_t = 95;
pub const EcsIrReturn: ecs_script_ir_op_kind_t = 94;
pub const EcsIrToBool: ecs_script_ir_op_kind_t = 93;
pub const EcsIrTemplateRefValue: ecs_script_ir_op_kind_t = 92;
pub const EcsIrTemplateRef: ecs_script_ir_op_kind_t = 91;
pub const EcsIrScript: ecs_script_ir_op_kind_t = 90;
pub const EcsIrNew: ecs_script_ir_op_kind_t = 89;
pub const EcsIrRange: ecs_script_ir_op_kind_t = 88;
pub const EcsIrMatchFail: ecs_script_ir_op_kind_t = 87;
pub const EcsIrMatchCmp: ecs_script_ir_op_kind_t = 86;
pub const EcsIrStrEnd: ecs_script_ir_op_kind_t = 85;
pub const EcsIrStrFormat: ecs_script_ir_op_kind_t = 84;
pub const EcsIrStrCast: ecs_script_ir_op_kind_t = 83;
pub const EcsIrStrValue: ecs_script_ir_op_kind_t = 82;
pub const EcsIrStrFrag: ecs_script_ir_op_kind_t = 81;
pub const EcsIrStrBegin: ecs_script_ir_op_kind_t = 80;
pub const EcsIrDynEnd: ecs_script_ir_op_kind_t = 79;
pub const EcsIrDynSwizzle: ecs_script_ir_op_kind_t = 78;
pub const EcsIrDynSet: ecs_script_ir_op_kind_t = 77;
pub const EcsIrDynKey: ecs_script_ir_op_kind_t = 76;
pub const EcsIrDynMember: ecs_script_ir_op_kind_t = 75;
pub const EcsIrDynNext: ecs_script_ir_op_kind_t = 74;
pub const EcsIrDynPop: ecs_script_ir_op_kind_t = 73;
pub const EcsIrDynPush: ecs_script_ir_op_kind_t = 72;
pub const EcsIrDynBegin: ecs_script_ir_op_kind_t = 71;
pub const EcsIrInitSwizzle: ecs_script_ir_op_kind_t = 70;
pub const EcsIrInitAssign: ecs_script_ir_op_kind_t = 69;
pub const EcsIrInitConst: ecs_script_ir_op_kind_t = 68;
pub const EcsIrInitAlloc: ecs_script_ir_op_kind_t = 67;
pub const EcsIrCall: ecs_script_ir_op_kind_t = 66;
pub const EcsIrCastNumber: ecs_script_ir_op_kind_t = 65;
pub const EcsIrCast: ecs_script_ir_op_kind_t = 64;
pub const EcsIrJumpIfTrue: ecs_script_ir_op_kind_t = 63;
pub const EcsIrJumpIfFalse: ecs_script_ir_op_kind_t = 62;
pub const EcsIrBinaryF64: ecs_script_ir_op_kind_t = 61;
pub const EcsIrBinaryF32: ecs_script_ir_op_kind_t = 60;
pub const EcsIrBinaryU64: ecs_script_ir_op_kind_t = 59;
pub const EcsIrBinaryU32: ecs_script_ir_op_kind_t = 58;
pub const EcsIrBinaryU16: ecs_script_ir_op_kind_t = 57;
pub const EcsIrBinaryU8: ecs_script_ir_op_kind_t = 56;
pub const EcsIrBinaryI64: ecs_script_ir_op_kind_t = 55;
pub const EcsIrBinaryI32: ecs_script_ir_op_kind_t = 54;
pub const EcsIrBinaryI16: ecs_script_ir_op_kind_t = 53;
pub const EcsIrBinaryI8: ecs_script_ir_op_kind_t = 52;
pub const EcsIrBinary: ecs_script_ir_op_kind_t = 51;
pub const EcsIrUnary: ecs_script_ir_op_kind_t = 50;
pub const EcsIrHas: ecs_script_ir_op_kind_t = 49;
pub const EcsIrComponentGet: ecs_script_ir_op_kind_t = 48;
pub const EcsIrElement: ecs_script_ir_op_kind_t = 47;
pub const EcsIrSwizzle: ecs_script_ir_op_kind_t = 46;
pub const EcsIrMember: ecs_script_ir_op_kind_t = 45;
pub const EcsIrLookup: ecs_script_ir_op_kind_t = 44;
pub const EcsIrLoadSymbol: ecs_script_ir_op_kind_t = 43;
pub const EcsIrLoadGlobal: ecs_script_ir_op_kind_t = 42;
pub const EcsIrLoadVar: ecs_script_ir_op_kind_t = 41;
pub const EcsIrLoadConst: ecs_script_ir_op_kind_t = 40;
pub const EcsIrExprEnd: ecs_script_ir_op_kind_t = 39;
pub const EcsIrExprBegin: ecs_script_ir_op_kind_t = 38;
pub const EcsIrConstCached: ecs_script_ir_op_kind_t = 37;
pub const EcsIrConstEnd: ecs_script_ir_op_kind_t = 36;
pub const EcsIrAssign: ecs_script_ir_op_kind_t = 35;
pub const EcsIrAsync: ecs_script_ir_op_kind_t = 34;
pub const EcsIrMutCheck: ecs_script_ir_op_kind_t = 33;
pub const EcsIrTemplate: ecs_script_ir_op_kind_t = 32;
pub const EcsIrAnnot: ecs_script_ir_op_kind_t = 31;
pub const EcsIrModule: ecs_script_ir_op_kind_t = 30;
pub const EcsIrUsing: ecs_script_ir_op_kind_t = 29;
pub const EcsIrComponentVisitor: ecs_script_ir_op_kind_t = 28;
pub const EcsIrComponentEnd: ecs_script_ir_op_kind_t = 27;
pub const EcsIrComponentBegin: ecs_script_ir_op_kind_t = 26;
pub const EcsIrTag: ecs_script_ir_op_kind_t = 25;
pub const EcsIrAwaitPoll: ecs_script_ir_op_kind_t = 24;
pub const EcsIrAwaitLaunch: ecs_script_ir_op_kind_t = 23;
pub const EcsIrAwaitStart: ecs_script_ir_op_kind_t = 22;
pub const EcsIrTryEnter: ecs_script_ir_op_kind_t = 21;
pub const EcsIrWhileNext: ecs_script_ir_op_kind_t = 20;
pub const EcsIrWhileEnter: ecs_script_ir_op_kind_t = 19;
pub const EcsIrContinue: ecs_script_ir_op_kind_t = 18;
pub const EcsIrForNext: ecs_script_ir_op_kind_t = 17;
pub const EcsIrForEnter: ecs_script_ir_op_kind_t = 16;
pub const EcsIrIfEnter: ecs_script_ir_op_kind_t = 15;
pub const EcsIrPairScopeEnter: ecs_script_ir_op_kind_t = 14;
pub const EcsIrWithComponentEnd: ecs_script_ir_op_kind_t = 13;
pub const EcsIrWithComponentBegin: ecs_script_ir_op_kind_t = 12;
pub const EcsIrWithTag: ecs_script_ir_op_kind_t = 11;
pub const EcsIrWithBody: ecs_script_ir_op_kind_t = 10;
pub const EcsIrWithEnter: ecs_script_ir_op_kind_t = 9;
pub const EcsIrEntityEnter: ecs_script_ir_op_kind_t = 8;
pub const EcsIrScopeEnter: ecs_script_ir_op_kind_t = 7;
pub const EcsIrAnnotClear: ecs_script_ir_op_kind_t = 6;
pub const EcsIrMark: ecs_script_ir_op_kind_t = 5;
pub const EcsIrStmtBlock: ecs_script_ir_op_kind_t = 4;
pub const EcsIrStmt: ecs_script_ir_op_kind_t = 3;
pub const EcsIrJump: ecs_script_ir_op_kind_t = 2;
pub const EcsIrLeave: ecs_script_ir_op_kind_t = 1;
pub const EcsIrEnd: ecs_script_ir_op_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_op_t {
    pub kind: uint16_t,
    pub flags: uint16_t,
    pub a: int32_t,
    pub b: int32_t,
    pub c: int32_t,
    pub imm: C2RustUnnamed_8,
    pub node: *const ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub i64_0: int64_t,
    pub u64_0: uint64_t,
    pub f64_0: ::core::ffi::c_double,
    pub id: ecs_id_t,
    pub entity: ecs_entity_t,
    pub ptr: *mut ::core::ffi::c_void,
    pub str_0: *const ::core::ffi::c_char,
    pub cast: flecs_expr_cast_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_id_t {
    pub id: *const ecs_script_id_t,
    pub eval: ecs_id_t,
    pub flag: ecs_id_t,
    pub first_eval: ecs_entity_t,
    pub second_eval: ecs_entity_t,
    pub first: *const ::core::ffi::c_char,
    pub second: *const ::core::ffi::c_char,
    pub ti: *const ecs_type_info_t,
    pub first_symbol: int32_t,
    pub second_symbol: int32_t,
    pub first_sp: int32_t,
    pub second_sp: int32_t,
    pub first_reg: int32_t,
    pub second_reg: int32_t,
    pub index_reg: int32_t,
    pub component_slot: int32_t,
    pub cache_id: ecs_id_t,
    pub cache_ti: *const ecs_type_info_t,
    pub cache_visitor: bool,
    pub resolved: bool,
    pub dynamic: bool,
    pub has_second: bool,
    pub needs_set: bool,
    pub visitor: bool,
}
pub type ecs_script_ir_entry_kind_t = ::core::ffi::c_uint;
pub const EcsIrEntryAsync: ecs_script_ir_entry_kind_t = 4;
pub const EcsIrEntryFunction: ecs_script_ir_entry_kind_t = 3;
pub const EcsIrEntryEntity: ecs_script_ir_entry_kind_t = 2;
pub const EcsIrEntryTemplate: ecs_script_ir_entry_kind_t = 1;
pub const EcsIrEntryRoot: ecs_script_ir_entry_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_entry_t {
    pub node: *const ::core::ffi::c_void,
    pub kind: ecs_script_ir_entry_kind_t,
    pub pc: int32_t,
    pub reg_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_reg_t {
    pub value: ecs_value_t,
    pub ti: *const ecs_type_info_t,
    pub storage: *mut ::core::ffi::c_void,
    pub owned: bool,
}
pub type ecs_script_ir_frame_kind_t = ::core::ffi::c_uint;
pub const EcsIrFrameExpr: ecs_script_ir_frame_kind_t = 9;
pub const EcsIrFrameWhile: ecs_script_ir_frame_kind_t = 8;
pub const EcsIrFrameTry: ecs_script_ir_frame_kind_t = 7;
pub const EcsIrFrameFor: ecs_script_ir_frame_kind_t = 6;
pub const EcsIrFrameIf: ecs_script_ir_frame_kind_t = 5;
pub const EcsIrFramePairScope: ecs_script_ir_frame_kind_t = 4;
pub const EcsIrFrameWith: ecs_script_ir_frame_kind_t = 3;
pub const EcsIrFrameEntity: ecs_script_ir_frame_kind_t = 2;
pub const EcsIrFrameScope: ecs_script_ir_frame_kind_t = 1;
pub const EcsIrFrameBlock: ecs_script_ir_frame_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_frame_t {
    pub kind: int16_t,
    pub state: int16_t,
    pub pc: int32_t,
    pub u: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_9 {
    pub scope: C2RustUnnamed_14,
    pub entity: flecs_script_entity_state_t,
    pub with: flecs_script_with_state_t,
    pub pair_scope: flecs_script_pair_scope_state_t,
    pub if_: C2RustUnnamed_13,
    pub for_: C2RustUnnamed_12,
    pub expr: C2RustUnnamed_11,
    pub block: C2RustUnnamed_10,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub reg_base: int32_t,
    pub entry: int32_t,
    pub vars: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
    pub scratch_top: int32_t,
    pub owned_count: int32_t,
    pub heap_count: int32_t,
    pub strbuf_count: int32_t,
    pub cursor_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_12 {
    pub state: flecs_script_for_state_t,
    pub vscratch_top: int32_t,
    pub vheap_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_13 {
    pub force: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub state: flecs_script_scope_state_t,
    pub var_count: int32_t,
    pub vscratch_top: int32_t,
    pub vheap_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_arena_t {
    pub data: *mut ::core::ffi::c_char,
    pub size: int32_t,
    pub top: int32_t,
    pub heap: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_vm_t {
    pub v: ecs_script_eval_visitor_t,
    pub ir: *const ecs_script_ir_t,
    pub ops: *const ecs_script_ir_op_t,
    pub pc: int32_t,
    pub entry: int32_t,
    pub reg_base: int32_t,
    pub regs: *mut ecs_script_ir_reg_t,
    pub reg_count: int32_t,
    pub scratch: ecs_script_ir_arena_t,
    pub vscratch: ecs_script_ir_arena_t,
    pub owned: ecs_vec_t,
    pub frames: [*mut ecs_script_ir_frame_t; 25],
    pub frame_count: int32_t,
    pub strbufs: ecs_vec_t,
    pub cursors: ecs_vec_t,
    pub pending_marks: ecs_vec_t,
    pub last_entity: ecs_entity_t,
    pub result: *mut ecs_value_t,
    pub cond: bool,
    pub dirty: bool,
    pub can_suspend: bool,
    pub async_0: flecs_script_async_state_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_ir_owned_t {
    pub ptr: *mut ::core::ffi::c_void,
    pub ti: *const ecs_type_info_t,
    pub reg: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub i: int64_t,
    pub u: uint64_t,
    pub f: ::core::ffi::c_double,
}
pub const UINTPTR_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_STRBUF_INIT: ecs_strbuf_t = ecs_strbuf_t {
    content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    length: 0,
    size: 0,
    list_stack: [ecs_strbuf_list_elem {
        count: 0,
        separator: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 32],
    list_sp: 0,
    small_string: [0; 512],
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_uintptr_t__: ::core::ffi::c_int = false_0;
#[inline(always)]
unsafe extern "C" fn flecs_expr_binary_eval(
    mut script: *const ecs_script_t,
    mut node: *const ecs_expr_binary_t,
    mut left: *const ecs_value_t,
    mut right: *const ecs_value_t,
    mut out: *mut ::core::ffi::c_void,
    mut operator: ecs_token_kind_t,
) -> ::core::ffi::c_int {
    if (*node).vector_count == 0 {
        let mut out_value: ecs_value_t = ecs_value_t {
            type_0: (*node).node.type_0,
            ptr: out,
        };
        return flecs_value_binary(
            script,
            &raw const (*node).node,
            left,
            right,
            &raw mut out_value,
            operator,
        );
    }
    let mut vector_type: ecs_entity_t = (*node).vector_type;
    let mut left_value: ecs_value_t = ecs_value_t {
        type_0: vector_type,
        ptr: (*left).ptr,
    };
    let mut right_value: ecs_value_t = ecs_value_t {
        type_0: vector_type,
        ptr: (*right).ptr,
    };
    let mut out_value_0: ecs_value_t = ecs_value_t {
        type_0: vector_type,
        ptr: out,
    };
    let mut size: ecs_size_t = flecs_expr_storage_size(vector_type);
    let mut right_offset: ecs_size_t = 0 as ecs_size_t;
    if (*left).type_0 == (*right).type_0 {
        right_offset = size;
    }
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*node).vector_count {
        if flecs_value_binary(
            script,
            &raw const (*node).node,
            &raw mut left_value,
            &raw mut right_value,
            &raw mut out_value_0,
            operator,
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        left_value.ptr = (left_value.ptr as uintptr_t).wrapping_add(size as uintptr_t)
            as *mut ::core::ffi::c_void;
        right_value.ptr = (right_value.ptr as uintptr_t)
            .wrapping_add(right_offset as uintptr_t) as *mut ::core::ffi::c_void;
        out_value_0.ptr = (out_value_0.ptr as uintptr_t).wrapping_add(size as uintptr_t)
            as *mut ::core::ffi::c_void;
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn flecs_expr_initializer_check(
    mut script: *const ecs_script_t,
    mut node: *const ::core::ffi::c_void,
    mut type_0: ecs_entity_t,
    mut offset: uintptr_t,
    mut size: ecs_size_t,
    mut dst_size: uintptr_t,
) -> ::core::ffi::c_int {
    if offset > dst_size
        || flecs_ito_(
            ::core::mem::size_of::<uintptr_t>() as size_t,
            flecs_signed_uintptr_t__ != 0,
            false_0 != 0,
            size as uint64_t,
            b"illegal conversion from value (size) to type uintptr_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as uintptr_t > dst_size.wrapping_sub(offset)
    {
        flecs_expr_visit_error_(
            script,
            node,
            b"initializer of type '%s' writes past end of target value\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    (*script).world,
                    0 as ecs_entity_t,
                    type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn flecs_function_calldata_invoke(
    mut world: *mut ecs_world_t,
    mut calldata: *const ecs_function_calldata_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) -> ::core::ffi::c_int {
    let mut ctx: ecs_function_ctx_t = ecs_function_ctx_t {
        world: world,
        function: (*calldata).function,
        entity: 0,
        ctx: (*calldata).ctx,
    };
    if (*calldata).vector_elem_count != 0 {
        (*calldata)
            .is
            .vector_callback
            .expect(
                "non-null function pointer",
            )(&raw mut ctx, argc, argv, result, (*calldata).vector_elem_count);
    } else {
        (*calldata)
            .is
            .callback
            .expect("non-null function pointer")(&raw mut ctx, argc, argv, result);
    }
    let mut r: *mut ecs_script_runtime_t = flecs_script_runtime_get(world);
    if (*r).error {
        (*r).error = false_0 != 0;
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn flecs_expr_function_call(
    mut script: *const ecs_script_t,
    mut node: *const ecs_expr_function_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut out: *mut ecs_value_t,
) -> ::core::ffi::c_int {
    let mut kind: *const ::core::ffi::c_char = if (*node).node.kind
        as ::core::ffi::c_uint
        == EcsExprMethod as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        b"method\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"function\0" as *const u8 as *const ::core::ffi::c_char
    };
    if (*node).calldata.async_callback.is_some() {
        flecs_expr_visit_error_(
            script,
            node as *const ::core::ffi::c_void,
            b"async %s '%s' requires await\0" as *const u8 as *const ::core::ffi::c_char,
            kind,
            (*node).function_name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_function_calldata_invoke(
        (*script).world,
        &raw const (*node).calldata,
        argc,
        argv,
        out,
    ) != 0
    {
        flecs_expr_visit_error_(
            script,
            node as *const ::core::ffi::c_void,
            b"error in script %s '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            kind,
            (*node).function_name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn flecs_script_eval_force(
    mut v: *const ecs_script_eval_visitor_t,
    mut node: *const ecs_script_node_t,
    mut prev: bool,
) -> bool {
    return prev as ::core::ffi::c_int != 0 || (*node).direct_input & (*v).input != 0
        || (*node).direct_internal & (*v).internal != 0;
}
#[inline]
unsafe extern "C" fn flecs_script_const_var_init(
    mut var: *mut ecs_script_var_t,
    mut ti: *const ecs_type_info_t,
    mut type_0: ecs_entity_t,
    mut ptr: *mut ::core::ffi::c_void,
    mut owned: bool,
) {
    (*var).is_const = true_0 != 0;
    (*var).type_info = ti;
    (*var).value.type_0 = type_0;
    (*var).value.ptr = ptr;
    (*var).owned = owned;
}
#[inline(always)]
unsafe extern "C" fn flecs_script_eval_pair_scope_enter(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_pair_scope_t,
    mut first_name: *const ::core::ffi::c_char,
    mut second_name: *const ::core::ffi::c_char,
    mut state: *mut flecs_script_pair_scope_state_t,
) -> ::core::ffi::c_int {
    let mut id: *const ecs_script_id_t = &raw const (*node).id;
    let mut first: ecs_entity_t = 0;
    let mut second: ecs_entity_t = 0;
    if flecs_script_eval_pair_elem(
        v,
        node as *const ::core::ffi::c_void,
        if !(*id).first_expr.is_null() {
            &raw mut first_name
        } else {
            ::core::ptr::null_mut::<*const ::core::ffi::c_char>()
        },
        (*id).first,
        (*id).first_eval,
        (*id).first_symbol,
        (*id).first_sp,
        &raw mut first,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_script_eval_pair_elem(
        v,
        node as *const ::core::ffi::c_void,
        if !(*id).second_expr.is_null() {
            &raw mut second_name
        } else {
            ::core::ptr::null_mut::<*const ::core::ffi::c_char>()
        },
        (*id).second,
        (*id).second_eval,
        (*id).second_symbol,
        (*id).second_sp,
        &raw mut second,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*state).with_relationship = (*v).with_relationship;
    (*state).second = 0 as ecs_entity_t;
    (*state).with_relationship_sp = (*v).with_relationship_sp;
    (*state).force = (*v).force;
    (*v).with_relationship = first;
    if (*state).with_relationship != first {
        let mut value: *mut ecs_value_t = flecs_script_with_append(
            v,
            ::core::ptr::null::<ecs_type_info_t>(),
        );
        (*value).type_0 = (ECS_PAIR
            | (first << 32 as ::core::ffi::c_int)
                .wrapping_add(second as uint32_t as ecs_id_t)) as ecs_entity_t;
        (*value).ptr = NULL;
        (*v).with_relationship_sp = ecs_vec_count(&raw mut (*(*v).r).with)
            - 1 as int32_t;
    } else {
        let mut value_0: *mut ecs_value_t = &raw mut (*((ecs_vec_get
            as unsafe extern "C" fn(
                *const ecs_vec_t,
                ecs_size_t,
                int32_t,
            ) -> *mut ::core::ffi::c_void)(
            &raw mut (*(*v).r).with,
            ::core::mem::size_of::<ecs_script_with_value_t>() as ecs_size_t,
            (*v).with_relationship_sp,
        ) as *mut ecs_script_with_value_t))
            .value;
        if !((((*value_0).type_0 as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t == first as uint32_t)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_PAIR_FIRST(value->type) == (uint32_t)first\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/../eval/visit_eval.h\0"
                    as *const u8 as *const ::core::ffi::c_char,
                603 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (((*value_0).type_0 as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t == first as uint32_t
            {} else {
                __assert_fail(
                    b"(((uint32_t)((value->type & (~(0xFFull << 60))) >> 32))) == (uint32_t)first\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/ir/../eval/visit_eval.h\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    603 as ::core::ffi::c_uint,
                    b"int flecs_script_eval_pair_scope_enter(ecs_script_eval_visitor_t *, const ecs_script_pair_scope_t *, const char *, const char *, flecs_script_pair_scope_state_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*state).second = (*value_0).type_0 as uint32_t as ecs_entity_t;
        (*value_0).type_0 = (ECS_PAIR
            | (first << 32 as ::core::ffi::c_int)
                .wrapping_add(second as uint32_t as ecs_id_t)) as ecs_entity_t;
        (*value_0).ptr = NULL;
    }
    (*v).force = flecs_script_eval_force(v, &raw const (*node).node, (*state).force);
    return 0 as ::core::ffi::c_int;
}
pub const EcsIrStmtAlways: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIrStmtSkip: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIrStmtCached: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsIrScopeEntity: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIrIdDirect: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIrInPlace: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIrCallMethod: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIrAwaitVar: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIrAnnotNoTarget: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIrAnnotBadTarget: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIrComponentPartial: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsIrTemplateRefVar: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIrElementMap: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIrElementVector: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIrEndsExpr: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIrVisitorStatic: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIrGlobalMut: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIrBinaryInPlace: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 15 as ::core::ffi::c_int;
pub const ECS_SCRIPT_IR_FRAME_CHUNK_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const FLECS_IR_SCRATCH_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
unsafe extern "C" fn flecs_ir_regs_ensure(
    mut vm: *mut ecs_script_ir_vm_t,
    mut count: int32_t,
) {
    if count <= (*vm).reg_count {
        return;
    }
    let mut new_count: int32_t = if count < 16 as int32_t {
        16 as int32_t
    } else {
        count
    };
    (*vm).regs = ecs_os_api
        .realloc_
        .expect(
            "non-null function pointer",
        )(
        (*vm).regs as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ecs_script_ir_reg_t>() as ecs_size_t
            * new_count as ecs_size_t,
    ) as *mut ecs_script_ir_reg_t;
    memset(
        (*vm).regs.offset((*vm).reg_count as isize) as *mut ecs_script_ir_reg_t
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ((new_count - (*vm).reg_count)
            * ::core::mem::size_of::<ecs_script_ir_reg_t>() as int32_t) as size_t,
    );
    (*vm).reg_count = new_count;
}
unsafe extern "C" fn flecs_ir_arena_alloc(
    mut vm: *mut ecs_script_ir_vm_t,
    mut arena: *mut ecs_script_ir_arena_t,
    mut size: int32_t,
    mut align: int32_t,
) -> *mut ::core::ffi::c_void {
    if (*arena).data.is_null() {
        let mut initial: int32_t = if (*vm).can_suspend as ::core::ffi::c_int != 0 {
            4096 as int32_t
        } else {
            FLECS_IR_SCRATCH_SIZE as int32_t
        };
        (*arena).size = if size > initial { size } else { initial };
        (*arena).data = ecs_os_api
            .malloc_
            .expect("non-null function pointer")((*arena).size as ecs_size_t)
            as *mut ::core::ffi::c_char;
    }
    let mut top: int32_t = (*arena).top + (align - 1 as int32_t)
        & !(align - 1 as int32_t);
    if top + size <= (*arena).size {
        (*arena).top = top + size;
        return (*arena).data.offset(top as isize) as *mut ::core::ffi::c_void;
    }
    let mut ptr: *mut ::core::ffi::c_void = ecs_os_api
        .malloc_
        .expect("non-null function pointer")(size as ecs_size_t);
    let ref mut fresh1 = *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*arena).heap,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ecs_size_t,
    ) as *mut *mut ::core::ffi::c_void)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh1 = ptr;
    return ptr;
}
unsafe extern "C" fn flecs_ir_arena_restore(
    mut arena: *mut ecs_script_ir_arena_t,
    mut top: int32_t,
    mut heap_count: int32_t,
) {
    let mut heap: *mut *mut ::core::ffi::c_void = (*arena).heap.array
        as *mut *mut ::core::ffi::c_void;
    let mut i: int32_t = heap_count;
    while i < (*arena).heap.count {
        ecs_os_api.free_.expect("non-null function pointer")(*heap.offset(i as isize));
        i += 1;
    }
    (*arena).heap.count = heap_count;
    (*arena).top = top;
}
unsafe extern "C" fn flecs_ir_arena_init(mut arena: *mut ecs_script_ir_arena_t) {
    (*arena).data = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*arena).size = 0 as ::core::ffi::c_int as int32_t;
    (*arena).top = 0 as ::core::ffi::c_int as int32_t;
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*arena).heap,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ecs_size_t,
        0 as int32_t,
        b"vec<void*>\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn flecs_ir_arena_fini(mut arena: *mut ecs_script_ir_arena_t) {
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*arena).heap,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ecs_size_t,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")((*arena).data as *mut ::core::ffi::c_void);
    (*arena).data = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[inline]
unsafe extern "C" fn flecs_ir_var_declare(
    mut vm: *mut ecs_script_ir_vm_t,
) -> *mut ecs_script_var_t {
    let mut vars: *mut ecs_script_vars_t = (*vm).v.vars;
    let mut var: *mut ecs_script_var_t = ::core::ptr::null_mut::<ecs_script_var_t>();
    if (*vars).vars.count < (*vars).vars.size {
        let fresh13 = (*vars).vars.count;
        (*vars).vars.count = (*vars).vars.count + 1;
        var = ((*vars).vars.array as *mut ecs_script_var_t).offset(fresh13 as isize)
            as *mut ecs_script_var_t;
    } else {
        var = ecs_vec_append(
            (*vars).allocator as *mut ecs_allocator_t,
            &raw mut (*vars).vars,
            ::core::mem::size_of::<ecs_script_var_t>() as ecs_size_t,
        ) as *mut ecs_script_var_t;
    }
    (*var).name = ::core::ptr::null::<::core::ffi::c_char>();
    (*var).value.ptr = NULL;
    (*var).value.type_0 = 0 as ecs_entity_t;
    (*var).type_info = ::core::ptr::null::<ecs_type_info_t>();
    (*var).sp = (*vars).vars.count + (*vars).sp - 1 as int32_t;
    (*var).is_const = false_0 != 0;
    (*var).owned = false_0 != 0;
    return var;
}
unsafe extern "C" fn flecs_ir_var_alloc(
    mut vm: *mut ecs_script_ir_vm_t,
    mut ti: *const ecs_type_info_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = flecs_ir_arena_alloc(
        vm,
        &raw mut (*vm).vscratch,
        (*ti).size as int32_t,
        (*ti).alignment as int32_t,
    );
    if (*ti).hooks.ctor.is_some() {
        (*ti).hooks.ctor.expect("non-null function pointer")(ptr, 1 as int32_t, ti);
    } else {
        memset(ptr, 0 as ::core::ffi::c_int, (*ti).size as size_t);
    }
    return ptr;
}
unsafe extern "C" fn flecs_ir_reg_alloc_w_init(
    mut vm: *mut ecs_script_ir_vm_t,
    mut reg: *mut ecs_script_ir_reg_t,
    mut ti: *const ecs_type_info_t,
    mut init: bool,
) -> *mut ::core::ffi::c_void {
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            148 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                148 as ::core::ffi::c_uint,
                b"void *flecs_ir_reg_alloc_w_init(ecs_script_ir_vm_t *, ecs_script_ir_reg_t *, const ecs_type_info_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ptr: *mut ::core::ffi::c_void = flecs_ir_arena_alloc(
        vm,
        &raw mut (*vm).scratch,
        (*ti).size as int32_t,
        (*ti).alignment as int32_t,
    );
    if init {
        if (*ti).hooks.ctor.is_some() {
            (*ti).hooks.ctor.expect("non-null function pointer")(ptr, 1 as int32_t, ti);
        } else {
            memset(ptr, 0 as ::core::ffi::c_int, (*ti).size as size_t);
        }
    }
    if (*ti).hooks.dtor.is_some() {
        let mut o: *mut flecs_ir_owned_t = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*vm).owned,
            ::core::mem::size_of::<flecs_ir_owned_t>() as ecs_size_t,
        ) as *mut flecs_ir_owned_t;
        (*o).ptr = ptr;
        (*o).ti = ti;
        (*o).reg = reg.offset_from((*vm).regs) as ::core::ffi::c_long as int32_t;
    }
    (*reg).value.ptr = ptr;
    (*reg).value.type_0 = (*ti).component;
    (*reg).ti = ti;
    (*reg).storage = ptr;
    (*reg).owned = true_0 != 0;
    return ptr;
}
unsafe extern "C" fn flecs_ir_reg_alloc(
    mut vm: *mut ecs_script_ir_vm_t,
    mut reg: *mut ecs_script_ir_reg_t,
    mut ti: *const ecs_type_info_t,
) -> *mut ::core::ffi::c_void {
    return flecs_ir_reg_alloc_w_init(vm, reg, ti, true_0 != 0);
}
unsafe extern "C" fn flecs_ir_reg_alloc_raw(
    mut vm: *mut ecs_script_ir_vm_t,
    mut reg: *mut ecs_script_ir_reg_t,
    mut ti: *const ecs_type_info_t,
) -> *mut ::core::ffi::c_void {
    return flecs_ir_reg_alloc_w_init(vm, reg, ti, false_0 != 0);
}
unsafe extern "C" fn flecs_ir_reg_out(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut reg: *mut ecs_script_ir_reg_t,
) -> *mut ::core::ffi::c_void {
    let mut node: *const ecs_expr_node_t = (*op).node as *const ecs_expr_node_t;
    if (*op).flags as ::core::ffi::c_uint & EcsIrInPlace != 0 {
        if (*reg).value.ptr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"reg->value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                198 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(*reg).value.ptr.is_null() {} else {
                __assert_fail(
                    b"reg->value.ptr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    198 as ::core::ffi::c_uint,
                    b"void *flecs_ir_reg_out(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *, ecs_script_ir_reg_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*reg).value.type_0 = (*node).type_0;
        (*reg).ti = (*node).type_info;
        return (*reg).value.ptr;
    }
    return flecs_ir_reg_alloc(vm, reg, (*node).type_info);
}
#[inline]
unsafe extern "C" fn flecs_ir_reg_out_raw(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut reg: *mut ecs_script_ir_reg_t,
) -> *mut ::core::ffi::c_void {
    let mut node: *const ecs_expr_node_t = (*op).node as *const ecs_expr_node_t;
    let mut ti: *const ecs_type_info_t = (*node).type_info;
    if (*op).flags as ::core::ffi::c_uint & EcsIrInPlace != 0 {
        if (*reg).value.ptr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"reg->value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                215 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(*reg).value.ptr.is_null() {} else {
                __assert_fail(
                    b"reg->value.ptr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    215 as ::core::ffi::c_uint,
                    b"void *flecs_ir_reg_out_raw(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *, ecs_script_ir_reg_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*reg).value.type_0 = (*node).type_0;
        (*reg).ti = ti;
        return (*reg).value.ptr;
    }
    if (*ti).hooks.dtor.is_none() && (*ti).size <= 16 as ecs_size_t {
        let mut top: int32_t = (*vm).scratch.top + 15 as int32_t & !(15 as int32_t);
        if top + 16 as int32_t <= (*vm).scratch.size {
            let mut out: *mut ::core::ffi::c_void = (*vm)
                .scratch
                .data
                .offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 16 as int32_t;
            (*reg).value.ptr = out;
            (*reg).value.type_0 = (*node).type_0;
            (*reg).ti = ti;
            (*reg).storage = out;
            (*reg).owned = true_0 != 0;
            return out;
        }
    }
    return flecs_ir_reg_alloc_raw(vm, reg, ti);
}
unsafe extern "C" fn flecs_ir_reg_borrow(
    mut reg: *mut ecs_script_ir_reg_t,
    mut node: *const ecs_expr_node_t,
    mut type_0: ecs_entity_t,
    mut ptr: *mut ::core::ffi::c_void,
) {
    (*reg).value.type_0 = type_0;
    (*reg).value.ptr = ptr;
    (*reg).ti = (*node).type_info;
    (*reg).owned = false_0 != 0;
}
unsafe extern "C" fn flecs_ir_frame_at(
    mut vm: *const ecs_script_ir_vm_t,
    mut frame_index: int32_t,
) -> *mut ecs_script_ir_frame_t {
    let mut index: uint32_t = flecs_ito_(
        ::core::mem::size_of::<uint32_t>() as size_t,
        flecs_signed_uint32_t__ != 0,
        frame_index < 0 as int32_t,
        frame_index as uint64_t,
        b"illegal conversion from value (frame_index) to type uint32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as uint32_t;
    return (*(&raw const (*vm).frames as *const *mut ecs_script_ir_frame_t)
        .offset(index.wrapping_div(ECS_SCRIPT_IR_FRAME_CHUNK_SIZE as uint32_t) as isize))
        .offset(index.wrapping_rem(ECS_SCRIPT_IR_FRAME_CHUNK_SIZE as uint32_t) as isize)
        as *mut ecs_script_ir_frame_t;
}
unsafe extern "C" fn flecs_ir_frame_push(
    mut vm: *mut ecs_script_ir_vm_t,
    mut kind: ecs_script_ir_frame_kind_t,
    mut pc: int32_t,
) -> *mut ecs_script_ir_frame_t {
    if !((*vm).frame_count
        < (64 as int32_t * 2 as int32_t + 4 as int32_t) * 3 as int32_t)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"vm->frame_count < ECS_SCRIPT_IR_MAX_FRAMES\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            265 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*vm).frame_count
            < (64 as int32_t * 2 as int32_t + 4 as int32_t) * 3 as int32_t
        {} else {
            __assert_fail(
                b"vm->frame_count < ((((64) * 2) + 4) * 3)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                265 as ::core::ffi::c_uint,
                b"ecs_script_ir_frame_t *flecs_ir_frame_push(ecs_script_ir_vm_t *, ecs_script_ir_frame_kind_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut chunk: uint32_t = ((*vm).frame_count as uint32_t)
        .wrapping_div(ECS_SCRIPT_IR_FRAME_CHUNK_SIZE as uint32_t);
    if (*vm).frames[chunk as usize].is_null() {
        (*vm).frames[chunk as usize] = ecs_os_api
            .malloc_
            .expect(
                "non-null function pointer",
            )(
            ::core::mem::size_of::<ecs_script_ir_frame_t>() as ecs_size_t
                * 16 as ecs_size_t,
        ) as *mut ecs_script_ir_frame_t;
    }
    let fresh2 = (*vm).frame_count;
    (*vm).frame_count = (*vm).frame_count + 1;
    let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_at(vm, fresh2);
    (*frame).kind = kind as int16_t;
    (*frame).state = 0 as int16_t;
    (*frame).pc = pc;
    return frame;
}
unsafe extern "C" fn flecs_ir_frame_top(
    mut vm: *mut ecs_script_ir_vm_t,
) -> *mut ecs_script_ir_frame_t {
    if !((*vm).frame_count > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"vm->frame_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            282 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*vm).frame_count > 0 as int32_t {} else {
            __assert_fail(
                b"vm->frame_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                282 as ::core::ffi::c_uint,
                b"ecs_script_ir_frame_t *flecs_ir_frame_top(ecs_script_ir_vm_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_ir_frame_at(vm, (*vm).frame_count - 1 as int32_t);
}
unsafe extern "C" fn flecs_ir_expr_release(
    mut vm: *mut ecs_script_ir_vm_t,
    mut frame: *mut ecs_script_ir_frame_t,
) {
    let mut owned_count: int32_t = (*vm).owned.count;
    if owned_count > (*frame).u.expr.owned_count {
        let mut owned: *mut flecs_ir_owned_t = ecs_vec_first(&raw mut (*vm).owned)
            as *mut flecs_ir_owned_t;
        let mut i: int32_t = 0;
        i = owned_count - 1 as int32_t;
        while i >= (*frame).u.expr.owned_count {
            let mut reg: *mut ecs_script_ir_reg_t = (*vm)
                .regs
                .offset((*owned.offset(i as isize)).reg as isize)
                as *mut ecs_script_ir_reg_t;
            if (*reg).owned as ::core::ffi::c_int != 0
                && (*reg).storage == (*owned.offset(i as isize)).ptr
            {
                flecs_type_info_dtor(
                    (*owned.offset(i as isize)).ptr,
                    1 as int32_t,
                    (*owned.offset(i as isize)).ti,
                );
                (*reg).owned = false_0 != 0;
            }
            i -= 1;
        }
        ecs_vec_set_count(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*vm).owned,
            ::core::mem::size_of::<flecs_ir_owned_t>() as ecs_size_t,
            (*frame).u.expr.owned_count,
        );
    }
    flecs_ir_arena_restore(
        &raw mut (*vm).scratch,
        (*frame).u.expr.scratch_top,
        (*frame).u.expr.heap_count,
    );
    let mut strbuf_count: int32_t = (*vm).strbufs.count;
    if strbuf_count > (*frame).u.expr.strbuf_count {
        while strbuf_count > (*frame).u.expr.strbuf_count {
            ecs_strbuf_reset(
                ecs_vec_get(
                    &raw mut (*vm).strbufs,
                    ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
                    strbuf_count - 1 as int32_t,
                ) as *mut ecs_strbuf_t,
            );
            strbuf_count -= 1;
        }
        ecs_vec_set_count(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*vm).strbufs,
            ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
            strbuf_count,
        );
    }
    if (*vm).cursors.count != (*frame).u.expr.cursor_count {
        ecs_vec_set_count(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*vm).cursors,
            ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t,
            (*frame).u.expr.cursor_count,
        );
    }
}
unsafe extern "C" fn flecs_ir_expr_begin(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut pc: int32_t,
) {
    let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
        vm,
        EcsIrFrameExpr,
        pc,
    );
    (*frame).u.expr.scratch_top = (*vm).scratch.top;
    (*frame).u.expr.owned_count = (*vm).owned.count;
    (*frame).u.expr.heap_count = (*vm).scratch.heap.count;
    (*frame).u.expr.strbuf_count = (*vm).strbufs.count;
    (*frame).u.expr.cursor_count = (*vm).cursors.count;
    if !(*op).node.is_null()
        && (*((*op).node as *const ecs_script_node_t)).kind as ::core::ffi::c_uint
            == EcsAstConst as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*frame).state = 1 as int16_t;
    }
}
unsafe extern "C" fn flecs_ir_expr_end(mut vm: *mut ecs_script_ir_vm_t) {
    let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
    if !((*frame).kind as ::core::ffi::c_int == EcsIrFrameExpr as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"frame->kind == EcsIrFrameExpr\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            345 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*frame).kind as ::core::ffi::c_int == EcsIrFrameExpr as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"frame->kind == EcsIrFrameExpr\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                345 as ::core::ffi::c_uint,
                b"void flecs_ir_expr_end(ecs_script_ir_vm_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_ir_expr_release(vm, frame);
    (*vm).frame_count -= 1;
}
unsafe extern "C" fn flecs_ir_vars_truncate(
    mut vm: *mut ecs_script_ir_vm_t,
    mut count: int32_t,
    mut vscratch_top: int32_t,
    mut vheap_count: int32_t,
) {
    let mut vars: *mut ecs_script_vars_t = (*vm).v.vars;
    let mut i: int32_t = 0;
    let mut cur: int32_t = (*vars).vars.count;
    if cur > count {
        let mut array: *mut ecs_script_var_t = (*vars).vars.array
            as *mut ecs_script_var_t;
        i = count;
        while i < cur {
            let mut var: *mut ecs_script_var_t = array.offset(i as isize)
                as *mut ecs_script_var_t;
            if (*var).owned as ::core::ffi::c_int != 0 && !(*var).value.ptr.is_null()
                && !(*var).type_info.is_null()
                && (*(*var).type_info).hooks.dtor.is_some()
            {
                flecs_type_info_dtor((*var).value.ptr, 1 as int32_t, (*var).type_info);
            }
            i += 1;
        }
        (*vars).vars.count = count;
    }
    flecs_ir_arena_restore(&raw mut (*vm).vscratch, vscratch_top, vheap_count);
}
unsafe extern "C" fn flecs_ir_scope_leave(
    mut vm: *mut ecs_script_ir_vm_t,
    mut frame: *mut ecs_script_ir_frame_t,
) {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    if (*frame).u.scope.var_count != -(1 as int32_t) {
        flecs_ir_vars_truncate(
            vm,
            (*frame).u.scope.var_count,
            (*frame).u.scope.vscratch_top,
            (*frame).u.scope.vheap_count,
        );
    }
    (*v).parent = (*frame).u.scope.state.parent;
    (*v).scope_slot = (*frame).u.scope.state.scope_slot;
}
unsafe extern "C" fn flecs_ir_for_leave(
    mut vm: *mut ecs_script_ir_vm_t,
    mut frame: *mut ecs_script_ir_frame_t,
) {
    let mut state: *mut flecs_script_for_state_t = &raw mut (*frame).u.for_.state;
    flecs_ir_vars_truncate(
        vm,
        (*state).var_base,
        (*frame).u.for_.vscratch_top,
        (*frame).u.for_.vheap_count,
    );
    (*vm).v.for_slot = (*state).for_slot;
    (*vm).v.force = (*state).force;
}
unsafe extern "C" fn flecs_ir_block_leave(
    mut vm: *mut ecs_script_ir_vm_t,
    mut frame: *mut ecs_script_ir_frame_t,
) {
    if (*frame).u.block.vars {
        flecs_ir_vars_truncate(vm, 0 as int32_t, 0 as int32_t, 0 as int32_t);
        (*vm).v.vars = ecs_script_vars_pop((*vm).v.vars);
        (*frame).u.block.vars = false_0 != 0;
    }
}
unsafe extern "C" fn flecs_ir_frame_leave(
    mut vm: *mut ecs_script_ir_vm_t,
    mut frame: *mut ecs_script_ir_frame_t,
) {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    match (*frame).kind as ::core::ffi::c_int {
        1 => {
            flecs_ir_scope_leave(vm, frame);
        }
        2 => {
            flecs_script_eval_entity_leave(v, &raw mut (*frame).u.entity);
        }
        3 => {
            flecs_script_eval_with_leave(v, &raw mut (*frame).u.with);
        }
        4 => {
            flecs_script_eval_pair_scope_leave(v, &raw mut (*frame).u.pair_scope);
        }
        5 => {
            (*v).force = (*frame).u.if_.force;
        }
        6 => {
            flecs_ir_for_leave(vm, frame);
        }
        0 => {
            flecs_ir_block_leave(vm, frame);
        }
        9 => {
            if (*frame).state as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                let mut op: *const ecs_script_ir_op_t = (*vm)
                    .ops
                    .offset((*frame).pc as isize) as *const ecs_script_ir_op_t;
                let mut node: *const ecs_script_var_node_t = (*op).node
                    as *const ecs_script_var_node_t;
                flecs_script_eval_error_(
                    &raw mut (*vm).v,
                    node as *const ecs_script_node_t,
                    b"failed to evaluate expression for const variable '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*node).name,
                );
            }
            flecs_ir_expr_release(vm, frame);
        }
        7 | 8 | _ => {}
    };
}
unsafe extern "C" fn flecs_ir_set_dirty(mut vm: *mut ecs_script_ir_vm_t) {
    if (*vm).dirty {
        return;
    }
    (*vm).dirty = true_0 != 0;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*vm).pending_marks.count;
    let mut marks: *const int32_t = (*vm).pending_marks.array as *const int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_ir_mark(vm, *marks.offset(i as isize));
        i += 1;
    }
    (*vm).pending_marks.count = 0 as ::core::ffi::c_int as int32_t;
}
#[inline]
unsafe extern "C" fn flecs_ir_stmt_runs(
    mut vm: *const ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> bool {
    let mut v: *const ecs_script_eval_visitor_t = &raw const (*vm).v;
    return (*op).flags as ::core::ffi::c_uint & EcsIrStmtSkip == 0
        && ((*v).force as ::core::ffi::c_int != 0
            || (*op).flags as ::core::ffi::c_uint & EcsIrStmtAlways != 0
            || (*op).imm.u64_0 & (*v).input != 0
            || (*v).internal != 0
                && (*v).internal & (*((*op).node as *const ecs_script_node_t)).internal
                    != 0);
}
#[inline]
unsafe extern "C" fn flecs_ir_stmt_skip(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) {
    if (*op).c != -(1 as int32_t) {
        let mut region: *const ecs_script_region_t = ecs_vec_get(
            &raw mut (*(*vm).v.base.script).regions,
            ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t,
            (*op).c,
        ) as *mut ecs_script_region_t;
        if (*vm).dirty as ::core::ffi::c_int != 0 || (*region).for_count != 0 {
            flecs_ir_mark(vm, (*op).c);
        } else {
            *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*vm).pending_marks,
                ::core::mem::size_of::<int32_t>() as ecs_size_t,
            ) as *mut int32_t)
                .offset(0 as ::core::ffi::c_int as isize) = (*op).c;
        }
    }
}
unsafe extern "C" fn flecs_ir_mark(mut vm: *mut ecs_script_ir_vm_t, mut index: int32_t) {
    if index < 0 as int32_t {
        let mut block: *const ecs_script_ir_op_t = (*vm)
            .ops
            .offset((-index - 1 as int32_t) as isize) as *const ecs_script_ir_op_t;
        let mut pc: int32_t = -index;
        while pc < (*block).b {
            let mut marks: int32_t = (*(*vm).ops.offset(pc as isize)).c;
            if marks != -(1 as int32_t) {
                flecs_ir_mark(vm, marks);
            }
            pc = (*(*vm).ops.offset(pc as isize)).b;
        }
        return;
    }
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut region: *const ecs_script_region_t = ecs_vec_get(
        &raw mut (*(*v).base.script).regions,
        ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t,
        index,
    ) as *mut ecs_script_region_t;
    flecs_script_state_mark((*v).state, region, (*v).visit);
}
unsafe extern "C" fn flecs_ir_lookup_name(
    mut vm: *mut ecs_script_ir_vm_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    return flecs_script_lookup_name(&raw mut (*vm).v, name);
}
unsafe extern "C" fn flecs_ir_name(
    mut vm: *mut ecs_script_ir_vm_t,
    mut reg: int32_t,
) -> *const ::core::ffi::c_char {
    return if reg != -(1 as int32_t) {
        *((*(*vm).regs.offset(((*vm).reg_base + reg) as isize)).value.ptr
            as *mut *mut ::core::ffi::c_char)
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
}
#[inline]
unsafe extern "C" fn flecs_ir_id_get(
    mut vm: *mut ecs_script_ir_vm_t,
    mut desc: *const ecs_script_ir_id_t,
    mut node: *const ::core::ffi::c_void,
    mut out: *mut ecs_id_t,
) -> ::core::ffi::c_int {
    if !(*desc).dynamic {
        *out = (*desc).eval;
        return 0 as ::core::ffi::c_int;
    }
    if (*desc).first_reg == -(1 as int32_t) && (*desc).first_sp == -(1 as int32_t)
        && (*desc).index_reg == -(1 as int32_t)
    {
        let mut first: ecs_entity_t = if (*desc).first_symbol != -(1 as int32_t) {
            flecs_script_symbol_entity(&raw mut (*vm).v, (*desc).first_symbol)
        } else {
            (*desc).first_eval
        };
        if first != 0 && first != EcsWildcard && first != EcsAny {
            if !(*desc).has_second {
                *out = (*desc).flag | first as ecs_id_t;
                return 0 as ::core::ffi::c_int;
            }
            if (*desc).second_reg == -(1 as int32_t)
                && (*desc).second_sp == -(1 as int32_t)
            {
                let mut second: ecs_entity_t = if (*desc).second_symbol
                    != -(1 as int32_t)
                {
                    flecs_script_symbol_entity(&raw mut (*vm).v, (*desc).second_symbol)
                } else {
                    (*desc).second_eval
                };
                if second != 0 && second != EcsWildcard && second != EcsAny {
                    *out = (*desc).flag
                        | (ECS_PAIR
                            | (first << 32 as ::core::ffi::c_int)
                                .wrapping_add(second as uint32_t as ecs_id_t));
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    return flecs_script_eval_id_resolve(
        &raw mut (*vm).v,
        node,
        (*desc).id,
        flecs_ir_name(vm, (*desc).first_reg),
        flecs_ir_name(vm, (*desc).second_reg),
        if (*desc).index_reg != -(1 as int32_t) {
            *((*(*vm).regs.offset(((*vm).reg_base + (*desc).index_reg) as isize))
                .value
                .ptr as *mut int32_t)
        } else {
            0 as int32_t
        },
        out,
    );
}
unsafe extern "C" fn flecs_ir_id_desc(
    mut vm: *mut ecs_script_ir_vm_t,
    mut index: int32_t,
) -> *const ecs_script_ir_id_t {
    return ecs_vec_get(
        &raw const (*(*vm).ir).ids,
        ::core::mem::size_of::<ecs_script_ir_id_t>() as ecs_size_t,
        index,
    ) as *mut ecs_script_ir_id_t;
}
unsafe extern "C" fn flecs_ir_id_cache(
    mut vm: *mut ecs_script_ir_vm_t,
    mut desc: *const ecs_script_ir_id_t,
    mut id: ecs_id_t,
) {
    let mut mut_0: *mut ecs_script_ir_id_t = desc as uintptr_t
        as *mut ecs_script_ir_id_t;
    (*mut_0).cache_id = id;
    (*mut_0).cache_visitor = !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        && ecs_has_id(
            (*vm).v.world,
            id as ecs_entity_t,
            FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ) as ::core::ffi::c_int != 0;
    let mut cr: *mut ecs_component_record_t = flecs_components_get((*vm).v.world, id);
    (*mut_0).cache_ti = if !cr.is_null() {
        (*cr).type_info
    } else {
        ::core::ptr::null::<ecs_type_info_t>()
    };
}
unsafe extern "C" fn flecs_ir_id_type_info(
    mut vm: *mut ecs_script_ir_vm_t,
    mut desc: *const ecs_script_ir_id_t,
    mut node: *const ::core::ffi::c_void,
    mut id: ecs_id_t,
) -> *const ecs_type_info_t {
    if !(*desc).ti.is_null() {
        return (*desc).ti;
    }
    if (*desc).cache_id != id {
        flecs_ir_id_cache(vm, desc, id);
    }
    if !(*desc).cache_ti.is_null() {
        return (*desc).cache_ti;
    }
    return flecs_script_get_type_info(&raw mut (*vm).v, node, id);
}
unsafe extern "C" fn flecs_ir_tag(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut desc: *const ecs_script_ir_id_t = flecs_ir_id_desc(vm, (*op).a);
    let mut id: ecs_id_t = 0;
    if flecs_ir_id_get(vm, desc, (*op).node, &raw mut id) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_script_eval_tag_id(
        &raw mut (*vm).v,
        (*op).node as *const ecs_script_tag_t,
        id,
        (*desc).resolved,
    );
}
unsafe extern "C" fn flecs_ir_component_visitor(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut handled: *mut bool,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut desc: *const ecs_script_ir_id_t = flecs_ir_id_desc(vm, (*op).a);
    let mut node: *const ecs_script_component_t = (*op).node
        as *const ecs_script_component_t;
    *handled = false_0 != 0;
    let mut id: ecs_id_t = 0;
    if flecs_ir_id_get(vm, desc, node as *const ::core::ffi::c_void, &raw mut id) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut visitor: *const EcsScriptVisitor = ::core::ptr::null::<EcsScriptVisitor>();
    if (*op).flags as ::core::ffi::c_uint & EcsIrVisitorStatic != 0 {
        visitor = ecs_get_id(
            (*v).world,
            id as ecs_entity_t,
            FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ) as *const EcsScriptVisitor;
    } else if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
    {
        if (*node).id.interface != 0 && !ecs_is_alive((*v).world, id as ecs_entity_t) {
            return 0 as ::core::ffi::c_int;
        }
        if (*desc).cache_id != id {
            flecs_ir_id_cache(vm, desc, id);
        }
        if (*desc).cache_visitor {
            visitor = ecs_get_id(
                (*v).world,
                id as ecs_entity_t,
                FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
            ) as *const EcsScriptVisitor;
        }
    }
    if visitor.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    (*v).base.nodes[0 as ::core::ffi::c_int as usize] = node
        as *const ::core::ffi::c_void as uintptr_t as *mut ecs_script_node_t;
    (*v).base.depth = 1 as ::core::ffi::c_int as int32_t;
    let mut result: ::core::ffi::c_int = flecs_script_eval_component_visit(
        v,
        node,
        id,
        visitor,
    );
    (*v).base.depth = 0 as ::core::ffi::c_int as int32_t;
    *handled = true_0 != 0;
    return result;
}
unsafe extern "C" fn flecs_ir_component_begin(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut id_out: *mut ecs_id_t,
) -> ::core::ffi::c_int {
    let mut desc: *const ecs_script_ir_id_t = flecs_ir_id_desc(vm, (*op).a);
    let mut node: *const ecs_script_component_t = (*op).node
        as *const ecs_script_component_t;
    if (*node).id.interface != 0 && (*node).id.index_expr.is_null() {
        if flecs_script_eval_interface_id(
            &raw mut (*vm).v,
            node as *const ::core::ffi::c_void,
            &raw const (*node).id,
            id_out,
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if flecs_ir_id_get(vm, desc, node as *const ::core::ffi::c_void, id_out) != 0
    {
        return -(1 as ::core::ffi::c_int)
    }
    return flecs_script_eval_component_check(
        &raw mut (*vm).v,
        node,
        *id_out,
        (*desc).resolved,
    );
}
unsafe extern "C" fn flecs_ir_init_type_check(
    mut vm: *mut ecs_script_ir_vm_t,
    mut desc: *const ecs_script_ir_id_t,
    mut node: *const ecs_script_component_t,
    mut ti: *const ecs_type_info_t,
) -> ::core::ffi::c_int {
    if (*desc).ti.is_null() && !(*node).expr.is_null()
        && (*ti).component != (*(*node).expr).type_0
        && ((*(*node).expr).kind as ::core::ffi::c_uint
            == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*(*node).expr).kind as ::core::ffi::c_uint
                == EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint)
        && !flecs_struct_is_derived_from(
            (*vm).v.world,
            (*ti).component,
            (*(*node).expr).type_0,
        )
    {
        flecs_expr_visit_error_(
            &raw mut (*(*vm).v.base.script).pub_0,
            (*node).expr as *const ::core::ffi::c_void,
            b"failed to write to output\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_component_alloc(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut desc: *const ecs_script_ir_id_t = flecs_ir_id_desc(vm, (*op).a);
    let mut node: *const ecs_script_component_t = (*op).node
        as *const ecs_script_component_t;
    let mut id: ecs_id_t = 0;
    if flecs_ir_component_begin(vm, op, &raw mut id) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut ti: *const ecs_type_info_t = flecs_ir_id_type_info(
        vm,
        desc,
        node as *const ::core::ffi::c_void,
        id,
    );
    if ti.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_ir_init_type_check(vm, desc, node, ti) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if (*op).flags as ::core::ffi::c_uint & EcsIrComponentPartial != 0
        && flecs_script_eval_partial_check(v, node, id, (*vm).dirty) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut tmp: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
    let mut ptr: *mut ::core::ffi::c_void = flecs_ir_reg_alloc(vm, tmp, ti);
    if (*node).id.interface != 0 && !(*v).id_ref.is_null()
        && !(*(*v).id_ref).value.is_null()
    {
        if flecs_script_template_ref_apply((*v).world, (*v).id_ref, ti, ptr) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
    } else if (*op).flags as ::core::ffi::c_uint & EcsIrComponentPartial != 0 {
        let mut src: ecs_entity_t = flecs_script_get_src(
            (*v).world,
            (*(*v).entity).eval,
            id,
        );
        let mut existing: *const ::core::ffi::c_void = ecs_get_id((*v).world, src, id);
        if !existing.is_null() {
            ecs_ptr_copy_w_type_info((*v).world, ti, ptr, existing);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_value_to(
    mut vm: *mut ecs_script_ir_vm_t,
    mut src: *mut ecs_script_ir_reg_t,
    mut dst_type: ecs_entity_t,
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut dst_ti: *const ecs_type_info_t,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = (*vm).v.world;
    if (*src).value.ptr == dst_ptr {
        return 0 as ::core::ffi::c_int;
    }
    if (*src).value.type_0 == dst_type {
        if (*src).owned {
            flecs_type_info_move_dtor(dst_ptr, (*src).value.ptr, 1 as int32_t, dst_ti);
            (*src).owned = false_0 != 0;
        } else {
            flecs_type_info_copy(dst_ptr, (*src).value.ptr, 1 as int32_t, dst_ti);
        }
        return 0 as ::core::ffi::c_int;
    }
    let mut cur: ecs_meta_cursor_t = ecs_meta_cursor(world, dst_type, dst_ptr);
    if ecs_meta_set_value(&raw mut cur, &raw mut (*src).value) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_component_end(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut desc: *const ecs_script_ir_id_t = flecs_ir_id_desc(vm, (*op).a);
    let mut node: *const ecs_script_component_t = (*op).node
        as *const ecs_script_component_t;
    let mut id: ecs_id_t = 0;
    if (*op).b == -(1 as int32_t) {
        if flecs_ir_component_begin(vm, op, &raw mut id) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        return flecs_script_eval_component_add(v, node, id);
    }
    if flecs_ir_id_get(vm, desc, node as *const ::core::ffi::c_void, &raw mut id) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut tmp: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).c) as isize) as *mut ecs_script_ir_reg_t;
    let mut ti: *const ecs_type_info_t = (*tmp).ti;
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            818 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                818 as ::core::ffi::c_uint,
                b"int flecs_ir_component_end(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut value: *mut ::core::ffi::c_void = (*tmp).storage;
    if value.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            820 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !value.is_null() {} else {
            __assert_fail(
                b"value != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                820 as ::core::ffi::c_uint,
                b"int flecs_ir_component_end(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut val: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
    if flecs_ir_value_to(vm, val, (*ti).component, value, ti) != 0 {
        flecs_expr_visit_error_(
            &raw mut (*(*vm).v.base.script).pub_0,
            (*node).expr as *const ::core::ffi::c_void,
            b"failed to write to output\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut src: ecs_entity_t = flecs_script_get_src(
        (*v).world,
        (*(*v).entity).eval,
        id,
    );
    if src == 0 {
        flecs_script_eval_error_(
            &raw mut (*vm).v,
            node as *const ecs_script_node_t,
            b"cannot set component '%s' on invalid entity\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).id.first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*desc).needs_set as ::core::ffi::c_int != 0
        || (*desc).ti.is_null() && (*ti).hooks.on_replace.is_some()
    {
        ecs_set_id(
            (*v).world,
            src,
            id,
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                flecs_signed_size_t__ != 0,
                (*ti).size < 0 as ecs_size_t,
                (*ti).size as uint64_t,
                b"illegal conversion from value ((ti->size)) to type size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as size_t,
            value,
        );
    } else {
        let mut dst: *mut ::core::ffi::c_void = ecs_ensure_id(
            (*v).world,
            src,
            id,
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                flecs_signed_size_t__ != 0,
                (*ti).size < 0 as ecs_size_t,
                (*ti).size as uint64_t,
                b"illegal conversion from value ((ti->size)) to type size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as size_t,
        );
        flecs_type_info_move_dtor(dst, value, 1 as int32_t, ti);
        (*tmp).owned = false_0 != 0;
        ecs_modified_id((*v).world, src, id);
    }
    flecs_script_track_component(v, (*desc).component_slot, id);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_with_tag(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut id: ecs_id_t = 0;
    if flecs_ir_id_get(vm, flecs_ir_id_desc(vm, (*op).a), (*op).node, &raw mut id) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_script_eval_with_tag_id(
        &raw mut (*vm).v,
        (*op).node as *const ecs_script_tag_t,
        id,
    );
}
unsafe extern "C" fn flecs_ir_with_component_begin(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut desc: *const ecs_script_ir_id_t = flecs_ir_id_desc(vm, (*op).a);
    let mut node: *const ecs_script_component_t = (*op).node
        as *const ecs_script_component_t;
    let mut id: ecs_id_t = 0;
    if flecs_ir_id_get(vm, desc, node as *const ::core::ffi::c_void, &raw mut id) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut ti: *const ecs_type_info_t = (*desc).ti;
    if ti.is_null() {
        ti = flecs_script_get_type_info(v, node as *const ::core::ffi::c_void, id);
    }
    let mut value: *mut ecs_value_t = flecs_script_with_append(v, ti);
    (*value).type_0 = id as ecs_entity_t;
    (*value).ptr = NULL;
    if (*op).b == -(1 as int32_t) {
        return 0 as ::core::ffi::c_int;
    }
    if ti.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_ir_init_type_check(vm, desc, node, ti) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*value).ptr = flecs_stack_alloc(
        &raw mut (*(*v).r).stack,
        (*ti).size,
        (*ti).alignment,
    );
    flecs_type_info_ctor((*value).ptr, 1 as int32_t, ti);
    if (*node).id.interface != 0
        && flecs_script_template_ref_apply((*v).world, (*v).id_ref, ti, (*value).ptr)
            != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut tmp: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
    (*tmp).value.type_0 = (*ti).component;
    (*tmp).value.ptr = (*value).ptr;
    (*tmp).ti = ti;
    (*tmp).owned = false_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_with_component_end(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut node: *const ecs_script_component_t = (*op).node
        as *const ecs_script_component_t;
    let mut tmp: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).c) as isize) as *mut ecs_script_ir_reg_t;
    let mut ti: *const ecs_type_info_t = (*tmp).ti;
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            921 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                921 as ::core::ffi::c_uint,
                b"int flecs_ir_with_component_end(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut with_value: *mut ecs_value_t = &raw mut (*((ecs_vec_last
        as unsafe extern "C" fn(
            *const ecs_vec_t,
            ecs_size_t,
        ) -> *mut ::core::ffi::c_void)(
        &raw mut (*(*v).r).with,
        ::core::mem::size_of::<ecs_script_with_value_t>() as ecs_size_t,
    ) as *mut ecs_script_with_value_t))
        .value;
    let mut val: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
    if flecs_ir_value_to(vm, val, (*ti).component, (*with_value).ptr, ti) != 0 {
        flecs_expr_visit_error_(
            &raw mut (*(*vm).v.base.script).pub_0,
            (*node).expr as *const ::core::ffi::c_void,
            b"failed to write to output\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_reg_to_i32(
    mut vm: *mut ecs_script_ir_vm_t,
    mut index: int32_t,
    mut out: *mut int32_t,
) -> ::core::ffi::c_int {
    let mut reg: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + index) as isize) as *mut ecs_script_ir_reg_t;
    if (*reg).value.type_0 == FLECS_IDecs_i32_tID_ {
        *out = *((*reg).value.ptr as *mut int32_t);
        return 0 as ::core::ffi::c_int;
    }
    let mut cur: ecs_meta_cursor_t = ecs_meta_cursor(
        (*vm).v.world,
        FLECS_IDecs_i32_tID_,
        out as *mut ::core::ffi::c_void,
    );
    return ecs_meta_set_value(&raw mut cur, &raw mut (*reg).value);
}
unsafe extern "C" fn flecs_ir_for_enter(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut state: *mut flecs_script_for_state_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut node: *mut ecs_script_for_t = (*op).node as uintptr_t
        as *mut ecs_script_for_t;
    let mut collection: *const ecs_value_t = ::core::ptr::null::<ecs_value_t>();
    flecs_script_for_prepare(v, node, state);
    if !(*node).expr.is_null() {
        collection = &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).a) as isize))
            .value;
    } else if flecs_ir_reg_to_i32(vm, (*op).a, &raw mut (*state).from) != 0 {
        flecs_expr_visit_error_(
            &raw mut (*(*vm).v.base.script).pub_0,
            (*node).from as *const ::core::ffi::c_void,
            b"failed to write to output\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    } else if flecs_ir_reg_to_i32(vm, (*op).b, &raw mut (*state).count) != 0 {
        flecs_expr_visit_error_(
            &raw mut (*(*vm).v.base.script).pub_0,
            (*node).to as *const ::core::ffi::c_void,
            b"failed to write to output\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_script_for_init(v, node, state, collection) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*state).vars = (*v).vars;
    (*state).var_base = (*(*v).vars).vars.count;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*node).loop_var_count {
        let mut var: *mut ecs_script_var_t = flecs_ir_var_declare(vm);
        (*var).value.type_0 = (*state).var_types[i as usize];
        if i != (*state).elem_var
            || (*state).kind as ::core::ffi::c_uint
                == FlecsScriptForRange as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut ti: *const ecs_type_info_t = ecs_get_type_info(
                (*v).world,
                (*var).value.type_0 as ecs_id_t,
            );
            if ti.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    986 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !ti.is_null() {} else {
                    __assert_fail(
                        b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        986 as ::core::ffi::c_uint,
                        b"int flecs_ir_for_enter(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *, flecs_script_for_state_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*var).value.ptr = flecs_ir_var_alloc(vm, ti);
            (*var).type_info = ti;
            (*var).owned = true_0 != 0;
        }
        i += 1;
    }
    (*v).for_slot = (*node).for_slot;
    (*v).force = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_const_end(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut node: *const ecs_script_var_node_t = (*op).node
        as *const ecs_script_var_node_t;
    let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
    let mut type_0: ecs_entity_t = (*node).eval_type;
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1007 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1007 as ::core::ffi::c_uint,
                b"int flecs_ir_const_end(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *const ecs_type_info_t = (*op).imm.ptr as *const ecs_type_info_t;
    if ti.is_null() {
        ti = ecs_get_type_info((*v).world, type_0 as ecs_id_t);
    }
    if ti.is_null() {
        (*frame).state = 0 as int16_t;
        flecs_script_eval_error_(
            &raw mut (*vm).v,
            node as *const ecs_script_node_t,
            b"invalid type %s for variable '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    (*v).world,
                    0 as ecs_entity_t,
                    type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut reg: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    if (*op).b >= 0 as int32_t
        && (*op).b < ecs_vec_count(&raw mut (*(*v).state).computed)
    {
        let mut slot: *mut ecs_script_computed_t = ecs_vec_get(
            &raw mut (*(*v).state).computed,
            ::core::mem::size_of::<ecs_script_computed_t>() as ecs_size_t,
            (*op).b,
        ) as *mut ecs_script_computed_t;
        let mut src: *const ::core::ffi::c_void = (*reg).value.ptr;
        let mut tmp: *mut ::core::ffi::c_void = NULL;
        if (*reg).value.type_0 != type_0 {
            tmp = flecs_ir_var_alloc(vm, ti);
            if flecs_ir_value_to(vm, reg, type_0, tmp, ti) != 0 {
                (*frame).state = 0 as int16_t;
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    (*node).expr as *const ::core::ffi::c_void,
                    b"failed to write to output\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            src = tmp;
        }
        flecs_script_computed_store(v, slot, (*op).b, ti, src);
        if !tmp.is_null() && (*ti).hooks.dtor.is_some() {
            flecs_type_info_dtor(tmp, 1 as int32_t, ti);
        }
        (*frame).state = 0 as int16_t;
        flecs_script_const_var_init(
            flecs_ir_var_declare(vm),
            ti,
            type_0,
            (*slot).ptr,
            false_0 != 0,
        );
        return 0 as ::core::ffi::c_int;
    }
    let mut ptr: *mut ::core::ffi::c_void = flecs_ir_var_alloc(vm, ti);
    if (*reg).value.type_0 == type_0 && (*ti).hooks.copy.is_none()
        && (*ti).hooks.move_0.is_none()
    {
        if (*ti).size == 8 as ecs_size_t {
            memcpy(ptr, (*reg).value.ptr, 8 as ::core::ffi::c_int as size_t);
        } else if (*ti).size == 4 as ecs_size_t {
            memcpy(ptr, (*reg).value.ptr, 4 as ::core::ffi::c_int as size_t);
        } else if (*ti).size == 1 as ecs_size_t {
            *(ptr as *mut uint8_t) = *((*reg).value.ptr as *mut uint8_t);
        } else {
            memcpy(ptr, (*reg).value.ptr, (*ti).size as size_t);
        }
    } else if flecs_ir_value_to(vm, reg, type_0, ptr, ti) != 0 {
        flecs_expr_visit_error_(
            &raw mut (*(*vm).v.base.script).pub_0,
            (*node).expr as *const ::core::ffi::c_void,
            b"failed to write to output\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if (*ti).hooks.dtor.is_some() {
            flecs_type_info_dtor(ptr, 1 as int32_t, ti);
        }
        return -(1 as ::core::ffi::c_int);
    }
    (*frame).state = 0 as int16_t;
    flecs_script_const_var_init(flecs_ir_var_declare(vm), ti, type_0, ptr, true_0 != 0);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_annot(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut node: *const ecs_script_annot_t = (*op).node as *const ecs_script_annot_t;
    if (*op).flags as ::core::ffi::c_uint & EcsIrAnnotNoTarget != 0 {
        flecs_script_eval_error_(
            &raw mut (*vm).v,
            node as *const ecs_script_node_t,
            b"missing target for @%s annotation\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*op).flags as ::core::ffi::c_uint & EcsIrAnnotBadTarget != 0 {
        flecs_script_eval_error_(
            &raw mut (*vm).v,
            node as *const ecs_script_node_t,
            b"target of @%s annotation must be an entity or template\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let ref mut fresh14 = *(ecs_vec_append(
        (*(*v).r).allocator as *mut ecs_allocator_t,
        &raw mut (*(*v).r).annot,
        ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
    ) as *mut *mut ecs_script_annot_t)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh14 = node as uintptr_t as *mut ecs_script_annot_t;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_load_symbol(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut entity: ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    if entity != 0 && (*op).flags as ::core::ffi::c_uint & EcsIrIdDirect != 0 {
        *(flecs_ir_reg_out_raw(vm, op, dst) as *mut ecs_entity_t) = entity;
        return 0 as ::core::ffi::c_int;
    }
    flecs_ir_reg_out(vm, op, dst);
    return flecs_expr_identifier_set(
        &raw mut (*(*vm).v.base.script).pub_0,
        (*op).node as *const ecs_expr_identifier_t,
        entity,
        &raw mut (*dst).value,
    );
}
unsafe extern "C" fn flecs_ir_assign(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut node: *mut ecs_script_assign_t = (*op).node as uintptr_t
        as *mut ecs_script_assign_t;
    let mut reg: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(
        (*v).world,
        (*node).eval_type as ecs_id_t,
    );
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1126 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1126 as ::core::ffi::c_uint,
                b"int flecs_ir_assign(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src: *const ::core::ffi::c_void = (*reg).value.ptr;
    let mut tmp: *mut ::core::ffi::c_void = NULL;
    if (*reg).value.type_0 != (*node).eval_type {
        tmp = ecs_ptr_new_w_type_info((*v).world, ti);
        if flecs_ir_value_to(vm, reg, (*node).eval_type, tmp, ti) != 0 {
            flecs_expr_visit_error_(
                &raw mut (*(*vm).v.base.script).pub_0,
                (*node).expr as *const ::core::ffi::c_void,
                b"failed to evaluate expression for assignment to '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).name,
            );
            ecs_ptr_free_w_type_info((*v).world, ti, tmp);
            return -(1 as ::core::ffi::c_int);
        }
        src = tmp;
    }
    let mut result: ::core::ffi::c_int = flecs_script_assign_value(v, node, src);
    if !tmp.is_null() {
        ecs_ptr_free_w_type_info((*v).world, ti, tmp);
    }
    return result;
}
unsafe extern "C" fn flecs_ir_load_var(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_variable_t = (*op).node as *const ecs_expr_variable_t;
    let mut vars: *const ecs_script_vars_t = (*vm).v.vars;
    let mut var: *const ecs_script_var_t = ::core::ptr::null::<ecs_script_var_t>();
    if !vars.is_null() {
        let mut sp: int32_t = (*op).b;
        if sp >= (*vars).sp && sp - (*vars).sp < (*vars).vars.count {
            var = ((*vars).vars.array as *mut ecs_script_var_t)
                .offset((sp - (*vars).sp) as isize) as *mut ecs_script_var_t;
        } else {
            var = ecs_script_vars_from_sp(vars, sp);
        }
    }
    if var.is_null() || (*var).value.ptr.is_null() {
        flecs_expr_var_check(&raw mut (*(*vm).v.base.script).pub_0, node, var);
        return -(1 as ::core::ffi::c_int);
    }
    if !((*var).value.type_0 == (*node).node.type_0) {
        ecs_assert_log_(
            7 as int32_t,
            b"var->value.type == node->node.type\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1172 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*var).value.type_0 == (*node).node.type_0 {} else {
            __assert_fail(
                b"var->value.type == node->node.type\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1172 as ::core::ffi::c_uint,
                b"int flecs_ir_load_var(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_ir_reg_borrow(
        (*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)
            as *mut ecs_script_ir_reg_t,
        &raw const (*node).node,
        (*var).value.type_0,
        (*var).value.ptr,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_load_global(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_node_t = (*op).node as *const ecs_expr_node_t;
    let mut component: ecs_id_t = if (*op).flags as ::core::ffi::c_uint & EcsIrGlobalMut
        != 0
    {
        FLECS_IDEcsScriptMutVarID_ as ecs_id_t
    } else {
        FLECS_IDEcsScriptConstVarID_ as ecs_id_t
    };
    let mut ptr: *const EcsScriptConstVar = ecs_get_id(
        (*vm).v.world,
        (*op).imm.entity,
        component,
    ) as *const EcsScriptConstVar;
    let mut value: ecs_value_t = ecs_value_t {
        type_0: 0,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if !ptr.is_null() {
        value = (*ptr).value;
    } else {
        value = flecs_script_global_var_get(
            (*vm).v.world,
            (*op).imm.entity,
            ::core::ptr::null_mut::<ecs_id_t>(),
        );
    }
    if !(value.type_0 == (*node).type_0) {
        ecs_assert_log_(
            7 as int32_t,
            b"value.type == node->type\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1195 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if value.type_0 == (*node).type_0 {} else {
            __assert_fail(
                b"value.type == node->type\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1195 as ::core::ffi::c_uint,
                b"int flecs_ir_load_global(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if value.ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1196 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !value.ptr.is_null() {} else {
            __assert_fail(
                b"value.ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1196 as ::core::ffi::c_uint,
                b"int flecs_ir_load_global(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_ir_reg_borrow(
        (*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)
            as *mut ecs_script_ir_reg_t,
        node,
        value.type_0,
        value.ptr,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_element(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_element_t = (*op).node as *const ecs_expr_element_t;
    let mut kind: ecs_type_kind_t = EcsArrayType;
    if (*op).flags as ::core::ffi::c_uint & EcsIrElementMap != 0 {
        kind = EcsMapType;
    } else if (*op).flags as ::core::ffi::c_uint & EcsIrElementVector != 0 {
        kind = EcsVectorType;
    }
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if flecs_expr_element_get(
        &raw mut (*(*vm).v.base.script).pub_0,
        node,
        kind,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut ptr,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    flecs_ir_reg_borrow(
        (*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)
            as *mut ecs_script_ir_reg_t,
        &raw const (*node).node,
        (*node).node.type_0,
        ptr,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_component_get(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_element_t = (*op).node as *const ecs_expr_element_t;
    let mut ptr: *const ::core::ffi::c_void = flecs_expr_component_get(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw mut (*vm).v,
        node,
        *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value.ptr
            as *mut ecs_entity_t),
        (*op).imm.entity,
    );
    if ptr.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    flecs_ir_reg_borrow(
        (*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)
            as *mut ecs_script_ir_reg_t,
        &raw const (*node).node,
        (*node).node.type_0,
        ptr as uintptr_t as *mut ::core::ffi::c_void,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_has(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut entity: ecs_entity_t = *((*(*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut ecs_entity_t);
    let mut out: *mut bool = flecs_ir_reg_out_raw(vm, op, dst) as *mut bool;
    *out = flecs_expr_has_eval(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw mut (*vm).v,
        (*op).node as *const ecs_expr_has_t,
        entity,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_binary(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut left: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
    let mut right: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).c) as isize) as *mut ecs_script_ir_reg_t;
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
    }
    return flecs_expr_binary_eval(
        &raw mut (*(*vm).v.base.script).pub_0,
        node,
        &raw mut (*left).value,
        &raw mut (*right).value,
        out,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_i64(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: int64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut int64_t);
    let mut r: int64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut int64_t);
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        37 => {
            if r == 0 {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut int64_t) = l % r;
            return 0 as ::core::ffi::c_int;
        }
        38 => {
            *(out as *mut int64_t) = l & r;
            return 0 as ::core::ffi::c_int;
        }
        124 => {
            *(out as *mut int64_t) = l | r;
            return 0 as ::core::ffi::c_int;
        }
        136 => {
            *(out as *mut int64_t) = l << r;
            return 0 as ::core::ffi::c_int;
        }
        137 => {
            *(out as *mut int64_t) = l >> r;
            return 0 as ::core::ffi::c_int;
        }
        43 => {
            *(out as *mut int64_t) = l + r;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut int64_t) = l - r;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut int64_t) = l * r;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 0 as ::core::ffi::c_int != 0 {
                let mut fresh9: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh9 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<int64_t>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as int64_t) as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut int64_t) = l / r;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_i32(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: int32_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut int32_t);
    let mut r: int32_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut int32_t);
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        37 => {
            if r == 0 {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut int32_t) = l % r;
            return 0 as ::core::ffi::c_int;
        }
        38 => {
            *(out as *mut int32_t) = l & r;
            return 0 as ::core::ffi::c_int;
        }
        124 => {
            *(out as *mut int32_t) = l | r;
            return 0 as ::core::ffi::c_int;
        }
        136 => {
            *(out as *mut int32_t) = l << r;
            return 0 as ::core::ffi::c_int;
        }
        137 => {
            *(out as *mut int32_t) = l >> r;
            return 0 as ::core::ffi::c_int;
        }
        43 => {
            *(out as *mut int32_t) = l + r;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut int32_t) = l - r;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut int32_t) = l * r;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 0 as ::core::ffi::c_int != 0 {
                let mut fresh10: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh10 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<int32_t>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as int32_t) as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut int32_t) = l / r;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_f64(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: ::core::ffi::c_double = *((*(*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut ::core::ffi::c_double);
    let mut r: ::core::ffi::c_double = *((*(*vm)
        .regs
        .offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut ::core::ffi::c_double);
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        43 => {
            *(out as *mut ::core::ffi::c_double) = l + r;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut ::core::ffi::c_double) = l - r;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut ::core::ffi::c_double) = l * r;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 1 as ::core::ffi::c_int != 0 {
                let mut fresh3: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh3 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_double>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut ::core::ffi::c_double) = l / r;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_f32(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: ::core::ffi::c_float = *((*(*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut ::core::ffi::c_float);
    let mut r: ::core::ffi::c_float = *((*(*vm)
        .regs
        .offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut ::core::ffi::c_float);
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        43 => {
            *(out as *mut ::core::ffi::c_float) = l + r;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut ::core::ffi::c_float) = l - r;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut ::core::ffi::c_float) = l * r;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 1 as ::core::ffi::c_int != 0 {
                let mut fresh4: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh4 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_float>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as ::core::ffi::c_int as ::core::ffi::c_float)
                    as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut ::core::ffi::c_float) = l / r;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_i8(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: int64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut int8_t) as int64_t;
    let mut r: int64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut int8_t) as int64_t;
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        37 => {
            if r == 0 {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut int8_t) = (l % r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        38 => {
            *(out as *mut int8_t) = (l & r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        124 => {
            *(out as *mut int8_t) = (l | r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        136 => {
            *(out as *mut int8_t) = (l << r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        137 => {
            *(out as *mut int8_t) = (l >> r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        43 => {
            *(out as *mut int8_t) = (l + r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut int8_t) = (l - r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut int8_t) = (l * r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 0 as ::core::ffi::c_int != 0 {
                let mut fresh12: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh12 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<int64_t>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as int64_t) as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut int8_t) = (l / r) as int8_t;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_i16(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: int64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut int16_t) as int64_t;
    let mut r: int64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut int16_t) as int64_t;
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        37 => {
            if r == 0 {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut int16_t) = (l % r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        38 => {
            *(out as *mut int16_t) = (l & r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        124 => {
            *(out as *mut int16_t) = (l | r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        136 => {
            *(out as *mut int16_t) = (l << r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        137 => {
            *(out as *mut int16_t) = (l >> r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        43 => {
            *(out as *mut int16_t) = (l + r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut int16_t) = (l - r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut int16_t) = (l * r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 0 as ::core::ffi::c_int != 0 {
                let mut fresh11: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh11 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<int64_t>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as int64_t) as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut int16_t) = (l / r) as int16_t;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_u8(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: uint64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut uint8_t) as uint64_t;
    let mut r: uint64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut uint8_t) as uint64_t;
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        37 => {
            if r == 0 {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut uint8_t) = l.wrapping_rem(r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        38 => {
            *(out as *mut uint8_t) = (l & r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        124 => {
            *(out as *mut uint8_t) = (l | r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        136 => {
            *(out as *mut uint8_t) = (l << r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        137 => {
            *(out as *mut uint8_t) = (l >> r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        43 => {
            *(out as *mut uint8_t) = l.wrapping_add(r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut uint8_t) = l.wrapping_sub(r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut uint8_t) = l.wrapping_mul(r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 0 as ::core::ffi::c_int != 0 {
                let mut fresh8: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh8 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<uint64_t>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as uint64_t) as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut uint8_t) = l.wrapping_div(r) as uint8_t;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_u16(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: uint64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut uint16_t) as uint64_t;
    let mut r: uint64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut uint16_t) as uint64_t;
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        37 => {
            if r == 0 {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut uint16_t) = l.wrapping_rem(r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        38 => {
            *(out as *mut uint16_t) = (l & r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        124 => {
            *(out as *mut uint16_t) = (l | r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        136 => {
            *(out as *mut uint16_t) = (l << r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        137 => {
            *(out as *mut uint16_t) = (l >> r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        43 => {
            *(out as *mut uint16_t) = l.wrapping_add(r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut uint16_t) = l.wrapping_sub(r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut uint16_t) = l.wrapping_mul(r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 0 as ::core::ffi::c_int != 0 {
                let mut fresh7: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh7 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<uint64_t>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as uint64_t) as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut uint16_t) = l.wrapping_div(r) as uint16_t;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_u32(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: uint64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut uint32_t) as uint64_t;
    let mut r: uint64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut uint32_t) as uint64_t;
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        37 => {
            if r == 0 {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut uint32_t) = l.wrapping_rem(r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        38 => {
            *(out as *mut uint32_t) = (l & r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        124 => {
            *(out as *mut uint32_t) = (l | r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        136 => {
            *(out as *mut uint32_t) = (l << r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        137 => {
            *(out as *mut uint32_t) = (l >> r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        43 => {
            *(out as *mut uint32_t) = l.wrapping_add(r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut uint32_t) = l.wrapping_sub(r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut uint32_t) = l.wrapping_mul(r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 0 as ::core::ffi::c_int != 0 {
                let mut fresh6: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh6 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<uint64_t>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as uint64_t) as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut uint32_t) = l.wrapping_div(r) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_binary_u64(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_binary_t = (*op).node as *const ecs_expr_binary_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut l: uint64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize))
        .value
        .ptr as *mut uint64_t);
    let mut r: uint64_t = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize))
        .value
        .ptr as *mut uint64_t);
    let mut operator: ecs_token_kind_t = ((*op).flags as ::core::ffi::c_uint
        & !EcsIrBinaryInPlace) as ecs_token_kind_t;
    let mut out: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*op).flags as ::core::ffi::c_uint & EcsIrBinaryInPlace != 0 {
        out = (*dst).value.ptr;
        (*dst).value.type_0 = (*node).node.type_0;
        (*dst).ti = (*node).node.type_info;
    } else {
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + 8 as int32_t <= (*vm).scratch.size {
            out = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void;
            (*vm).scratch.top = top + 8 as int32_t;
            (*dst).value.ptr = out;
            (*dst).value.type_0 = (*node).node.type_0;
            (*dst).ti = (*node).node.type_info;
            (*dst).storage = out;
            (*dst).owned = true_0 != 0;
        } else {
            out = flecs_ir_reg_alloc_raw(vm, dst, (*node).node.type_info);
        }
    }
    match operator as ::core::ffi::c_uint {
        37 => {
            if r == 0 {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut uint64_t) = l.wrapping_rem(r);
            return 0 as ::core::ffi::c_int;
        }
        38 => {
            *(out as *mut uint64_t) = l & r;
            return 0 as ::core::ffi::c_int;
        }
        124 => {
            *(out as *mut uint64_t) = l | r;
            return 0 as ::core::ffi::c_int;
        }
        136 => {
            *(out as *mut uint64_t) = l << r;
            return 0 as ::core::ffi::c_int;
        }
        137 => {
            *(out as *mut uint64_t) = l >> r;
            return 0 as ::core::ffi::c_int;
        }
        43 => {
            *(out as *mut uint64_t) = l.wrapping_add(r);
            return 0 as ::core::ffi::c_int;
        }
        45 => {
            *(out as *mut uint64_t) = l.wrapping_sub(r);
            return 0 as ::core::ffi::c_int;
        }
        42 => {
            *(out as *mut uint64_t) = l.wrapping_mul(r);
            return 0 as ::core::ffi::c_int;
        }
        47 => {
            if if 0 as ::core::ffi::c_int != 0 {
                let mut fresh5: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                (memcmp(
                    &raw mut r as *const ::core::ffi::c_void,
                    &raw mut fresh5 as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<uint64_t>(),
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                (r == 0 as uint64_t) as ::core::ffi::c_int
            } != 0
            {
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    node as *const ::core::ffi::c_void,
                    b"division by zero\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            *(out as *mut uint64_t) = l.wrapping_div(r);
            return 0 as ::core::ffi::c_int;
        }
        128 => {
            *(out as *mut bool) = l == r;
            return 0 as ::core::ffi::c_int;
        }
        129 => {
            *(out as *mut bool) = l != r;
            return 0 as ::core::ffi::c_int;
        }
        62 => {
            *(out as *mut bool) = l > r;
            return 0 as ::core::ffi::c_int;
        }
        130 => {
            *(out as *mut bool) = l >= r;
            return 0 as ::core::ffi::c_int;
        }
        60 => {
            *(out as *mut bool) = l < r;
            return 0 as ::core::ffi::c_int;
        }
        131 => {
            *(out as *mut bool) = l <= r;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    let mut out_value: ecs_value_t = ecs_value_t {
        type_0: (*node).node.type_0,
        ptr: out,
    };
    return flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value,
        &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value,
        &raw mut out_value,
        operator,
    );
}
unsafe extern "C" fn flecs_ir_cast_number(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut src: *const ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
    let mut out: *mut ::core::ffi::c_void = flecs_ir_reg_out_raw(vm, op, dst);
    (*op).imm.cast.expect("non-null function pointer")(out, (*src).value.ptr);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_cast(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_cast_t = (*op).node as *const ecs_expr_cast_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut src: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
    flecs_ir_reg_out(vm, op, dst);
    let mut expr: ecs_expr_value_t = ecs_expr_value_t {
        value: (*src).value,
        type_info: (*src).ti,
        owned: (*src).owned,
    };
    if flecs_value_copy_to((*vm).v.world, &raw mut (*dst).value, &raw mut expr) != 0 {
        flecs_expr_visit_error_(
            &raw mut (*(*vm).v.base.script).pub_0,
            node as *const ::core::ffi::c_void,
            b"failed to cast value\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_template_ref(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut ref_0: *mut ecs_script_template_ref_t = flecs_ir_reg_out(vm, op, dst)
        as *mut ecs_script_template_ref_t;
    let mut tmpl: ecs_entity_t = (*op).imm.entity;
    let mut value: *mut ::core::ffi::c_void = NULL;
    if (*op).flags as ::core::ffi::c_uint & EcsIrTemplateRefVar != 0 {
        let mut src_ref: *const ecs_script_template_ref_t = (*(*vm)
            .regs
            .offset(((*vm).reg_base + (*op).b) as isize))
            .value
            .ptr as *const ecs_script_template_ref_t;
        value = flecs_expr_template_ref_value(
            &raw mut (*(*v).base.script).pub_0,
            (*op).node as *const ecs_expr_function_t,
            src_ref,
        );
        if value.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        tmpl = (*src_ref).type_0;
    } else if (*op).b != -(1 as int32_t) {
        let mut src: *mut ecs_script_ir_reg_t = (*vm)
            .regs
            .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
        if (*src).ti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"src->ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1422 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(*src).ti.is_null() {} else {
                __assert_fail(
                    b"src->ti != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1422 as ::core::ffi::c_uint,
                    b"int flecs_ir_template_ref(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*(*src).ti).component == tmpl) {
            ecs_assert_log_(
                7 as int32_t,
                b"src->ti->component == tmpl\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1423 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*(*src).ti).component == tmpl {} else {
                __assert_fail(
                    b"src->ti->component == tmpl\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1423 as ::core::ffi::c_uint,
                    b"int flecs_ir_template_ref(ecs_script_ir_vm_t *, const ecs_script_ir_op_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        value = ecs_ptr_new((*v).world, tmpl);
        ecs_ptr_copy_w_type_info((*v).world, (*src).ti, value, (*src).value.ptr);
    }
    flecs_script_template_ref_set((*v).world, ref_0, tmpl, value);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_call(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_function_t = (*op).node as *const ecs_expr_function_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    flecs_ir_reg_out(vm, op, dst);
    let mut i: int32_t = 0;
    let mut count: int32_t = (*op).c;
    let mut argv: *mut ecs_value_t = ::core::ptr::null_mut::<ecs_value_t>();
    if count != 0 {
        let mut size: int32_t = count * ::core::mem::size_of::<ecs_value_t>() as int32_t;
        let mut top: int32_t = (*vm).scratch.top + 7 as int32_t & !(7 as int32_t);
        if top + size <= (*vm).scratch.size {
            argv = (*vm).scratch.data.offset(top as isize) as *mut ::core::ffi::c_void
                as *mut ecs_value_t;
            (*vm).scratch.top = top + size;
        } else {
            argv = flecs_ir_arena_alloc(vm, &raw mut (*vm).scratch, size, 8 as int32_t)
                as *mut ecs_value_t;
        }
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            *argv.offset(i as isize) = (*(*vm)
                .regs
                .offset(((*vm).reg_base + ((*op).b + i)) as isize))
                .value;
            i += 1;
        }
    }
    return flecs_expr_function_call(
        &raw mut (*(*vm).v.base.script).pub_0,
        node,
        if (*op).flags as ::core::ffi::c_uint & EcsIrCallMethod != 0 {
            count - 1 as int32_t
        } else {
            count
        },
        argv,
        &raw mut (*dst).value,
    );
}
#[inline]
unsafe extern "C" fn flecs_ir_init_check(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut error_node: *const ::core::ffi::c_void,
    mut dst: *mut ecs_script_ir_reg_t,
    mut ti: *const ecs_type_info_t,
) -> ::core::ffi::c_int {
    return flecs_expr_initializer_check(
        &raw mut (*(*vm).v.base.script).pub_0,
        error_node,
        (*ti).component,
        flecs_ito_(
            ::core::mem::size_of::<uintptr_t>() as size_t,
            flecs_signed_uintptr_t__ != 0,
            (*op).b < 0 as int32_t,
            (*op).b as uint64_t,
            b"illegal conversion from value (op->b) to type uintptr_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as uintptr_t,
        (*ti).size,
        if !(*dst).ti.is_null() {
            flecs_ito_(
                ::core::mem::size_of::<uintptr_t>() as size_t,
                flecs_signed_uintptr_t__ != 0,
                false_0 != 0,
                (*(*dst).ti).size as uint64_t,
                b"illegal conversion from value (dst->ti->size) to type uintptr_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as uintptr_t
        } else {
            UINTPTR_MAX as uintptr_t
        },
    );
}
unsafe extern "C" fn flecs_ir_init_const(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_node_t = (*op).node as *const ecs_expr_node_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut ti: *const ecs_type_info_t = (*node).type_info;
    if flecs_ir_init_check(vm, op, node as *const ::core::ffi::c_void, dst, ti) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut ptr: *mut ::core::ffi::c_void = ((*dst).value.ptr as uintptr_t)
        .wrapping_add((*op).b as uintptr_t) as *mut ::core::ffi::c_void;
    if (*ti).hooks.copy.is_none() {
        memcpy(ptr, (*op).imm.ptr, (*ti).size as size_t);
    } else {
        ecs_ptr_copy_w_type_info((*vm).v.world, ti, ptr, (*op).imm.ptr);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_init_assign(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_node_t = (*op).node as *const ecs_expr_node_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut src: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).c) as isize) as *mut ecs_script_ir_reg_t;
    let mut ti: *const ecs_type_info_t = (*node).type_info;
    if flecs_ir_init_check(vm, op, (*op).imm.ptr, dst, ti) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut ptr: *mut ::core::ffi::c_void = ((*dst).value.ptr as uintptr_t)
        .wrapping_add((*op).b as uintptr_t) as *mut ::core::ffi::c_void;
    if (*src).owned {
        if (*ti).hooks.move_dtor.is_none() {
            memcpy(ptr, (*src).value.ptr, (*ti).size as size_t);
        } else {
            flecs_type_info_move_dtor(ptr, (*src).value.ptr, 1 as int32_t, ti);
        }
        (*src).owned = false_0 != 0;
    } else if (*ti).hooks.copy.is_none() {
        memcpy(ptr, (*src).value.ptr, (*ti).size as size_t);
    } else {
        flecs_type_info_copy(ptr, (*src).value.ptr, 1 as int32_t, ti);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_init_swizzle(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut swizzle: *const ecs_expr_swizzle_t = (*op).imm.ptr
        as *const ecs_expr_swizzle_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut left: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).c) as isize) as *mut ecs_script_ir_reg_t;
    let mut size: ecs_size_t = (*swizzle).elem_size;
    let mut dst_size: uintptr_t = if !(*dst).ti.is_null() {
        flecs_ito_(
            ::core::mem::size_of::<uintptr_t>() as size_t,
            flecs_signed_uintptr_t__ != 0,
            false_0 != 0,
            (*(*dst).ti).size as uint64_t,
            b"illegal conversion from value (dst->ti->size) to type uintptr_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as uintptr_t
    } else {
        UINTPTR_MAX as uintptr_t
    };
    let mut s: int32_t = 0;
    s = 0 as ::core::ffi::c_int as int32_t;
    while s < (*swizzle).count {
        let mut offset: uintptr_t = (flecs_ito_(
            ::core::mem::size_of::<uintptr_t>() as size_t,
            flecs_signed_uintptr_t__ != 0,
            (*op).b < 0 as int32_t,
            (*op).b as uint64_t,
            b"illegal conversion from value (op->b) to type uintptr_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as uintptr_t)
            .wrapping_add((*swizzle).dst[s as usize] as uintptr_t);
        if flecs_expr_initializer_check(
            &raw mut (*(*vm).v.base.script).pub_0,
            (*op).node,
            (*swizzle).node.type_0,
            offset,
            size,
            dst_size,
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        memcpy(
            ((*dst).value.ptr as uintptr_t).wrapping_add(offset)
                as *mut ::core::ffi::c_void,
            ((*left).value.ptr as uintptr_t)
                .wrapping_add((*swizzle).src[s as usize] as uintptr_t)
                as *mut ::core::ffi::c_void,
            size as size_t,
        );
        s += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_cursor(
    mut vm: *mut ecs_script_ir_vm_t,
) -> *mut ecs_meta_cursor_t {
    if !(ecs_vec_count(&raw mut (*vm).cursors) > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_vec_count(&vm->cursors) > 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1556 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_vec_count(&raw mut (*vm).cursors) > 0 as int32_t {} else {
            __assert_fail(
                b"ecs_vec_count(&vm->cursors) > 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1556 as ::core::ffi::c_uint,
                b"ecs_meta_cursor_t *flecs_ir_cursor(ecs_script_ir_vm_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_vec_last(
        &raw mut (*vm).cursors,
        ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t,
    ) as *mut ecs_meta_cursor_t;
}
unsafe extern "C" fn flecs_ir_str_format(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut expr: *const ecs_expr_node_t = (*op).node as *const ecs_expr_node_t;
    let mut format: *const ecs_expr_format_t = (*op).imm.ptr as *const ecs_expr_format_t;
    let mut value: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut width: int32_t = 0 as int32_t;
    let mut precision: int32_t = -(1 as int32_t);
    if (*op).b != -(1 as int32_t) {
        width = *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value.ptr
            as *mut int32_t);
    }
    if (*op).c != -(1 as int32_t) {
        precision = *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value.ptr
            as *mut int32_t);
    }
    let mut buf: *mut ecs_strbuf_t = ecs_vec_last(
        &raw mut (*vm).strbufs,
        ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
    ) as *mut ecs_strbuf_t;
    return flecs_expr_format_value(
        &raw mut (*(*vm).v.base.script).pub_0,
        expr,
        &raw mut (*value).value,
        format,
        width,
        precision,
        buf,
    );
}
unsafe extern "C" fn flecs_ir_range(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_range_t = (*op).node as *const ecs_expr_range_t;
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut out: *mut ::core::ffi::c_void = flecs_ir_reg_out(vm, op, dst);
    return flecs_expr_range_eval(
        (*vm).v.world,
        (*node).node.type_0,
        *((*(*vm).regs.offset(((*vm).reg_base + (*op).b) as isize)).value.ptr
            as *mut int32_t),
        *((*(*vm).regs.offset(((*vm).reg_base + (*op).c) as isize)).value.ptr
            as *mut int32_t),
        out,
    );
}
unsafe extern "C" fn flecs_ir_match_cmp(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut node: *const ecs_expr_match_t = (*op).node as *const ecs_expr_match_t;
    let mut value: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut compare: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).b) as isize) as *mut ecs_script_ir_reg_t;
    let mut result: bool = false_0 != 0;
    let mut out: ecs_value_t = ecs_value_t {
        type_0: FLECS_IDecs_bool_tID_,
        ptr: &raw mut result as *mut ::core::ffi::c_void,
    };
    if flecs_value_binary(
        &raw mut (*(*vm).v.base.script).pub_0,
        &raw const (*node).node,
        &raw mut (*value).value,
        &raw mut (*compare).value,
        &raw mut out,
        EcsTokEq,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*vm).cond = result;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_script(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut dst: *mut ecs_script_ir_reg_t = (*vm)
        .regs
        .offset(((*vm).reg_base + (*op).a) as isize) as *mut ecs_script_ir_reg_t;
    let mut out: *mut ::core::ffi::c_void = flecs_ir_reg_out(vm, op, dst);
    *(out as *mut ecs_entity_t) = flecs_expr_script_new(
        (*vm).v.world,
        (*op).imm.ptr as *mut ecs_script_t,
    );
    (*dst).value.type_0 = FLECS_IDecs_entity_tID_;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_await_launch(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut call: *mut ecs_expr_function_t = flecs_script_await_call(
        &raw mut (*vm).v,
        (*op).node as *const ecs_script_node_t,
        (*op).imm.ptr as *mut ecs_expr_node_t,
    );
    if call.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut i: int32_t = 0;
    let mut count: int32_t = (*op).b;
    let mut argv: *mut ecs_value_t = if count != 0 {
        alloca_allocations
            .push(
                ::std::vec::from_elem(
                    0,
                    (::core::mem::size_of::<ecs_value_t>() as ecs_size_t
                        * count as ecs_size_t) as size_t as usize,
                ),
            );
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ecs_value_t
    } else {
        ::core::ptr::null_mut::<ecs_value_t>()
    };
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        *argv.offset(i as isize) = (*(*vm)
            .regs
            .offset(((*vm).reg_base + ((*op).a + i)) as isize))
            .value;
        i += 1;
    }
    flecs_script_await_launch((*vm).v.world, &raw mut (*vm).async_0, call, argv);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_await_poll(
    mut vm: *mut ecs_script_ir_vm_t,
    mut op: *const ecs_script_ir_op_t,
    mut suspended: *mut bool,
) -> ::core::ffi::c_int {
    let mut future: *mut ecs_script_future_t = ::core::ptr::null_mut::<
        ecs_script_future_t,
    >();
    let mut result: ::core::ffi::c_int = flecs_script_await_poll(
        &raw mut (*vm).v,
        &raw mut (*vm).async_0,
        (*op).node as *const ecs_script_node_t,
        &raw mut future,
    );
    *suspended = result == 1 as ::core::ffi::c_int;
    if result != 0 {
        return if result == 1 as ::core::ffi::c_int {
            0 as ::core::ffi::c_int
        } else {
            -(1 as ::core::ffi::c_int)
        };
    }
    if (*op).flags as ::core::ffi::c_uint & EcsIrAwaitVar != 0 {
        let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
        let mut value: *const ecs_value_t = &raw mut (*future).value;
        let mut var: *mut ecs_script_var_t = ecs_script_vars_declare(
            (*v).vars,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        let mut ti: *const ecs_type_info_t = ecs_get_type_info(
            (*v).world,
            (*value).type_0 as ecs_id_t,
        );
        (*var).value.type_0 = (*value).type_0;
        (*var).value.ptr = flecs_ir_var_alloc(vm, ti);
        (*var).type_info = ti;
        (*var).owned = true_0 != 0;
        ecs_ptr_copy((*v).world, (*value).type_0, (*var).value.ptr, (*value).ptr);
    }
    ecs_script_future_release(future);
    return result;
}
unsafe extern "C" fn flecs_ir_try_catch(
    mut vm: *mut ecs_script_ir_vm_t,
    mut frame: *mut ecs_script_ir_frame_t,
) -> bool {
    if (*frame).kind as ::core::ffi::c_int != EcsIrFrameTry as ::core::ffi::c_int
        || (*frame).state as ::core::ffi::c_int != 1 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    let mut op: *const ecs_script_ir_op_t = (*vm).ops.offset((*frame).pc as isize)
        as *const ecs_script_ir_op_t;
    let mut i: int32_t = flecs_script_catch(
        &raw mut (*vm).v,
        &raw mut (*vm).async_0,
        (*op).node as *const ecs_script_try_t,
    );
    if i == -(1 as int32_t) {
        return false_0 != 0;
    }
    (*frame).state = 2 as int16_t;
    (*vm).pc = *(ecs_vec_get(
        &raw const (*(*vm).ir).catches,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        (*op).a + i,
    ) as *mut int32_t)
        .offset(0 as ::core::ffi::c_int as isize);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_ir_unwind(
    mut vm: *mut ecs_script_ir_vm_t,
    mut base: int32_t,
) -> bool {
    while (*vm).frame_count > base {
        let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
        if flecs_ir_try_catch(vm, frame) {
            return true_0 != 0;
        }
        if (*frame).kind as ::core::ffi::c_int == EcsIrFrameBlock as ::core::ffi::c_int {
            return false_0 != 0;
        }
        flecs_ir_frame_leave(vm, frame);
        (*vm).frame_count -= 1;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_ir_continue(mut vm: *mut ecs_script_ir_vm_t) -> bool {
    let mut i: int32_t = 0;
    i = (*vm).frame_count - 1 as int32_t;
    while i >= 0 as int32_t {
        let mut kind: int16_t = (*flecs_ir_frame_at(vm, i)).kind;
        if kind as ::core::ffi::c_int == EcsIrFrameFor as ::core::ffi::c_int
            || kind as ::core::ffi::c_int == EcsIrFrameWhile as ::core::ffi::c_int
        {
            break;
        }
        if kind as ::core::ffi::c_int == EcsIrFrameBlock as ::core::ffi::c_int {
            return false_0 != 0;
        }
        i -= 1;
    }
    if i < 0 as int32_t {
        return false_0 != 0;
    }
    while (*vm).frame_count > i + 1 as int32_t {
        let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
        flecs_ir_frame_leave(vm, frame);
        (*vm).frame_count -= 1;
    }
    (*vm).pc = (*flecs_ir_frame_at(vm, i)).pc;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_ir_run_nested(
    mut vm: *mut ecs_script_ir_vm_t,
    mut entry_index: int32_t,
    mut out: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut entries: *const ecs_script_ir_entry_t = ecs_vec_first(
        &raw const (*(*vm).ir).entries,
    ) as *const ecs_script_ir_entry_t;
    let mut current: *const ecs_script_ir_entry_t = entries.offset((*vm).entry as isize)
        as *const ecs_script_ir_entry_t;
    let mut entry: *const ecs_script_ir_entry_t = entries.offset(entry_index as isize)
        as *const ecs_script_ir_entry_t;
    let mut base: int32_t = (*vm).frame_count;
    let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
        vm,
        EcsIrFrameBlock,
        (*vm).pc,
    );
    (*frame).u.block.reg_base = (*vm).reg_base;
    (*frame).u.block.entry = (*vm).entry;
    (*frame).u.block.vars = false_0 != 0;
    (*vm).reg_base += (*current).reg_count;
    flecs_ir_regs_ensure(vm, (*vm).reg_base + (*entry).reg_count);
    (*vm).entry = entry_index;
    (*vm).pc = (*entry).pc;
    (*vm).last_entity = 0 as ecs_entity_t;
    let mut status: flecs_script_run_status_t = flecs_ir_exec(vm, base);
    if !((*vm).frame_count == base) {
        ecs_assert_log_(
            7 as int32_t,
            b"vm->frame_count == base\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1769 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*vm).frame_count == base {} else {
            __assert_fail(
                b"vm->frame_count == base\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1769 as ::core::ffi::c_uint,
                b"int flecs_ir_run_nested(ecs_script_ir_vm_t *, int32_t, ecs_entity_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if status as ::core::ffi::c_uint
        != FlecsScriptRunDone as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return -(1 as ::core::ffi::c_int);
    }
    *out = (*vm).last_entity;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ir_block_pop(mut vm: *mut ecs_script_ir_vm_t) {
    let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
    if !((*frame).kind as ::core::ffi::c_int == EcsIrFrameBlock as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"frame->kind == EcsIrFrameBlock\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1782 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*frame).kind as ::core::ffi::c_int == EcsIrFrameBlock as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"frame->kind == EcsIrFrameBlock\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1782 as ::core::ffi::c_uint,
                b"void flecs_ir_block_pop(ecs_script_ir_vm_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_ir_block_leave(vm, frame);
    (*vm).pc = (*frame).pc;
    (*vm).reg_base = (*frame).u.block.reg_base;
    (*vm).entry = (*frame).u.block.entry;
    (*vm).frame_count -= 1;
}
unsafe extern "C" fn flecs_ir_exec(
    mut vm: *mut ecs_script_ir_vm_t,
    mut base: int32_t,
) -> flecs_script_run_status_t {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    let mut ops: *const ecs_script_ir_op_t = (*vm).ops;
    while (*vm).frame_count > base {
        let fresh0 = (*vm).pc;
        (*vm).pc = (*vm).pc + 1;
        let mut pc: int32_t = fresh0;
        let mut op: *const ecs_script_ir_op_t = ops.offset(pc as isize)
            as *const ecs_script_ir_op_t;
        let mut res: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut current_block_272: u64;
        match (*op).kind as ecs_script_ir_op_kind_t as ::core::ffi::c_uint {
            0 | 94 => {
                if (*op).kind as ::core::ffi::c_int == EcsIrReturn as ::core::ffi::c_int
                {
                    let mut reg: *mut ecs_script_ir_reg_t = (*vm)
                        .regs
                        .offset(((*vm).reg_base + (*op).a) as isize)
                        as *mut ecs_script_ir_reg_t;
                    let mut result: *mut ecs_value_t = (*vm).result;
                    if !result.is_null() {
                        if flecs_ir_value_to(
                            vm,
                            reg,
                            (*result).type_0,
                            (*result).ptr,
                            ecs_get_type_info((*v).world, (*result).type_0 as ecs_id_t),
                        ) != 0
                        {
                            flecs_expr_visit_error_(
                                &raw mut (*(*vm).v.base.script).pub_0,
                                (*((*op).node as *const ecs_script_function_node_t))
                                    .return_expr as *const ::core::ffi::c_void,
                                b"failed to write to output\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            res = -(1 as ::core::ffi::c_int);
                            current_block_272 = 789622918792373940;
                        } else {
                            current_block_272 = 13513818773234778473;
                        }
                    } else {
                        current_block_272 = 13513818773234778473;
                    }
                    match current_block_272 {
                        789622918792373940 => {}
                        _ => {
                            flecs_ir_expr_end(vm);
                            current_block_272 = 1917311967535052937;
                        }
                    }
                } else {
                    current_block_272 = 1917311967535052937;
                }
                match current_block_272 {
                    789622918792373940 => {}
                    _ => {
                        while (*vm).frame_count > base + 1 as int32_t {
                            let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(
                                vm,
                            );
                            flecs_ir_frame_leave(vm, frame);
                            (*vm).frame_count -= 1;
                        }
                        flecs_ir_block_pop(vm);
                        return FlecsScriptRunDone;
                    }
                }
            }
            2 => {
                (*vm).pc = (*op).a;
            }
            4 => {
                if (*v).script_entity != 0
                    && !ecs_is_alive((*v).world, (*v).script_entity)
                {
                    flecs_ir_unwind(vm, base);
                    flecs_ir_block_pop(vm);
                    return FlecsScriptRunError;
                }
                if !flecs_ir_stmt_runs(vm, op) {
                    if (*vm).dirty {
                        flecs_ir_mark(vm, -pc - 1 as int32_t);
                    } else {
                        *(ecs_vec_append(
                            ::core::ptr::null_mut::<ecs_allocator_t>(),
                            &raw mut (*vm).pending_marks,
                            ::core::mem::size_of::<int32_t>() as ecs_size_t,
                        ) as *mut int32_t)
                            .offset(0 as ::core::ffi::c_int as isize) = -pc
                            - 1 as int32_t;
                    }
                    (*vm).pc = (*op).b;
                }
            }
            3 => {
                if (*v).script_entity != 0
                    && !ecs_is_alive((*v).world, (*v).script_entity)
                {
                    flecs_ir_unwind(vm, base);
                    flecs_ir_block_pop(vm);
                    return FlecsScriptRunError;
                }
                if !flecs_ir_stmt_runs(vm, op) {
                    if (*op).flags as ::core::ffi::c_uint & EcsIrStmtCached != 0 {
                        (*vm).pc = (*op).b;
                    } else {
                        flecs_ir_stmt_skip(vm, op);
                        let mut next: int32_t = (*op).b;
                        loop {
                            let mut next_op: *const ecs_script_ir_op_t = ops
                                .offset(next as isize) as *const ecs_script_ir_op_t;
                            if (*next_op).kind as ::core::ffi::c_int
                                != EcsIrStmt as ::core::ffi::c_int
                            {
                                (*vm).pc = next;
                                break;
                            } else if flecs_ir_stmt_runs(vm, next_op) {
                                (*vm).pc = next + 1 as int32_t;
                                break;
                            } else if (*next_op).flags as ::core::ffi::c_uint
                                & EcsIrStmtCached != 0
                            {
                                (*vm).pc = (*next_op).b;
                                break;
                            } else {
                                flecs_ir_stmt_skip(vm, next_op);
                                next = (*next_op).b;
                            }
                        }
                    }
                }
            }
            5 => {
                flecs_ir_mark(vm, (*op).c);
            }
            6 => {
                ecs_vec_clear(&raw mut (*(*v).r).annot);
            }
            7 => {
                let mut frame_0: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
                    vm,
                    EcsIrFrameScope,
                    pc,
                );
                (*frame_0).u.scope.state.parent = (*v).parent;
                (*frame_0).u.scope.state.scope_slot = (*v).scope_slot;
                (*frame_0).u.scope.var_count = -(1 as ::core::ffi::c_int) as int32_t;
                (*v).scope_slot = (*op).a;
                if (*op).a >= 0 as int32_t
                    && (*op).a < ecs_vec_count(&raw mut (*(*v).state).scope_slots)
                {
                    *(ecs_vec_get(
                        &raw mut (*(*v).state).scope_slots,
                        ::core::mem::size_of::<int32_t>() as ecs_size_t,
                        (*op).a,
                    ) as *mut int32_t)
                        .offset(0 as ::core::ffi::c_int as isize) = (*v).visit;
                }
                if (*op).b > 0 as int32_t {
                    (*frame_0).u.scope.var_count = (*(*v).vars).vars.count;
                    (*frame_0).u.scope.vscratch_top = (*vm).vscratch.top;
                    (*frame_0).u.scope.vheap_count = (*vm).vscratch.heap.count;
                }
                if !(*v).entity.is_null() && (*op).c != 0
                    && ((*v).force as ::core::ffi::c_int != 0
                        || (*(*v).entity).created as ::core::ffi::c_int != 0)
                {
                    let mut src: ecs_entity_t = (*(*v).entity).eval;
                    if src != EcsVariable {
                        let mut ids: *const ecs_id_t = (*op).imm.ptr as *const ecs_id_t;
                        let mut i: int32_t = 0;
                        let mut count: int32_t = (*op).c;
                        let mut table: *mut ecs_table_t = ecs_get_table((*v).world, src);
                        let mut missing: bool = table.is_null();
                        i = 0 as ::core::ffi::c_int as int32_t;
                        while !missing && i < count {
                            if ecs_search(
                                (*v).world,
                                table,
                                *ids.offset(i as isize),
                                ::core::ptr::null_mut::<ecs_id_t>(),
                            ) == -(1 as int32_t)
                            {
                                missing = true_0 != 0;
                            }
                            i += 1;
                        }
                        if missing {
                            flecs_script_scope_add_ids(
                                v,
                                src,
                                (*op).node as uintptr_t as *mut ecs_script_scope_t,
                                ids,
                                count,
                            );
                        }
                    }
                }
                if (*op).flags as ::core::ffi::c_uint & EcsIrScopeEntity != 0 {
                    if (*v).entity.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"v->entity != NULL\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            1952 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label: {
                        if !(*v).entity.is_null() {} else {
                            __assert_fail(
                                b"v->entity != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                1952 as ::core::ffi::c_uint,
                                b"flecs_script_run_status_t flecs_ir_exec(ecs_script_ir_vm_t *, int32_t)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    (*v).parent = (*(*v).entity).eval;
                }
            }
            1 => {
                let mut frame_1: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
                if !((*frame_1).kind as int32_t == (*op).a) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"frame->kind == op->a\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1961 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if (*frame_1).kind as int32_t == (*op).a {} else {
                        __assert_fail(
                            b"frame->kind == op->a\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            1961 as ::core::ffi::c_uint,
                            b"flecs_script_run_status_t flecs_ir_exec(ecs_script_ir_vm_t *, int32_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if (*frame_1).kind as ::core::ffi::c_int
                    == EcsIrFrameEntity as ::core::ffi::c_int
                {
                    (*vm).last_entity = (*frame_1).u.entity.eval;
                }
                flecs_ir_frame_leave(vm, frame_1);
                (*vm).frame_count -= 1;
            }
            8 => {
                let mut state: flecs_script_entity_state_t = flecs_script_entity_state_t {
                    node: ::core::ptr::null_mut::<ecs_script_entity_t>(),
                    eval: 0,
                    eval_kind: 0,
                    prev_entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
                    prev_template_entity: 0,
                    prev_force: false,
                    prev_is_with_scope: false,
                    symbol: 0,
                    for_slot: 0,
                    created: false,
                };
                res = flecs_script_eval_entity_enter_w_name(
                    v,
                    (*op).node as uintptr_t as *mut ecs_script_entity_t,
                    if (*op).a != -(1 as int32_t) {
                        &raw mut (*(*vm)
                            .regs
                            .offset(((*vm).reg_base + (*op).a) as isize))
                            .value
                    } else {
                        ::core::ptr::null_mut::<ecs_value_t>()
                    },
                    &raw mut state,
                );
                if (*op).flags as ::core::ffi::c_uint & EcsIrEndsExpr != 0 {
                    flecs_ir_expr_end(vm);
                }
                if res == 0 {
                    let mut frame_2: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
                        vm,
                        EcsIrFrameEntity,
                        pc,
                    );
                    (*frame_2).u.entity = state;
                    (*v).entity = &raw mut (*frame_2).u.entity;
                }
            }
            9 => {
                let mut frame_3: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
                    vm,
                    EcsIrFrameWith,
                    pc,
                );
                (*frame_3).u.with.with_count = ecs_vec_count(&raw mut (*(*v).r).with);
                (*frame_3).u.with.cursor = flecs_stack_get_cursor(
                    &raw mut (*(*v).r).stack,
                );
                (*frame_3).u.with.is_with_scope = (*v).is_with_scope;
                (*frame_3).u.with.force = (*v).force;
            }
            10 => {
                let mut frame_4: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
                (*v).is_with_scope = true_0 != 0;
                (*v).force = flecs_script_eval_force(
                    v,
                    (*op).node as *const ecs_script_node_t,
                    (*frame_4).u.with.force,
                );
            }
            11 => {
                res = flecs_ir_with_tag(vm, op);
            }
            12 => {
                res = flecs_ir_with_component_begin(vm, op);
            }
            13 => {
                res = flecs_ir_with_component_end(vm, op);
            }
            14 => {
                let mut desc: *const ecs_script_ir_id_t = flecs_ir_id_desc(vm, (*op).a);
                let mut state_0: flecs_script_pair_scope_state_t = flecs_script_pair_scope_state_t {
                    with_relationship: 0,
                    second: 0,
                    with_relationship_sp: 0,
                    force: false,
                };
                res = flecs_script_eval_pair_scope_enter(
                    v,
                    (*op).node as *const ecs_script_pair_scope_t,
                    flecs_ir_name(vm, (*desc).first_reg),
                    flecs_ir_name(vm, (*desc).second_reg),
                    &raw mut state_0,
                );
                if (*op).flags as ::core::ffi::c_uint & EcsIrEndsExpr != 0 {
                    flecs_ir_expr_end(vm);
                }
                if res == 0 {
                    let mut frame_5: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
                        vm,
                        EcsIrFramePairScope,
                        pc,
                    );
                    (*frame_5).u.pair_scope = state_0;
                }
            }
            15 => {
                flecs_ir_set_dirty(vm);
                let mut frame_6: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
                    vm,
                    EcsIrFrameIf,
                    pc,
                );
                (*frame_6).u.if_.force = (*v).force;
                (*v).force = flecs_script_eval_force(
                    v,
                    (*op).node as *const ecs_script_node_t,
                    (*v).force,
                );
                if !(*vm).cond {
                    (*vm).pc = (*op).b;
                }
            }
            16 => {
                flecs_ir_set_dirty(vm);
                let mut frame_7: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
                    vm,
                    EcsIrFrameFor,
                    (*vm).pc,
                );
                (*frame_7).u.for_.vscratch_top = (*vm).vscratch.top;
                (*frame_7).u.for_.vheap_count = (*vm).vscratch.heap.count;
                res = flecs_ir_for_enter(vm, op, &raw mut (*frame_7).u.for_.state);
                if res != 0 {
                    (*vm).frame_count -= 1;
                }
            }
            17 => {
                let mut frame_8: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
                if !((*frame_8).kind as ::core::ffi::c_int
                    == EcsIrFrameFor as ::core::ffi::c_int)
                {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"frame->kind == EcsIrFrameFor\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2068 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_1: {
                    if (*frame_8).kind as ::core::ffi::c_int
                        == EcsIrFrameFor as ::core::ffi::c_int
                    {} else {
                        __assert_fail(
                            b"frame->kind == EcsIrFrameFor\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            2068 as ::core::ffi::c_uint,
                            b"flecs_script_run_status_t flecs_ir_exec(ecs_script_ir_vm_t *, int32_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut fs: *mut flecs_script_for_state_t = &raw mut (*frame_8)
                    .u
                    .for_
                    .state;
                if (*fs).kind as ::core::ffi::c_uint
                    == FlecsScriptForRange as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*fs).index_var == -(1 as int32_t)
                {
                    let mut value: int32_t = (*fs).from + (*fs).index;
                    if value >= (*fs).count {
                        (*vm).pc = (*op).a;
                    } else {
                        *((*((*(*fs).vars).vars.array as *mut ecs_script_var_t)
                            .offset(((*fs).var_base + (*fs).elem_var) as isize))
                            .value
                            .ptr as *mut int32_t) = value;
                        (*fs).index += 1;
                    }
                } else if !flecs_script_for_next(fs) {
                    (*vm).pc = (*op).a;
                }
            }
            18 => {
                if !flecs_ir_continue(vm) {
                    flecs_script_eval_error_(
                        &raw mut (*vm).v,
                        (*op).node as *const ecs_script_node_t,
                        b"continue is only allowed inside a loop\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    res = -(1 as ::core::ffi::c_int);
                }
            }
            19 => {
                flecs_ir_frame_push(vm, EcsIrFrameWhile, (*vm).pc);
            }
            20 => {
                if !(*vm).cond {
                    (*vm).pc = (*op).a;
                }
            }
            35 => {
                res = flecs_ir_assign(vm, op);
            }
            21 => {
                if (*vm).can_suspend as ::core::ffi::c_int != 0 && base == 0 as int32_t {
                    let mut frame_9: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
                        vm,
                        EcsIrFrameTry,
                        pc,
                    );
                    (*frame_9).state = 1 as int16_t;
                } else {
                    flecs_script_eval_error_(
                        &raw mut (*vm).v,
                        (*op).node as *const ecs_script_node_t,
                        b"try requires resumable script execution\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    res = -(1 as ::core::ffi::c_int);
                }
            }
            22 => {
                if !(*vm).can_suspend || base != 0 as int32_t {
                    flecs_script_eval_error_(
                        &raw mut (*vm).v,
                        (*op).node as *const ecs_script_node_t,
                        b"await requires resumable script execution\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    res = -(1 as ::core::ffi::c_int);
                } else if !(*vm).async_0.future.is_null() {
                    (*vm).pc = (*op).b;
                }
            }
            23 => {
                res = flecs_ir_await_launch(vm, op);
            }
            24 => {
                let mut suspended: bool = false_0 != 0;
                res = flecs_ir_await_poll(vm, op, &raw mut suspended);
                if suspended {
                    (*vm).pc = pc;
                    return FlecsScriptRunSuspended;
                }
            }
            25 => {
                res = flecs_ir_tag(vm, op);
            }
            26 => {
                res = flecs_ir_component_alloc(vm, op);
            }
            27 => {
                res = flecs_ir_component_end(vm, op);
            }
            28 => {
                let mut handled: bool = false_0 != 0;
                res = flecs_ir_component_visitor(vm, op, &raw mut handled);
                if res == 0 && handled as ::core::ffi::c_int != 0 {
                    (*vm).pc = (*op).b;
                }
            }
            29 | 30 | 32 | 33 | 34 => {
                res = flecs_script_eval_node(
                    &raw mut (*v).base,
                    (*op).node as uintptr_t as *mut ecs_script_node_t,
                );
            }
            31 => {
                res = flecs_ir_annot(vm, op);
            }
            36 => {
                res = flecs_ir_const_end(vm, op);
            }
            37 => {
                let mut slot: *mut ecs_script_computed_t = if (*op).a
                    < ecs_vec_count(&raw mut (*(*v).state).computed)
                {
                    ecs_vec_get(
                        &raw mut (*(*v).state).computed,
                        ::core::mem::size_of::<ecs_script_computed_t>() as ecs_size_t,
                        (*op).a,
                    ) as *mut ecs_script_computed_t
                } else {
                    ::core::ptr::null_mut::<ecs_script_computed_t>()
                };
                if slot.is_null() || !(*slot).valid {
                    (*vm).pc = (*op).b;
                } else {
                    flecs_script_const_var_init(
                        flecs_ir_var_declare(vm),
                        (*slot).ti,
                        (*((*op).node as *const ecs_script_var_node_t)).eval_type,
                        (*slot).ptr,
                        false_0 != 0,
                    );
                }
            }
            38 => {
                flecs_ir_expr_begin(vm, op, pc);
            }
            39 => {
                flecs_ir_expr_end(vm);
            }
            40 => {
                let mut node: *const ecs_expr_node_t = (*op).node
                    as *const ecs_expr_node_t;
                flecs_ir_reg_borrow(
                    (*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)
                        as *mut ecs_script_ir_reg_t,
                    node,
                    (*node).type_0,
                    (*op).imm.ptr,
                );
            }
            41 => {
                res = flecs_ir_load_var(vm, op);
            }
            42 => {
                res = flecs_ir_load_global(vm, op);
            }
            43 => {
                res = flecs_ir_load_symbol(
                    vm,
                    op,
                    flecs_script_symbol_entity(v, (*op).b),
                );
            }
            44 => {
                res = flecs_ir_load_symbol(
                    vm,
                    op,
                    flecs_ir_lookup_name(vm, (*op).imm.str_0),
                );
            }
            45 => {
                let mut node_0: *const ecs_expr_node_t = (*op).node
                    as *const ecs_expr_node_t;
                let mut src_0: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).b) as isize)
                    as *mut ecs_script_ir_reg_t;
                flecs_ir_reg_borrow(
                    (*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)
                        as *mut ecs_script_ir_reg_t,
                    node_0,
                    (*node_0).type_0,
                    ((*src_0).value.ptr as uintptr_t).wrapping_add((*op).c as uintptr_t)
                        as *mut ::core::ffi::c_void,
                );
            }
            46 => {
                let mut node_1: *const ecs_expr_swizzle_t = (*op).node
                    as *const ecs_expr_swizzle_t;
                let mut dst: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize)
                    as *mut ecs_script_ir_reg_t;
                let mut src_1: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).b) as isize)
                    as *mut ecs_script_ir_reg_t;
                let mut out: *mut ::core::ffi::c_void = flecs_ir_reg_out_raw(
                    vm,
                    op,
                    dst,
                );
                let mut size: ecs_size_t = (*node_1).elem_size;
                let mut i_0: int32_t = 0;
                i_0 = 0 as ::core::ffi::c_int as int32_t;
                while i_0 < (*node_1).count {
                    memcpy(
                        (out as uintptr_t)
                            .wrapping_add((i_0 * size as int32_t) as uintptr_t)
                            as *mut ::core::ffi::c_void,
                        ((*src_1).value.ptr as uintptr_t)
                            .wrapping_add((*node_1).src[i_0 as usize] as uintptr_t)
                            as *mut ::core::ffi::c_void,
                        size as size_t,
                    );
                    i_0 += 1;
                }
            }
            47 => {
                res = flecs_ir_element(vm, op);
            }
            48 => {
                res = flecs_ir_component_get(vm, op);
            }
            49 => {
                res = flecs_ir_has(vm, op);
            }
            50 => {
                let mut node_2: *const ecs_expr_unary_t = (*op).node
                    as *const ecs_expr_unary_t;
                let mut dst_0: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize)
                    as *mut ecs_script_ir_reg_t;
                let mut src_2: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).b) as isize)
                    as *mut ecs_script_ir_reg_t;
                flecs_ir_reg_out(vm, op, dst_0);
                res = flecs_value_unary(
                    &raw mut (*(*v).base.script).pub_0,
                    &raw mut (*src_2).value,
                    &raw mut (*dst_0).value,
                    (*node_2).operator,
                );
            }
            51 => {
                res = flecs_ir_binary(vm, op);
            }
            52 => {
                res = flecs_ir_binary_i8(vm, op);
            }
            53 => {
                res = flecs_ir_binary_i16(vm, op);
            }
            54 => {
                res = flecs_ir_binary_i32(vm, op);
            }
            55 => {
                res = flecs_ir_binary_i64(vm, op);
            }
            56 => {
                res = flecs_ir_binary_u8(vm, op);
            }
            57 => {
                res = flecs_ir_binary_u16(vm, op);
            }
            58 => {
                res = flecs_ir_binary_u32(vm, op);
            }
            59 => {
                res = flecs_ir_binary_u64(vm, op);
            }
            60 => {
                res = flecs_ir_binary_f32(vm, op);
            }
            61 => {
                res = flecs_ir_binary_f64(vm, op);
            }
            62 | 63 => {
                let mut src_3: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize)
                    as *mut ecs_script_ir_reg_t;
                let mut value_0: bool = *((*src_3).value.ptr as *mut bool);
                if value_0 as ::core::ffi::c_int
                    == ((*op).kind as ::core::ffi::c_int
                        == EcsIrJumpIfTrue as ::core::ffi::c_int) as ::core::ffi::c_int
                {
                    let mut dst_1: *mut ecs_script_ir_reg_t = (*vm)
                        .regs
                        .offset(((*vm).reg_base + (*op).c) as isize)
                        as *mut ecs_script_ir_reg_t;
                    let mut out_0: *mut bool = flecs_ir_reg_out_raw(vm, op, dst_1)
                        as *mut bool;
                    *out_0 = value_0;
                    (*vm).pc = (*op).b;
                }
            }
            64 => {
                res = flecs_ir_cast(vm, op);
            }
            65 => {
                res = flecs_ir_cast_number(vm, op);
            }
            66 => {
                res = flecs_ir_call(vm, op);
            }
            67 => {
                let mut node_3: *const ecs_expr_node_t = (*op).node
                    as *const ecs_expr_node_t;
                flecs_ir_reg_alloc(
                    vm,
                    (*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)
                        as *mut ecs_script_ir_reg_t,
                    (*node_3).type_info,
                );
            }
            68 => {
                res = flecs_ir_init_const(vm, op);
            }
            69 => {
                res = flecs_ir_init_assign(vm, op);
            }
            70 => {
                res = flecs_ir_init_swizzle(vm, op);
            }
            71 => {
                let mut node_4: *const ecs_expr_node_t = (*op).node
                    as *const ecs_expr_node_t;
                let mut dst_2: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize)
                    as *mut ecs_script_ir_reg_t;
                let mut cur: *mut ecs_meta_cursor_t = ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    &raw mut (*vm).cursors,
                    ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t,
                ) as *mut ecs_meta_cursor_t;
                *cur = ecs_meta_cursor((*v).world, (*node_4).type_0, (*dst_2).value.ptr);
            }
            72 => {
                res = ecs_meta_push(flecs_ir_cursor(vm));
            }
            73 => {
                res = ecs_meta_pop(flecs_ir_cursor(vm));
            }
            74 => {
                res = ecs_meta_next(flecs_ir_cursor(vm));
            }
            75 => {
                res = ecs_meta_member(flecs_ir_cursor(vm), (*op).imm.str_0);
            }
            76 => {
                res = ecs_meta_key(
                    flecs_ir_cursor(vm),
                    &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).a) as isize))
                        .value,
                );
            }
            77 => {
                res = ecs_meta_set_value(
                    flecs_ir_cursor(vm),
                    &raw mut (*(*vm).regs.offset(((*vm).reg_base + (*op).a) as isize))
                        .value,
                );
            }
            78 => {
                res = flecs_expr_swizzle_set(
                    flecs_ir_cursor(vm),
                    (*op).imm.ptr as *const ecs_expr_swizzle_t,
                    (*(*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)).value.ptr,
                );
            }
            79 => {
                ecs_vec_remove_last(&raw mut (*vm).cursors);
            }
            80 => {
                let mut buf: *mut ecs_strbuf_t = ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    &raw mut (*vm).strbufs,
                    ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
                ) as *mut ecs_strbuf_t;
                *buf = ECS_STRBUF_INIT;
            }
            81 => {
                ecs_strbuf_appendstr(
                    ecs_vec_last(
                        &raw mut (*vm).strbufs,
                        ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
                    ) as *mut ecs_strbuf_t,
                    (*op).imm.str_0,
                );
            }
            82 => {
                let mut reg_0: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize)
                    as *mut ecs_script_ir_reg_t;
                if !((*reg_0).value.type_0 == FLECS_IDecs_string_tID_) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"reg->value.type == ecs_id(ecs_string_t)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2386 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_2: {
                    if (*reg_0).value.type_0 == FLECS_IDecs_string_tID_ {} else {
                        __assert_fail(
                            b"reg->value.type == FLECS_IDecs_string_tID_\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            2386 as ::core::ffi::c_uint,
                            b"flecs_script_run_status_t flecs_ir_exec(ecs_script_ir_vm_t *, int32_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut str: *const ::core::ffi::c_char = *((*reg_0).value.ptr
                    as *mut *mut ::core::ffi::c_char);
                if !str.is_null() {
                    ecs_strbuf_appendstr(
                        ecs_vec_last(
                            &raw mut (*vm).strbufs,
                            ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
                        ) as *mut ecs_strbuf_t,
                        str,
                    );
                }
            }
            83 => {
                let mut ptr: *const ::core::ffi::c_void = (*(*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize))
                    .value
                    .ptr;
                let mut buf_0: *mut ecs_strbuf_t = ecs_vec_last(
                    &raw mut (*vm).strbufs,
                    ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
                ) as *mut ecs_strbuf_t;
                let mut value_1: C2RustUnnamed_15 = C2RustUnnamed_15 { i: 0 };
                if (*op).flags as ::core::ffi::c_int
                    == EcsExprNumChar as ::core::ffi::c_int
                {
                    ecs_strbuf_append(
                        buf_0,
                        b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                        *(ptr as *const ::core::ffi::c_char) as ::core::ffi::c_int,
                    );
                } else {
                    (*op)
                        .imm
                        .cast
                        .expect(
                            "non-null function pointer",
                        )(&raw mut value_1 as *mut ::core::ffi::c_void, ptr);
                    if (*op).flags as ::core::ffi::c_int
                        == EcsExprNumSigned as ::core::ffi::c_int
                    {
                        ecs_strbuf_appendint(buf_0, value_1.i);
                    } else if (*op).flags as ::core::ffi::c_int
                        == EcsExprNumUnsigned as ::core::ffi::c_int
                    {
                        ecs_strbuf_append(
                            buf_0,
                            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                            value_1.u,
                        );
                    } else {
                        ecs_strbuf_append(
                            buf_0,
                            b"%f\0" as *const u8 as *const ::core::ffi::c_char,
                            value_1.f,
                        );
                    }
                }
            }
            84 => {
                res = flecs_ir_str_format(vm, op);
            }
            85 => {
                let mut dst_3: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize)
                    as *mut ecs_script_ir_reg_t;
                let mut buf_1: *mut ecs_strbuf_t = ecs_vec_last(
                    &raw mut (*vm).strbufs,
                    ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
                ) as *mut ecs_strbuf_t;
                let mut str_0: *mut ::core::ffi::c_char = ecs_strbuf_get(buf_1);
                ecs_vec_remove_last(&raw mut (*vm).strbufs);
                let mut out_1: *mut *mut ::core::ffi::c_char = flecs_ir_reg_out(
                    vm,
                    op,
                    dst_3,
                ) as *mut *mut ::core::ffi::c_char;
                if (*op).flags as ::core::ffi::c_uint & EcsIrInPlace != 0 {
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(*out_1 as *mut ::core::ffi::c_void);
                }
                *out_1 = str_0;
            }
            86 => {
                res = flecs_ir_match_cmp(vm, op);
                if res == 0 && !(*vm).cond {
                    (*vm).pc = (*op).c;
                }
            }
            87 => {
                let mut reg_1: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize)
                    as *mut ecs_script_ir_reg_t;
                let mut str_1: *mut ::core::ffi::c_char = ecs_ptr_to_str(
                    (*v).world,
                    (*reg_1).value.type_0,
                    (*reg_1).value.ptr,
                );
                flecs_expr_visit_error_(
                    &raw mut (*(*vm).v.base.script).pub_0,
                    (*op).node,
                    b"match value '%s' not handled by case\0" as *const u8
                        as *const ::core::ffi::c_char,
                    str_1,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(str_1 as *mut ::core::ffi::c_void);
                res = -(1 as ::core::ffi::c_int);
            }
            88 => {
                res = flecs_ir_range(vm, op);
            }
            89 => {
                let mut result_0: ecs_entity_t = 0 as ecs_entity_t;
                res = flecs_ir_run_nested(vm, (*op).b, &raw mut result_0);
                if res == 0 {
                    let mut dst_4: *mut ecs_script_ir_reg_t = (*vm)
                        .regs
                        .offset(((*vm).reg_base + (*op).a) as isize)
                        as *mut ecs_script_ir_reg_t;
                    let mut out_2: *mut ecs_entity_t = flecs_ir_reg_out_raw(
                        vm,
                        op,
                        dst_4,
                    ) as *mut ecs_entity_t;
                    *out_2 = result_0;
                    (*dst_4).value.type_0 = FLECS_IDecs_entity_tID_;
                }
            }
            90 => {
                res = flecs_ir_script(vm, op);
            }
            91 => {
                res = flecs_ir_template_ref(vm, op);
            }
            92 => {
                let mut node_5: *const ecs_expr_node_t = (*op).node
                    as *const ecs_expr_node_t;
                let mut ref_0: *mut ecs_script_template_ref_t = (*(*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).b) as isize))
                    .value
                    .ptr as *mut ecs_script_template_ref_t;
                flecs_ir_reg_borrow(
                    (*vm).regs.offset(((*vm).reg_base + (*op).a) as isize)
                        as *mut ecs_script_ir_reg_t,
                    node_5,
                    (*node_5).type_0,
                    (*ref_0).value,
                );
            }
            93 => {
                let mut reg_2: *mut ecs_script_ir_reg_t = (*vm)
                    .regs
                    .offset(((*vm).reg_base + (*op).a) as isize)
                    as *mut ecs_script_ir_reg_t;
                if (*reg_2).value.type_0 == FLECS_IDecs_bool_tID_ {
                    (*vm).cond = *((*reg_2).value.ptr as *mut bool);
                } else {
                    res = flecs_script_value_to_bool(
                        v,
                        (*op).node,
                        &raw mut (*reg_2).value,
                        &raw mut (*vm).cond,
                    );
                }
            }
            95 => {
                ecs_abort_(
                    7 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    2487 as int32_t,
                    b"corrupt IR instruction\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
                abort();
            }
            _ => {}
        }
        if res != 0 {
            if !flecs_ir_unwind(vm, base) {
                if !(*vm).async_0.thrown.is_null() && base == 0 as int32_t {
                    flecs_script_report_throw(&raw mut (*vm).v, &raw mut (*vm).async_0);
                }
                flecs_ir_block_pop(vm);
                return FlecsScriptRunError;
            }
        }
    }
    return FlecsScriptRunDone;
}
unsafe extern "C" fn flecs_ir_vm_reset(
    mut vm: *mut ecs_script_ir_vm_t,
    mut ir: *mut ecs_script_ir_t,
) {
    (*vm).ir = ir;
    (*vm).ops = (if !ir.is_null() { ecs_vec_first(&raw mut (*ir).ops) } else { NULL })
        as *const ecs_script_ir_op_t;
    (*vm).pc = 0 as ::core::ffi::c_int as int32_t;
    (*vm).entry = 0 as ::core::ffi::c_int as int32_t;
    (*vm).reg_base = 0 as ::core::ffi::c_int as int32_t;
    (*vm).scratch.top = 0 as ::core::ffi::c_int as int32_t;
    (*vm).vscratch.top = 0 as ::core::ffi::c_int as int32_t;
    (*vm).frame_count = 0 as ::core::ffi::c_int as int32_t;
    (*vm).last_entity = 0 as ecs_entity_t;
    (*vm).result = ::core::ptr::null_mut::<ecs_value_t>();
    (*vm).cond = false_0 != 0;
    (*vm).dirty = false_0 != 0;
    (*vm).can_suspend = false_0 != 0;
    memset(
        &raw mut (*vm).async_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<flecs_script_async_state_t>() as ecs_size_t as size_t,
    );
}
unsafe extern "C" fn flecs_ir_vm_setup(
    mut vm: *mut ecs_script_ir_vm_t,
    mut ir: *mut ecs_script_ir_t,
) {
    (*vm).regs = ::core::ptr::null_mut::<ecs_script_ir_reg_t>();
    (*vm).reg_count = 0 as ::core::ffi::c_int as int32_t;
    memset(
        &raw mut (*vm).frames as *mut *mut ecs_script_ir_frame_t
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut ecs_script_ir_frame_t; 25]>(),
    );
    flecs_ir_arena_init(&raw mut (*vm).scratch);
    flecs_ir_arena_init(&raw mut (*vm).vscratch);
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*vm).owned,
        ::core::mem::size_of::<flecs_ir_owned_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_ir_owned_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*vm).strbufs,
        ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_strbuf_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*vm).cursors,
        ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_meta_cursor_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*vm).pending_marks,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<int32_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_ir_vm_reset(vm, ir);
}
unsafe extern "C" fn flecs_ir_vm_clear(mut vm: *mut ecs_script_ir_vm_t) {
    flecs_script_ir_vm_abandon(vm);
    let mut i: int32_t = 0;
    let mut count: int32_t = (*vm).strbufs.count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_strbuf_reset(
            ecs_vec_get(
                &raw mut (*vm).strbufs,
                ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
                i,
            ) as *mut ecs_strbuf_t,
        );
        i += 1;
    }
    (*vm).strbufs.count = 0 as ::core::ffi::c_int as int32_t;
    (*vm).cursors.count = 0 as ::core::ffi::c_int as int32_t;
    (*vm).pending_marks.count = 0 as ::core::ffi::c_int as int32_t;
    flecs_ir_arena_restore(&raw mut (*vm).scratch, 0 as int32_t, 0 as int32_t);
    flecs_ir_arena_restore(&raw mut (*vm).vscratch, 0 as int32_t, 0 as int32_t);
    (*vm).owned.count = 0 as ::core::ffi::c_int as int32_t;
    flecs_script_async_fini(&raw mut (*vm).async_0);
}
unsafe extern "C" fn flecs_ir_vm_teardown(mut vm: *mut ecs_script_ir_vm_t) {
    flecs_ir_vm_clear(vm);
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i
        < (::core::mem::size_of::<[*mut ecs_script_ir_frame_t; 25]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut ecs_script_ir_frame_t>() as usize)
            as int32_t
    {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*vm).frames[i as usize] as *mut ::core::ffi::c_void);
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*vm).strbufs,
        ::core::mem::size_of::<ecs_strbuf_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*vm).cursors,
        ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*vm).pending_marks,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    );
    flecs_ir_arena_fini(&raw mut (*vm).scratch);
    flecs_ir_arena_fini(&raw mut (*vm).vscratch);
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*vm).owned,
        ::core::mem::size_of::<flecs_ir_owned_t>() as ecs_size_t,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")((*vm).regs as *mut ::core::ffi::c_void);
    (*vm).regs = ::core::ptr::null_mut::<ecs_script_ir_reg_t>();
    (*vm).reg_count = 0 as ::core::ffi::c_int as int32_t;
}
unsafe extern "C" fn flecs_ir_vm_acquire(
    mut r: *mut ecs_script_runtime_t,
    mut ir: *mut ecs_script_ir_t,
) -> *mut ecs_script_ir_vm_t {
    let mut vm: *mut ecs_script_ir_vm_t = ::core::ptr::null_mut::<ecs_script_ir_vm_t>();
    if !r.is_null() && (*r).ir_vms.count != 0 {
        (*r).ir_vms.count -= 1;
        vm = *((*r).ir_vms.array as *mut *mut ecs_script_ir_vm_t)
            .offset((*r).ir_vms.count as isize);
        flecs_ir_vm_reset(vm, ir);
    } else {
        vm = ecs_os_api
            .malloc_
            .expect(
                "non-null function pointer",
            )(::core::mem::size_of::<ecs_script_ir_vm_t>() as ecs_size_t)
            as *mut ecs_script_ir_vm_t;
        flecs_ir_vm_setup(vm, ir);
    }
    return vm;
}
unsafe extern "C" fn flecs_ir_vm_release(
    mut r: *mut ecs_script_runtime_t,
    mut vm: *mut ecs_script_ir_vm_t,
) {
    flecs_ir_vm_clear(vm);
    if !r.is_null() {
        let ref mut fresh15 = *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*r).ir_vms,
            ::core::mem::size_of::<*mut ecs_script_ir_vm_t>() as ecs_size_t,
        ) as *mut *mut ecs_script_ir_vm_t)
            .offset(0 as ::core::ffi::c_int as isize);
        *fresh15 = vm;
    } else {
        flecs_ir_vm_teardown(vm);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(vm as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_vm_pool_fini(mut r: *mut ecs_script_runtime_t) {
    let mut i: int32_t = 0;
    let mut count: int32_t = (*r).ir_vms.count;
    let mut vms: *mut *mut ecs_script_ir_vm_t = (*r).ir_vms.array
        as *mut *mut ecs_script_ir_vm_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_ir_vm_teardown(*vms.offset(i as isize));
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(*vms.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*r).ir_vms,
        ::core::mem::size_of::<*mut ecs_script_ir_vm_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_vm_init(mut vm: *mut ecs_script_ir_vm_t) {
    flecs_ir_vm_setup(vm, flecs_script_ir_ensure((*vm).v.base.script));
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_vm_abandon(mut vm: *mut ecs_script_ir_vm_t) {
    while (*vm).frame_count != 0 {
        let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_top(vm);
        if (*frame).kind as ::core::ffi::c_int == EcsIrFrameExpr as ::core::ffi::c_int {
            (*frame).state = 0 as int16_t;
        }
        flecs_ir_frame_leave(vm, frame);
        (*vm).frame_count -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_vm_fini(
    mut vm: *mut ecs_script_ir_vm_t,
    mut desc: *const ecs_script_eval_desc_t,
) {
    flecs_ir_vm_teardown(vm);
    flecs_script_eval_visit_fini(&raw mut (*vm).v, desc);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_vm_run(
    mut vm: *mut ecs_script_ir_vm_t,
    mut entry: *const ecs_script_ir_entry_t,
) -> flecs_script_run_status_t {
    if (*vm).ir.is_null() || entry.is_null() {
        return FlecsScriptRunError;
    }
    if (*vm).frame_count == 0 {
        let mut entries: *const ecs_script_ir_entry_t = ecs_vec_first(
            &raw const (*(*vm).ir).entries,
        ) as *const ecs_script_ir_entry_t;
        let mut frame: *mut ecs_script_ir_frame_t = flecs_ir_frame_push(
            vm,
            EcsIrFrameBlock,
            -(1 as int32_t),
        );
        (*frame).u.block.reg_base = 0 as ::core::ffi::c_int as int32_t;
        (*frame).u.block.entry = 0 as ::core::ffi::c_int as int32_t;
        (*frame).u.block.vars = true_0 != 0;
        (*vm).v.vars = flecs_script_vars_push(
            (*vm).v.vars,
            &raw mut (*(*vm).v.r).stack,
            (*(*vm).v.r).allocator,
        );
        (*vm).entry = entry.offset_from(entries) as ::core::ffi::c_long as int32_t;
        (*vm).reg_base = 0 as ::core::ffi::c_int as int32_t;
        (*vm).pc = (*entry).pc;
        (*vm).last_entity = 0 as ecs_entity_t;
        (*vm).pending_marks.count = 0 as ::core::ffi::c_int as int32_t;
        flecs_ir_regs_ensure(vm, (*entry).reg_count);
    }
    return flecs_ir_exec(vm, 0 as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_vm_resume(
    mut vm: *mut ecs_script_ir_vm_t,
) -> flecs_script_run_status_t {
    if !((*vm).frame_count > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"vm->frame_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2686 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*vm).frame_count > 0 as int32_t {} else {
            __assert_fail(
                b"vm->frame_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2686 as ::core::ffi::c_uint,
                b"flecs_script_run_status_t flecs_script_ir_vm_resume(ecs_script_ir_vm_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_ir_exec(vm, 0 as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_vm_stmt_pos(
    mut vm: *const ecs_script_ir_vm_t,
) -> *const ::core::ffi::c_char {
    if (*vm).frame_count == 0 || (*vm).ops.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut op: *const ecs_script_ir_op_t = (*vm).ops.offset((*vm).pc as isize)
        as *const ecs_script_ir_op_t;
    if (*op).kind as ::core::ffi::c_int == EcsIrAwaitPoll as ::core::ffi::c_int
        && !(*op).node.is_null()
    {
        return (*((*op).node as *const ecs_script_node_t)).pos;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_eval(
    mut v: *mut ecs_script_eval_visitor_t,
    mut script: *mut ecs_script_impl_t,
    mut node: *const ecs_script_node_t,
) -> ::core::ffi::c_int {
    let mut ir: *mut ecs_script_ir_t = flecs_script_ir_ensure(script);
    let mut vm: *mut ecs_script_ir_vm_t = flecs_ir_vm_acquire((*v).r, ir);
    (*vm).v = *v;
    let mut entry: *const ecs_script_ir_entry_t = if !ir.is_null() {
        flecs_script_ir_entry(ir, node as *const ::core::ffi::c_void)
    } else {
        ::core::ptr::null::<ecs_script_ir_entry_t>()
    };
    let mut status: flecs_script_run_status_t = flecs_script_ir_vm_run(vm, entry);
    let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if status as ::core::ffi::c_uint
        == FlecsScriptRunDone as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_eval_cleanup(&raw mut (*vm).v, (*vm).dirty);
        result = 0 as ::core::ffi::c_int;
    }
    flecs_ir_vm_release((*v).r, vm);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_call_function(
    mut ctx: *const ecs_function_ctx_t,
    mut uf: *mut ecs_script_user_function_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut world: *mut ecs_world_t = (*ctx).world;
    let mut impl_0: *mut ecs_script_impl_t = (*uf).script as *mut ecs_script_impl_t;
    let mut failed: bool = false_0 != 0;
    let mut ir: *mut ecs_script_ir_t = flecs_script_ir_ensure(impl_0);
    let mut entry: *const ecs_script_ir_entry_t = flecs_script_ir_entry(
        ir,
        (*uf).node as *const ::core::ffi::c_void,
    );
    if entry.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/vm.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2741 as int32_t,
            b"script function has no compiled body\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*flecs_script_runtime_get(world)).error = true_0 != 0;
        return;
    }
    let mut runtime: *mut ecs_script_runtime_t = flecs_script_runtime_get(world);
    let mut desc: ecs_script_eval_desc_t = ecs_script_eval_desc_t {
        runtime: flecs_script_runtime_acquire_call(runtime),
        skip_unknown: false,
        ir: false,
    };
    let mut vm: *mut ecs_script_ir_vm_t = flecs_ir_vm_acquire(desc.runtime, ir);
    flecs_script_eval_visit_init(impl_0, &raw mut (*vm).v, &raw mut desc);
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*vm).v;
    flecs_script_user_function_bind(v, uf, argc, argv, false_0 != 0);
    (*vm).result = result;
    if flecs_script_ir_vm_run(vm, entry) as ::core::ffi::c_uint
        != FlecsScriptRunDone as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        failed = true_0 != 0;
    }
    (*v).vars = ecs_script_vars_pop((*v).vars);
    flecs_ir_vm_release(desc.runtime, vm);
    flecs_script_runtime_release_call(runtime, desc.runtime);
    if failed {
        (*flecs_script_runtime_get(world)).error = true_0 != 0;
    }
}

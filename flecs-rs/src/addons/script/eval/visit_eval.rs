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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn ecs_vec_copy(
        allocator: *mut ecs_allocator_t,
        vec: *const ecs_vec_t,
        size: ecs_size_t,
    ) -> ecs_vec_t;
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
    fn flecs_stack_alloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_calloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_free(ptr: *mut ::core::ffi::c_void, size: ecs_size_t);
    fn flecs_stack_get_cursor(stack: *mut ecs_stack_t) -> *mut ecs_stack_cursor_t;
    fn flecs_stack_restore_cursor(
        stack: *mut ecs_stack_t,
        cursor: *mut ecs_stack_cursor_t,
    );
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
    fn flecs_type_info_move_dtor(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_equals(
        a: *const ::core::ffi::c_void,
        b: *const ::core::ffi::c_void,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_vasprintf(
        fmt: *const ::core::ffi::c_char,
        args: ::core::ffi::VaList,
    ) -> *mut ::core::ffi::c_char;
    fn flecs_add_ids(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        ids: *const ecs_id_t,
        count: int32_t,
    );
    fn flecs_components_ensure(
        world: *mut ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsFlecsCore: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsVariable: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsModule: ecs_entity_t;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_remove_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_get_mut_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_table(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_table_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_get_target(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        rel: ecs_entity_t,
        index: int32_t,
    ) -> ecs_entity_t;
    fn ecs_get_parent(world: *const ecs_world_t, entity: ecs_entity_t) -> ecs_entity_t;
    fn ecs_new_w_parent(
        world: *mut ecs_world_t,
        parent: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_lookup_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        path: *const ::core::ffi::c_char,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
        recursive: bool,
    ) -> ecs_entity_t;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_set_scope(world: *mut ecs_world_t, scope: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn ecs_get_typeid(world: *const ecs_world_t, component: ecs_id_t) -> ecs_entity_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_children(world: *const ecs_world_t, parent: ecs_entity_t) -> ecs_iter_t;
    fn ecs_children_next(it: *mut ecs_iter_t) -> bool;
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
    fn ecs_parser_error_(
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        column: int64_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_parser_warning_(
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        column: int64_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    static mut FLECS_IDEcsScriptID_: ecs_entity_t;
    static mut EcsScriptTemplate: ecs_entity_t;
    static mut FLECS_IDEcsScriptMutVarID_: ecs_entity_t;
    static mut FLECS_IDEcsScriptFunctionID_: ecs_entity_t;
    static mut FLECS_IDecs_script_template_ref_tID_: ecs_entity_t;
    fn ecs_script_free(script: *mut ecs_script_t);
    fn ecs_script_runtime_new() -> *mut ecs_script_runtime_t;
    fn ecs_script_runtime_free(runtime: *mut ecs_script_runtime_t);
    fn ecs_script_vars_pop(vars: *mut ecs_script_vars_t) -> *mut ecs_script_vars_t;
    fn ecs_script_vars_declare(
        vars: *mut ecs_script_vars_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_var_t;
    fn ecs_script_vars_lookup(
        vars: *const ecs_script_vars_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_var_t;
    fn ecs_script_vars_from_sp(
        vars: *const ecs_script_vars_t,
        sp: int32_t,
    ) -> *mut ecs_script_var_t;
    fn ecs_const_var_init(
        world: *mut ecs_world_t,
        desc: *mut ecs_const_var_desc_t,
    ) -> ecs_entity_t;
    fn ecs_mut_var_init(
        world: *mut ecs_world_t,
        desc: *mut ecs_mut_var_desc_t,
    ) -> ecs_entity_t;
    fn ecs_doc_set_uuid(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        uuid: *const ::core::ffi::c_char,
    );
    fn ecs_doc_set_name(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    );
    fn ecs_doc_set_brief(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        description: *const ::core::ffi::c_char,
    );
    fn ecs_doc_set_detail(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        description: *const ::core::ffi::c_char,
    );
    fn ecs_doc_set_link(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        link: *const ::core::ffi::c_char,
    );
    fn ecs_doc_set_color(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        color: *const ::core::ffi::c_char,
    );
    static mut FlecsMeta: ecs_entity_t;
    static FLECS_IDEcsTypeID_: ecs_entity_t;
    static FLECS_IDEcsStructID_: ecs_entity_t;
    static FLECS_IDecs_bool_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    fn ecs_meta_cursor(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ecs_meta_cursor_t;
    fn ecs_meta_get_bool(cursor: *const ecs_meta_cursor_t) -> bool;
    fn ecs_ptr_new_w_type_info(
        world: *mut ecs_world_t,
        ti: *const ecs_type_info_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_ptr_free_w_type_info(
        world: *mut ecs_world_t,
        ti: *const ecs_type_info_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_free(
        world: *mut ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_copy_w_type_info(
        world: *const ecs_world_t,
        ti: *const ecs_type_info_t,
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_get_oneof(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_log_get_captured_error_pos(line: *mut int32_t, column: *mut int32_t);
    fn flecs_log_capture_push(try_0: bool);
    fn flecs_log_capture_pop() -> *mut ::core::ffi::c_char;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_1(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    static mut FLECS_IDEcsScriptVisitorID_: ecs_entity_t;
    fn flecs_script_state_component_src(
        world: *const ecs_world_t,
        state: *const ecs_script_state_t,
        slot: *const ecs_script_component_slot_t,
    ) -> ecs_entity_t;
    fn flecs_script_state_next(state: *mut ecs_script_state_t) -> int32_t;
    fn flecs_script_state_mark(
        state: *mut ecs_script_state_t,
        region: *const ecs_script_region_t,
        visit: int32_t,
    );
    fn flecs_script_for_slot_clear(
        world: *mut ecs_world_t,
        slot: *mut ecs_script_for_slot_t,
        delete_named: bool,
    );
    fn flecs_script_for_slot_purge(
        world: *mut ecs_world_t,
        slot: *mut ecs_script_for_slot_t,
        visit: int32_t,
    );
    fn flecs_script_for_slot_track(
        world: *mut ecs_world_t,
        slot: *mut ecs_script_for_slot_t,
        entity: ecs_entity_t,
        visit: int32_t,
        named: *mut bool,
    );
    fn flecs_script_for_slot_track_component(
        slot: *mut ecs_script_for_slot_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        visit: int32_t,
    );
    fn flecs_expr_visit_eval(
        script: *const ecs_script_t,
        node: *mut ecs_expr_node_t,
        desc: *const ecs_expr_eval_desc_t,
        out: *mut ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_visit_refs(
        script: *const ecs_script_t,
        node: *mut ecs_expr_node_t,
        action: flecs_expr_ref_action_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_script_runtime_get(world: *mut ecs_world_t) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_acquire_call(
        r: *mut ecs_script_runtime_t,
    ) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_release_call(
        r: *mut ecs_script_runtime_t,
        call: *mut ecs_script_runtime_t,
    );
    fn flecs_script_runtime_error_reset(r: *mut ecs_script_runtime_t);
    fn ecs_script_runtime_clear(r: *mut ecs_script_runtime_t);
    fn flecs_script_type_symbol_lookup(
        ctx: *mut ::core::ffi::c_void,
        name: *const ::core::ffi::c_char,
        symbol: *mut flecs_script_symbol_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_visit_type(
        v: *mut ecs_script_eval_visitor_t,
        scope: *mut ecs_script_scope_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_step_for(
        r: *mut ecs_script_runner_t,
        frame: *mut flecs_script_frame_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_for_leave(
        v: *mut ecs_script_eval_visitor_t,
        state: *mut flecs_script_for_state_t,
    );
    fn flecs_script_step_await(
        r: *mut ecs_script_runner_t,
        stmt: *mut ecs_script_node_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_try_catch(
        r: *mut ecs_script_runner_t,
        frame: *mut flecs_script_frame_t,
    ) -> bool;
    fn flecs_script_async_fini(state: *mut flecs_script_async_state_t);
    fn flecs_script_report_throw(
        v: *mut ecs_script_eval_visitor_t,
        state: *mut flecs_script_async_state_t,
    );
    fn flecs_script_async_spawn(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_async_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_async_cleanup(v: *mut ecs_script_eval_visitor_t);
    fn flecs_script_visit_include(
        v: *mut ecs_script_eval_visitor_t,
        scope: *mut ecs_script_scope_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_include(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_include_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_ref_ensure(
        refs: *mut ecs_vec_t,
        value: *const ecs_script_ref_t,
    ) -> *mut ecs_script_ref_t;
    fn flecs_script_template_interface_accepts(
        world: *const ecs_world_t,
        value: ecs_entity_t,
        interface: ecs_entity_t,
    ) -> bool;
    fn flecs_script_template_expected_str(
        world: *const ecs_world_t,
        interface: ecs_entity_t,
    ) -> *mut ::core::ffi::c_char;
    fn flecs_script_template_interface_error(
        world: *const ecs_world_t,
        value: ecs_entity_t,
        interface: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_script_template_ref_apply(
        world: *mut ecs_world_t,
        ref_0: *const ecs_script_template_ref_t,
        ti: *const ecs_type_info_t,
        dst: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_script_template_update_vars(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_template_node_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_analyze_dependencies(
        v: *mut ecs_script_eval_visitor_t,
        scope: *mut ecs_script_scope_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_ir_eval(
        v: *mut ecs_script_eval_visitor_t,
        script: *mut ecs_script_impl_t,
        node: *const ecs_script_node_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_ir_call_function(
        ctx: *const ecs_function_ctx_t,
        uf: *mut ecs_script_user_function_t,
        argc: int32_t,
        argv: *const ecs_value_t,
        result: *mut ecs_value_t,
    );
    fn flecs_script_visit_scopes(
        node: *mut ecs_script_node_t,
        action: flecs_script_scope_action_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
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
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type va_list = __builtin_va_list;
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
pub type ecs_poly_t = ();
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
pub struct ecs_entity_desc_t {
    pub _canary: int32_t,
    pub id: ecs_entity_t,
    pub parent: ecs_entity_t,
    pub name: *const ::core::ffi::c_char,
    pub sep: *const ::core::ffi::c_char,
    pub root_sep: *const ::core::ffi::c_char,
    pub symbol: *const ::core::ffi::c_char,
    pub use_low_id: bool,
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
pub struct EcsScript {
    pub filename: *mut ::core::ffi::c_char,
    pub code: *mut ::core::ffi::c_char,
    pub error: *mut ::core::ffi::c_char,
    pub script: *mut ecs_script_t,
    pub template_: *mut ecs_script_template_t,
    pub observers: ecs_vec_t,
    pub dyn_observers: ecs_vec_t,
    pub skip_unknown: bool,
    pub ir: bool,
    pub saved_code: *mut ::core::ffi::c_char,
    pub undo: ecs_vec_t,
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
pub struct ecs_script_eval_result_t {
    pub error: *mut ::core::ffi::c_char,
    pub line: int32_t,
    pub column: int32_t,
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
pub struct EcsScriptMutVar {
    pub value: ecs_value_t,
    pub type_info: *const ecs_type_info_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_function_t {
    pub return_type: ecs_entity_t,
    pub params: ecs_vec_t,
    pub callback: ecs_function_callback_t,
    pub async_callback: ecs_async_function_callback_t,
    pub async_cancel: ecs_async_function_cancel_t,
    pub vector_callbacks: [ecs_vector_function_callback_t; 18],
    pub ctx: *mut ::core::ffi::c_void,
    pub binding_ctx: *mut ::core::ffi::c_void,
    pub binding_ctx_free: ecs_ctx_free_t,
}
pub type EcsScriptFunction = ecs_script_function_t;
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
pub struct ecs_script_visit_t {
    pub script: *mut ecs_script_impl_t,
    pub nodes: [*mut ecs_script_node_t; 132],
    pub prev: *mut ecs_script_node_t,
    pub next: *mut ecs_script_node_t,
    pub depth: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_runner_t {
    pub v: ecs_script_eval_visitor_t,
    pub frames: [*mut flecs_script_frame_t; 9],
    pub frame_storage: [flecs_script_frame_t; 16],
    pub frame_count: int32_t,
    pub last_entity: ecs_entity_t,
    pub can_suspend: bool,
    pub async_0: flecs_script_async_state_t,
}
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
pub struct flecs_script_frame_t {
    pub node: *mut ecs_script_node_t,
    pub pc: int32_t,
    pub state: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub scope: flecs_script_scope_state_t,
    pub entity: flecs_script_entity_state_t,
    pub for_: flecs_script_for_state_t,
    pub with: flecs_script_with_state_t,
    pub pair_scope: flecs_script_pair_scope_state_t,
    pub if_: C2RustUnnamed_7,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub force: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_pair_scope_state_t {
    pub with_relationship: ecs_entity_t,
    pub second: ecs_entity_t,
    pub with_relationship_sp: int32_t,
    pub force: bool,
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
pub type flecs_script_for_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptForMap: flecs_script_for_kind_t = 3;
pub const FlecsScriptForVector: flecs_script_for_kind_t = 2;
pub const FlecsScriptForArray: flecs_script_for_kind_t = 1;
pub const FlecsScriptForRange: flecs_script_for_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_scope_state_t {
    pub parent: ecs_entity_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_with_value_t {
    pub value: ecs_value_t,
    pub ti: *const ecs_type_info_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_for_slot_t {
    pub entities: ecs_vec_t,
    pub named: ecs_map_t,
    pub cache_entity: ecs_entity_t,
    pub cache_entry: *mut ecs_script_for_entry_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_for_entry_t {
    pub visit: int32_t,
    pub components: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_symbol_slot_t {
    pub entity: ecs_entity_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_component_slot_t {
    pub entity_slot: int32_t,
    pub component: ecs_id_t,
    pub scope_slot: int32_t,
}
pub const FlecsScriptRunDone: flecs_script_run_status_t = 0;
pub type flecs_script_run_status_t = ::core::ffi::c_uint;
pub const FlecsScriptRunSuspended: flecs_script_run_status_t = 2;
pub const FlecsScriptRunError: flecs_script_run_status_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_try_t {
    pub node: ecs_script_node_t,
    pub try_scope: *mut ecs_script_scope_t,
    pub catches: ecs_vec_t,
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
pub struct flecs_script_id_args_t {
    pub first: *mut ::core::ffi::c_char,
    pub second: *mut ::core::ffi::c_char,
    pub index: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_eval_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub expr: *const ::core::ffi::c_char,
    pub vars: *const ecs_script_vars_t,
    pub type_0: ecs_entity_t,
    pub lookup_action: Option<
        unsafe extern "C" fn(
            *const ecs_world_t,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_void,
        ) -> ecs_entity_t,
    >,
    pub lookup_ctx: *mut ::core::ffi::c_void,
    pub disable_folding: bool,
    pub disable_dynamic_variable_binding: bool,
    pub allow_unresolved_identifiers: bool,
    pub partial: bool,
    pub runtime: *mut ecs_script_runtime_t,
    pub script_visitor: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_symbol_t {
    pub kind: flecs_script_symbol_kind_t,
    pub entity: ecs_entity_t,
    pub slot: int32_t,
    pub sp: int32_t,
}
pub type flecs_script_symbol_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptSymbolGlobalVariable: flecs_script_symbol_kind_t = 4;
pub const FlecsScriptSymbolVariable: flecs_script_symbol_kind_t = 3;
pub const FlecsScriptSymbolEntitySlot: flecs_script_symbol_kind_t = 2;
pub const FlecsScriptSymbolEntity: flecs_script_symbol_kind_t = 1;
pub const FlecsScriptSymbolNone: flecs_script_symbol_kind_t = 0;
pub const FlecsScriptLookupDynamic: flecs_script_lookup_kind_t = 4;
pub const FlecsScriptLookupEntity: flecs_script_lookup_kind_t = 1;
pub const FlecsScriptLookupVariable: flecs_script_lookup_kind_t = 2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_with_t {
    pub node: ecs_script_node_t,
    pub expressions: *mut ecs_script_scope_t,
    pub scope: *mut ecs_script_scope_t,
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
pub struct ecs_script_async_t {
    pub node: ecs_script_node_t,
    pub scope: *mut ecs_script_scope_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_include_t {
    pub node: ecs_script_node_t,
    pub filename: *const ::core::ffi::c_char,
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
pub struct ecs_const_var_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub parent: ecs_entity_t,
    pub type_0: ecs_entity_t,
    pub value: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_mut_var_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub parent: ecs_entity_t,
    pub type_0: ecs_entity_t,
    pub value: *mut ::core::ffi::c_void,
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
pub struct ecs_script_annot_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub expr: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_module_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub eval: ecs_entity_t,
    pub symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_using_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub eval: ecs_entity_t,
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
pub struct ecs_script_tag_t {
    pub node: ecs_script_node_t,
    pub id: ecs_script_id_t,
    pub component_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptVisitor {
    pub visit: ecs_script_visitor_action_t,
    pub ctx: *mut ::core::ffi::c_void,
}
pub type ecs_script_visitor_action_t = Option<
    unsafe extern "C" fn(*const ecs_script_visitor_ctx_t) -> ::core::ffi::c_int,
>;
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
pub struct ecs_expr_initializer_t {
    pub node: ecs_expr_node_t,
    pub elements: ecs_vec_t,
    pub type_info: *const ecs_type_info_t,
    pub is_collection: bool,
    pub is_dynamic: bool,
    pub is_partial: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_if_t {
    pub node: ecs_script_node_t,
    pub if_true: *mut ecs_script_scope_t,
    pub if_false: *mut ecs_script_scope_t,
    pub expr: *mut ecs_expr_node_t,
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
pub type ecs_meta_serialize_element_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
        size_t,
    ) -> ::core::ffi::c_int,
>;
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
pub type ecs_meta_serialize_member_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_meta_serialize_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
    pub is: C2RustUnnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub members: *mut ecs_hashmap_t,
    pub constants: *mut ecs_map_t,
    pub opaque: ecs_meta_serialize_t,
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
pub const EcsBitmaskType: ecs_type_kind_t = 1;
pub type ecs_type_kind_t = ::core::ffi::c_uint;
pub const EcsTypeKindLast: ecs_type_kind_t = 8;
pub const EcsValueType: ecs_type_kind_t = 8;
pub const EcsMapType: ecs_type_kind_t = 7;
pub const EcsOpaqueType: ecs_type_kind_t = 6;
pub const EcsVectorType: ecs_type_kind_t = 5;
pub const EcsArrayType: ecs_type_kind_t = 4;
pub const EcsStructType: ecs_type_kind_t = 3;
pub const EcsEnumType: ecs_type_kind_t = 2;
pub const EcsPrimitiveType: ecs_type_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsType {
    pub kind: ecs_type_kind_t,
    pub existing: bool,
    pub partial: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_while_t {
    pub node: ecs_script_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub scope: *mut ecs_script_scope_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_tree_ctx_t {
    pub non_fragmenting_parent: bool,
    pub annotated: bool,
}
pub type flecs_script_scope_action_t = Option<
    unsafe extern "C" fn(
        *mut ecs_script_scope_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_region_t {
    pub scope_first: int32_t,
    pub scope_count: int32_t,
    pub for_first: int32_t,
    pub for_count: int32_t,
}
pub type flecs_script_lookup_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptLookupAll: flecs_script_lookup_kind_t = 3;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_fn_param_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub type_0: *const ::core::ffi::c_char,
    pub eval_type: ecs_entity_t,
    pub sp: int32_t,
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
pub struct ecs_script_ref_t {
    pub entity: ecs_entity_t,
    pub name: *const ::core::ffi::c_char,
    pub component: ecs_id_t,
    pub observer: ecs_entity_t,
    pub input: uint64_t,
    pub is_has: bool,
    pub is_resolve: bool,
}
pub type flecs_expr_ref_action_t = Option<
    unsafe extern "C" fn(
        *const ecs_script_ref_t,
        *mut ecs_expr_node_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_user_function_t {
    pub script: *mut ecs_script_t,
    pub node: *mut ecs_script_function_node_t,
    pub refs: ecs_vec_t,
    pub using: ecs_vec_t,
}
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_COMPONENT_MASK: ::core::ffi::c_ulonglong = !ECS_ID_FLAGS_MASK;
pub const ECS_TYPE_HOOK_CTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 10 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_EQUALS_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int) as ecs_flags32_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
pub const ECS_SCRIPT_FRAME_CHUNK_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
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
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/../eval/visit_eval.h\0"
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
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/../eval/visit_eval.h\0"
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
unsafe extern "C" fn flecs_script_valid_lookup_path(
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut template_nesting: int32_t = 0 as int32_t;
    let mut ch: ::core::ffi::c_char = 0;
    loop {
        ch = *path.offset(0 as ::core::ffi::c_int as isize);
        if !(ch != 0) {
            break;
        }
        if ch as ::core::ffi::c_int == '<' as i32 {
            template_nesting += 1;
        } else if ch as ::core::ffi::c_int == '>' as i32 {
            template_nesting -= 1;
            if template_nesting < 0 as int32_t {
                return false_0 != 0;
            }
        }
        path = path.offset(1);
    }
    return template_nesting == 0 as int32_t;
}
unsafe extern "C" fn flecs_script_eval_log(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_node_t,
    mut warn: bool,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    let mut msg: *mut ::core::ffi::c_char = flecs_vasprintf(fmt, args.as_va_list());
    if node.is_null() && (*v).base.depth > 0 as int32_t {
        node = (*v).base.nodes[((*v).base.depth - 1 as int32_t) as usize];
    }
    let mut name: *const ::core::ffi::c_char = (*(*v).base.script).pub_0.name;
    let mut code: *const ::core::ffi::c_char = (*(*v).base.script).pub_0.code;
    let mut pos: *const ::core::ffi::c_char = if !node.is_null() {
        (*node).pos
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
    let mut column: int64_t = 0 as int64_t;
    if !code.is_null() && !pos.is_null() && pos >= code
        && pos
            <= code
                .offset(
                    (strlen
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                        ) -> size_t)(code) as ecs_size_t as isize,
                ) as *const ::core::ffi::c_char
    {
        column = pos.offset_from(code) as ::core::ffi::c_long as int64_t;
    } else {
        code = ::core::ptr::null::<::core::ffi::c_char>();
    }
    if warn {
        ecs_parser_warning_(
            name,
            code,
            column,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            msg,
        );
    } else {
        ecs_parser_error_(
            name,
            code,
            column,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            msg,
        );
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(msg as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_error_(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_node_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    flecs_script_eval_log(v, node, false_0 != 0, fmt, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_warn_(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_node_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    flecs_script_eval_log(v, node, true_0 != 0, fmt, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_with_append(
    mut v: *mut ecs_script_eval_visitor_t,
    mut ti: *const ecs_type_info_t,
) -> *mut ecs_value_t {
    let mut elem: *mut ecs_script_with_value_t = ecs_vec_append(
        (*(*v).r).allocator as *mut ecs_allocator_t,
        &raw mut (*(*v).r).with,
        ::core::mem::size_of::<ecs_script_with_value_t>() as ecs_size_t,
    ) as *mut ecs_script_with_value_t;
    (*elem).ti = ti;
    return &raw mut (*elem).value;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_with_set_count(
    mut v: *mut ecs_script_eval_visitor_t,
    mut count: int32_t,
) {
    let mut with: *mut ecs_script_with_value_t = ecs_vec_first(&raw mut (*(*v).r).with)
        as *mut ecs_script_with_value_t;
    let mut i: int32_t = count;
    let mut until: int32_t = ecs_vec_count(&raw mut (*(*v).r).with);
    while i < until {
        let mut val: *mut ecs_value_t = &raw mut (*with.offset(i as isize)).value;
        let mut ti: *const ecs_type_info_t = (*with.offset(i as isize)).ti;
        if !ti.is_null() {
            if (*ti).hooks.dtor.is_some() {
                flecs_type_info_dtor((*val).ptr, 1 as int32_t, ti);
            }
            flecs_stack_free((*val).ptr, (*ti).size);
        }
        i += 1;
    }
    ecs_vec_set_count(
        (*(*v).r).allocator as *mut ecs_allocator_t,
        &raw mut (*(*v).r).with,
        ::core::mem::size_of::<ecs_script_with_value_t>() as ecs_size_t,
        count,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_get_type_info(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut id: ecs_id_t,
) -> *const ecs_type_info_t {
    let mut cr: *mut ecs_component_record_t = flecs_components_ensure((*v).world, id);
    if !cr.is_null() {
        if !(*cr).type_info.is_null() {
            return (*cr).type_info;
        }
    }
    let mut idstr: *mut ::core::ffi::c_char = ecs_id_str((*v).world, id);
    flecs_script_eval_error_(
        v,
        node as *const ecs_script_node_t,
        b"cannot set value of '%s': not a component\0" as *const u8
            as *const ::core::ffi::c_char,
        idstr,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(idstr as *mut ::core::ffi::c_void);
    return ::core::ptr::null::<ecs_type_info_t>();
}
unsafe extern "C" fn flecs_script_symbol_runtime_slot(
    mut v: *const ecs_script_eval_visitor_t,
    mut slot: int32_t,
) -> int32_t {
    if slot >= (*v).symbol_offset {
        return slot - (*v).symbol_offset;
    }
    return slot;
}
unsafe extern "C" fn flecs_script_symbol_slot(
    mut v: *const ecs_script_eval_visitor_t,
    mut slot: int32_t,
) -> *mut ecs_script_symbol_slot_t {
    if v.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"v != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            160 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !v.is_null() {} else {
            __assert_fail(
                b"v != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                160 as ::core::ffi::c_uint,
                b"ecs_script_symbol_slot_t *flecs_script_symbol_slot(const ecs_script_eval_visitor_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(slot >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"slot >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            161 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if slot >= 0 as int32_t {} else {
            __assert_fail(
                b"slot >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                161 as ::core::ffi::c_uint,
                b"ecs_script_symbol_slot_t *flecs_script_symbol_slot(const ecs_script_eval_visitor_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if slot >= (*v).symbol_offset {
        let mut index: int32_t = slot - (*v).symbol_offset;
        if !(index < ecs_vec_count(&raw mut (*(*v).state).symbol_slots)) {
            ecs_assert_log_(
                7 as int32_t,
                b"index < ecs_vec_count(&v->state->symbol_slots)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                166 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if index < ecs_vec_count(&raw mut (*(*v).state).symbol_slots) {} else {
                __assert_fail(
                    b"index < ecs_vec_count(&v->state->symbol_slots)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    166 as ::core::ffi::c_uint,
                    b"ecs_script_symbol_slot_t *flecs_script_symbol_slot(const ecs_script_eval_visitor_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        return ecs_vec_get(
            &raw mut (*(*v).state).symbol_slots,
            ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
            index,
        ) as *mut ecs_script_symbol_slot_t;
    }
    let mut slots: *mut ecs_vec_t = &raw mut (*(*v).base.script).state.symbol_slots;
    if !(slot < ecs_vec_count(slots)) {
        ecs_assert_log_(
            7 as int32_t,
            b"slot < ecs_vec_count(slots)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            172 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if slot < ecs_vec_count(slots) {} else {
            __assert_fail(
                b"slot < ecs_vec_count(slots)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                172 as ::core::ffi::c_uint,
                b"ecs_script_symbol_slot_t *flecs_script_symbol_slot(const ecs_script_eval_visitor_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_vec_get(
        slots,
        ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
        slot,
    ) as *mut ecs_script_symbol_slot_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_symbol_entity(
    mut v: *const ecs_script_eval_visitor_t,
    mut slot: int32_t,
) -> ecs_entity_t {
    return (*flecs_script_symbol_slot(v, slot)).entity;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_symbol_set(
    mut v: *mut ecs_script_eval_visitor_t,
    mut slot: int32_t,
    mut entity: ecs_entity_t,
) {
    if v.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"v != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            188 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !v.is_null() {} else {
            __assert_fail(
                b"v != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                188 as ::core::ffi::c_uint,
                b"void flecs_script_symbol_set(ecs_script_eval_visitor_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(slot >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"slot >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            189 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if slot >= 0 as int32_t {} else {
            __assert_fail(
                b"slot >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                189 as ::core::ffi::c_uint,
                b"void flecs_script_symbol_set(ecs_script_eval_visitor_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut symbol: *mut ecs_script_symbol_slot_t = flecs_script_symbol_slot(v, slot);
    (*symbol).entity = entity;
    if entity != 0 && (*v).scope_slot >= 0 as int32_t {
        (*symbol).scope_slot = (*v).scope_slot;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_symbol_lookup(
    mut script: *const ecs_script_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut from: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
    mut lookup_kind: ecs_flags32_t,
    mut symbol: *mut flecs_script_symbol_t,
) -> ::core::ffi::c_int {
    if script.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"script != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            206 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !script.is_null() {} else {
            __assert_fail(
                b"script != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                206 as ::core::ffi::c_uint,
                b"int flecs_script_symbol_lookup(const ecs_script_t *, const ecs_expr_eval_desc_t *, ecs_entity_t, const char *, ecs_flags32_t, flecs_script_symbol_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if name.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            207 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !name.is_null() {} else {
            __assert_fail(
                b"name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                207 as ::core::ffi::c_uint,
                b"int flecs_script_symbol_lookup(const ecs_script_t *, const ecs_expr_eval_desc_t *, ecs_entity_t, const char *, ecs_flags32_t, flecs_script_symbol_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if symbol.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"symbol != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            208 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !symbol.is_null() {} else {
            __assert_fail(
                b"symbol != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                208 as ::core::ffi::c_uint,
                b"int flecs_script_symbol_lookup(const ecs_script_t *, const ecs_expr_eval_desc_t *, ecs_entity_t, const char *, ecs_flags32_t, flecs_script_symbol_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *symbol = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: -(1 as int32_t),
        sp: -(1 as int32_t),
    };
    let mut v: *mut ecs_script_eval_visitor_t = (if !desc.is_null() {
        (*desc).script_visitor
    } else {
        NULL
    }) as *mut ecs_script_eval_visitor_t;
    let mut vars: *const ecs_script_vars_t = if !desc.is_null() {
        (*desc).vars
    } else {
        ::core::ptr::null::<ecs_script_vars_t>()
    };
    let mut explicit_var: bool = *name.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int == '$' as i32;
    let mut var_name: *const ::core::ffi::c_char = if explicit_var as ::core::ffi::c_int
        != 0
    {
        name.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char
    } else {
        name
    };
    if lookup_kind & FlecsScriptLookupVariable as ::core::ffi::c_int as ecs_flags32_t
        != 0 && !vars.is_null()
    {
        let mut var: *mut ecs_script_var_t = ecs_script_vars_lookup(vars, var_name);
        if !var.is_null() {
            (*symbol).kind = FlecsScriptSymbolVariable;
            (*symbol).sp = (*var).sp;
            return 0 as ::core::ffi::c_int;
        }
    }
    if explicit_var as ::core::ffi::c_int != 0
        || lookup_kind & FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t
            == 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if !v.is_null() && !(*v).type_visitor.is_null() && from == 0
        && lookup_kind & FlecsScriptLookupDynamic as ::core::ffi::c_int as ecs_flags32_t
            == 0
    {
        let mut result: ::core::ffi::c_int = flecs_script_type_symbol_lookup(
            (*v).type_visitor,
            name,
            symbol,
        );
        if result == 0 {
            return 0 as ::core::ffi::c_int;
        }
    }
    let mut world: *mut ecs_world_t = (*script).world;
    let mut result_0: ecs_entity_t = 0 as ecs_entity_t;
    let mut valid_path: bool = flecs_script_valid_lookup_path(name);
    if from != 0 && valid_path as ::core::ffi::c_int != 0 {
        result_0 = ecs_lookup_path_w_sep(
            world,
            from,
            name,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            false_0 != 0,
        );
    } else if valid_path {
        result_0 = ecs_lookup_path_w_sep(
            world,
            FlecsMeta,
            name,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            false_0 != 0,
        );
        if result_0 == 0 && !v.is_null() {
            result_0 = ecs_lookup_path_w_sep(
                world,
                (*v).parent,
                name,
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                true_0 != 0,
            );
        }
        if result_0 == 0 && !v.is_null() {
            let mut i: int32_t = 0;
            let mut using_count: int32_t = ecs_vec_count(&raw mut (*(*v).r).using);
            let mut using: *mut ecs_entity_t = ecs_vec_first(&raw mut (*(*v).r).using)
                as *mut ecs_entity_t;
            i = using_count - 1 as int32_t;
            while i >= 0 as int32_t {
                result_0 = ecs_lookup_path_w_sep(
                    world,
                    *using.offset(i as isize),
                    name,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    false_0 != 0,
                );
                if result_0 != 0 {
                    break;
                }
                i -= 1;
            }
        }
        if result_0 == 0 && !desc.is_null() && (*desc).lookup_action.is_some() {
            result_0 = (*desc)
                .lookup_action
                .expect("non-null function pointer")(world, name, (*desc).lookup_ctx);
        }
    }
    if result_0 == 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*symbol).entity = result_0;
    if !flecs_script_global_var_get(world, result_0, ::core::ptr::null_mut::<ecs_id_t>())
        .ptr
        .is_null()
    {
        (*symbol).kind = FlecsScriptSymbolGlobalVariable;
    } else {
        (*symbol).kind = FlecsScriptSymbolEntity;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_id_elem_lookup(
    mut script: *const ecs_script_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut first: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
    mut lookup_kind: ecs_flags32_t,
    mut from_out: *mut ecs_entity_t,
    mut symbol: *mut flecs_script_symbol_t,
) -> ::core::ffi::c_int {
    let mut from: ecs_entity_t = 0 as ecs_entity_t;
    if first != 0 {
        from = flecs_get_oneof((*script).world, first);
    }
    if !from_out.is_null() {
        *from_out.offset(0 as ::core::ffi::c_int as isize) = from;
    }
    return flecs_script_symbol_lookup(script, desc, from, name, lookup_kind, symbol);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_id_lookup(
    mut script: *const ecs_script_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut first_name: *const ::core::ffi::c_char,
    mut second_name: *const ::core::ffi::c_char,
    mut lookup_kind: ecs_flags32_t,
    mut first_out: *mut ecs_entity_t,
    mut id_out: *mut ecs_id_t,
    mut unresolved: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: 0,
        sp: 0,
    };
    if flecs_script_id_elem_lookup(
        script,
        desc,
        0 as ecs_entity_t,
        first_name,
        lookup_kind,
        ::core::ptr::null_mut::<ecs_entity_t>(),
        &raw mut symbol,
    ) != 0 || symbol.entity == 0
    {
        if !unresolved.is_null() {
            let ref mut fresh9 = *unresolved.offset(0 as ::core::ffi::c_int as isize);
            *fresh9 = first_name;
        }
        return -(1 as ::core::ffi::c_int);
    }
    let mut first: ecs_entity_t = symbol.entity;
    if !first_out.is_null() {
        *first_out.offset(0 as ::core::ffi::c_int as isize) = first;
    }
    if second_name.is_null() {
        *id_out.offset(0 as ::core::ffi::c_int as isize) = first as ecs_id_t;
        return 0 as ::core::ffi::c_int;
    }
    if flecs_script_id_elem_lookup(
        script,
        desc,
        first,
        second_name,
        lookup_kind,
        ::core::ptr::null_mut::<ecs_entity_t>(),
        &raw mut symbol,
    ) != 0 || symbol.entity == 0
    {
        if !unresolved.is_null() {
            let ref mut fresh10 = *unresolved.offset(0 as ::core::ffi::c_int as isize);
            *fresh10 = second_name;
        }
        return -(1 as ::core::ffi::c_int);
    }
    *id_out.offset(0 as ::core::ffi::c_int as isize) = ECS_PAIR
        | (first << 32 as ::core::ffi::c_int)
            .wrapping_add(symbol.entity as uint32_t as ecs_id_t);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_lookup_name(
    mut v: *mut ecs_script_eval_visitor_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: 0,
        sp: 0,
    };
    let mut desc: ecs_expr_eval_desc_t = flecs_script_expr_desc(v, 0 as ecs_entity_t);
    if flecs_script_symbol_lookup(
        &raw mut (*(*v).base.script).pub_0,
        &raw mut desc,
        0 as ecs_entity_t,
        name,
        (FlecsScriptLookupEntity as ::core::ffi::c_int
            | FlecsScriptLookupDynamic as ::core::ffi::c_int) as ecs_flags32_t,
        &raw mut symbol,
    ) != 0
    {
        return 0 as ecs_entity_t;
    }
    return symbol.entity;
}
unsafe extern "C" fn flecs_script_eval_name(
    mut v: *mut ecs_script_eval_visitor_t,
    mut expr: *mut *mut ecs_expr_node_t,
    mut out: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut value: ecs_value_t = ecs_value_t {
        type_0: FLECS_IDecs_string_tID_,
        ptr: out as *mut ::core::ffi::c_void,
    };
    return flecs_script_eval_expr(v, expr, &raw mut value);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_is_builtin(
    mut world: *const ecs_world_t,
    mut e: ecs_entity_t,
) -> bool {
    return ecs_has_id(
        world,
        e,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsFlecsCore as uint32_t as ecs_id_t),
    );
}
unsafe extern "C" fn flecs_script_is_script_scope(
    mut world: *const ecs_world_t,
    mut script: ecs_entity_t,
    mut e: ecs_entity_t,
) -> bool {
    while script != 0 {
        if script == e {
            return true_0 != 0;
        }
        script = ecs_get_target(world, script, EcsChildOf, 0 as int32_t);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_can_own_entity(
    mut world: *const ecs_world_t,
    mut script: ecs_entity_t,
    mut e: ecs_entity_t,
) -> bool {
    if flecs_script_is_builtin(world, e) {
        return false_0 != 0;
    }
    if flecs_script_is_script_scope(world, script, e) {
        return false_0 != 0;
    }
    if script == 0 {
        return true_0 != 0;
    }
    if ecs_has_id(world, e, EcsModule as ecs_id_t) {
        return false_0 != 0;
    }
    let mut owner: ecs_entity_t = ecs_get_target(
        world,
        e,
        FLECS_IDEcsScriptID_,
        0 as int32_t,
    );
    if owner != 0 && owner != script {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_apply_with(
    mut v: *mut ecs_script_eval_visitor_t,
    mut entity: ecs_entity_t,
) {
    let mut with: *mut ecs_script_with_value_t = ecs_vec_first(&raw mut (*(*v).r).with)
        as *mut ecs_script_with_value_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*v).r).with);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut value: *mut ecs_value_t = &raw mut (*with.offset(i as isize)).value;
        if !(*value).ptr.is_null() {
            let mut ti: *const ecs_type_info_t = (*with.offset(i as isize)).ti;
            if ti.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    437 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !ti.is_null() {} else {
                    __assert_fail(
                        b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        437 as ::core::ffi::c_uint,
                        b"void flecs_script_apply_with(ecs_script_eval_visitor_t *, ecs_entity_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            ecs_set_id(
                (*v).world,
                entity,
                (*value).type_0 as ecs_id_t,
                flecs_ito_(
                    ::core::mem::size_of::<size_t>() as size_t,
                    flecs_signed_size_t__ != 0,
                    (*ti).size < 0 as ecs_size_t,
                    (*ti).size as uint64_t,
                    b"illegal conversion from value (ti->size) to type size_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as size_t,
                (*value).ptr,
            );
        } else {
            ecs_add_id((*v).world, entity, (*value).type_0 as ecs_id_t);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_new_entity(
    mut v: *mut ecs_script_eval_visitor_t,
    mut parent: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
    mut non_fragmenting_parent: bool,
) -> ecs_entity_t {
    let mut desc: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    if non_fragmenting_parent {
        desc.id = ecs_new_w_parent((*v).world, parent, name);
    } else {
        desc.parent = parent;
        desc.name = name;
    }
    let mut result: ecs_entity_t = ecs_entity_init((*v).world, &raw mut desc);
    if result != 0 && (*v).script_tag != 0
        && flecs_script_can_own_entity((*v).world, (*v).script_entity, result)
            as ::core::ffi::c_int != 0
    {
        ecs_add_id((*v).world, result, (*v).script_tag);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_create_entity(
    mut v: *mut ecs_script_eval_visitor_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    let mut result: ecs_entity_t = flecs_script_new_entity(
        v,
        (*v).parent,
        name,
        !(*v).entity.is_null() && !(*(*v).entity).node.is_null()
            && (*(*(*v).entity).node).non_fragmenting_parent as ::core::ffi::c_int != 0,
    );
    if result != 0 {
        flecs_script_apply_with(v, result);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_id_elem(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut name: *const *const ::core::ffi::c_char,
    mut eval: ecs_entity_t,
    mut slot: int32_t,
    mut sp: int32_t,
    mut elem: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut result: ecs_entity_t = eval;
    (*v).id_ref = ::core::ptr::null::<ecs_script_template_ref_t>();
    if !name.is_null() {
        if (*name.offset(0 as ::core::ffi::c_int as isize)).is_null() {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"failed to evaluate entity name\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        result = flecs_script_lookup_name(
            v,
            *name.offset(0 as ::core::ffi::c_int as isize),
        );
    } else if slot != -(1 as int32_t) {
        result = flecs_script_symbol_entity(v, slot);
    } else if sp != -(1 as int32_t) {
        let mut var: *mut ecs_script_var_t = ecs_script_vars_from_sp((*v).vars, sp);
        result = 0 as ecs_entity_t;
        if !var.is_null() && !(*var).value.ptr.is_null() {
            if (*var).value.type_0 == FLECS_IDecs_entity_tID_ {
                result = *((*var).value.ptr as *mut ecs_entity_t);
            } else if (*var).value.type_0 == FLECS_IDecs_script_template_ref_tID_ {
                (*v).id_ref = (*var).value.ptr as *const ecs_script_template_ref_t;
                result = (*(*v).id_ref).type_0;
            }
        }
    }
    if result == EcsWildcard || result == EcsAny {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"cannot use wildcard entity as id element\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    *elem.offset(0 as ::core::ffi::c_int as isize) = result;
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_script_eval_index_elem(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut id: *const ecs_script_id_t,
    mut index: int32_t,
    mut out: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut var: *mut ecs_script_var_t = ecs_script_vars_from_sp(
        (*v).vars,
        (*id).index_sp,
    );
    let mut vec: *const ecs_vec_t = (if !var.is_null() {
        (*var).value.ptr
    } else {
        NULL
    }) as *const ecs_vec_t;
    let mut count: int32_t = if !vec.is_null() {
        ecs_vec_count(vec)
    } else {
        0 as int32_t
    };
    (*v).id_ref = ::core::ptr::null::<ecs_script_template_ref_t>();
    if index < 0 as int32_t || index >= count {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"index %d out of range for vector prop '%s' with %d element(s)\0"
                as *const u8 as *const ::core::ffi::c_char,
            index,
            (*id).first,
            count,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut ref_0: *const ecs_script_template_ref_t = ecs_vec_get(
        vec,
        ::core::mem::size_of::<ecs_script_template_ref_t>() as ecs_size_t,
        index,
    ) as *mut ecs_script_template_ref_t;
    let mut elem: ecs_entity_t = (*ref_0).type_0;
    if elem == 0 || !ecs_is_alive((*v).world, elem)
        || (*id).interface != 0
            && !flecs_script_template_interface_accepts(
                (*v).world,
                elem,
                (*id).interface,
            )
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"'%s' at index %d of vector prop '%s' is not %s\0" as *const u8
                as *const ::core::ffi::c_char,
            if elem != 0 {
                flecs_errstr(
                    ecs_get_path_w_sep(
                        (*v).world,
                        0 as ecs_entity_t,
                        elem,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                )
            } else {
                b"0\0" as *const u8 as *const ::core::ffi::c_char
            },
            index,
            (*id).first,
            flecs_errstr_1(
                flecs_script_template_expected_str((*v).world, (*id).interface),
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*v).id_ref = ref_0;
    *out = elem;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_id_resolve(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut id: *const ecs_script_id_t,
    mut first_name: *const ::core::ffi::c_char,
    mut second_name: *const ::core::ffi::c_char,
    mut index: int32_t,
    mut out: *mut ecs_id_t,
) -> ::core::ffi::c_int {
    let mut first: ecs_entity_t = 0;
    let mut second: ecs_entity_t = 0;
    if !(*id).index_expr.is_null() {
        if flecs_script_eval_index_elem(v, node, id, index, &raw mut first) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
    } else if flecs_script_eval_id_elem(
        v,
        node,
        if !(*id).first_expr.is_null() {
            &raw mut first_name
        } else {
            ::core::ptr::null_mut::<*const ::core::ffi::c_char>()
        },
        (*id).first_eval,
        (*id).first_symbol,
        (*id).first_sp,
        &raw mut first,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int)
    }
    if first == 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"unresolved identifier '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            (*id).first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*id).second.is_null() {
        *out = (*id).flag | first as ecs_id_t;
        return 0 as ::core::ffi::c_int;
    }
    if flecs_script_eval_id_elem(
        v,
        node,
        if !(*id).second_expr.is_null() {
            &raw mut second_name
        } else {
            ::core::ptr::null_mut::<*const ::core::ffi::c_char>()
        },
        (*id).second_eval,
        (*id).second_symbol,
        (*id).second_sp,
        &raw mut second,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if second == 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"unresolved identifier '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            (*id).second,
        );
        return -(1 as ::core::ffi::c_int);
    }
    *out = (*id).flag
        | (ECS_PAIR
            | (first << 32 as ::core::ffi::c_int)
                .wrapping_add(second as uint32_t as ecs_id_t));
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_eval_id_args(
    mut v: *mut ecs_script_eval_visitor_t,
    mut id: *mut ecs_script_id_t,
    mut args: *mut flecs_script_id_args_t,
) -> ::core::ffi::c_int {
    memset(
        args as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<flecs_script_id_args_t>() as ecs_size_t as size_t,
    );
    if !(*id).first_expr.is_null()
        && flecs_script_eval_name(v, &raw mut (*id).first_expr, &raw mut (*args).first)
            != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if !(*id).second_expr.is_null()
        && flecs_script_eval_name(v, &raw mut (*id).second_expr, &raw mut (*args).second)
            != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if !(*id).index_expr.is_null() {
        let mut value: ecs_value_t = ecs_value_t {
            type_0: FLECS_IDecs_i32_tID_,
            ptr: &raw mut (*args).index as *mut ::core::ffi::c_void,
        };
        return flecs_script_eval_expr(v, &raw mut (*id).index_expr, &raw mut value);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_eval_id(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ::core::ffi::c_void,
    mut id: *mut ecs_script_id_t,
) -> ::core::ffi::c_int {
    if (*id).first_expr.is_null() && (*id).second_expr.is_null()
        && (*id).index_expr.is_null()
    {
        return flecs_script_eval_id_resolve(
            v,
            node,
            id,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as int32_t,
            &raw mut (*id).eval,
        );
    }
    let mut args: flecs_script_id_args_t = flecs_script_id_args_t {
        first: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        second: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        index: 0,
    };
    let mut result: ::core::ffi::c_int = flecs_script_eval_id_args(v, id, &raw mut args);
    if result == 0 {
        result = flecs_script_eval_id_resolve(
            v,
            node,
            id,
            args.first,
            args.second,
            args.index,
            &raw mut (*id).eval,
        );
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(args.first as *mut ::core::ffi::c_void);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(args.second as *mut ::core::ffi::c_void);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_interface_id(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut id: *const ecs_script_id_t,
    mut out: *mut ecs_id_t,
) -> ::core::ffi::c_int {
    let mut tmpl: ecs_entity_t = 0;
    if flecs_script_eval_id_elem(
        v,
        node,
        ::core::ptr::null::<*const ::core::ffi::c_char>(),
        (*id).first_eval,
        (*id).first_symbol,
        (*id).first_sp,
        &raw mut tmpl,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut expected: *const ::core::ffi::c_char = flecs_script_template_interface_error(
        (*v).world,
        tmpl,
        (*id).interface,
    );
    if expected.is_null() {
        *out = (*id).flag | tmpl as ecs_id_t;
        return 0 as ::core::ffi::c_int;
    }
    if tmpl == 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"template prop '%s' has no value: expected %s\0" as *const u8
                as *const ::core::ffi::c_char,
            (*id).first,
            expected,
        );
    } else {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"'%s' passed to template prop '%s' is not %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    (*v).world,
                    0 as ecs_entity_t,
                    tmpl,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
            (*id).first,
            expected,
        );
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_expr_desc(
    mut v: *mut ecs_script_eval_visitor_t,
    mut type_0: ecs_entity_t,
) -> ecs_expr_eval_desc_t {
    return ecs_expr_eval_desc_t {
        name: (*(*v).base.script).pub_0.name,
        expr: ::core::ptr::null::<::core::ffi::c_char>(),
        vars: (*v).vars,
        type_0: type_0,
        lookup_action: None,
        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        disable_folding: false,
        disable_dynamic_variable_binding: true_0 != 0,
        allow_unresolved_identifiers: false,
        partial: false,
        runtime: (*v).r,
        script_visitor: v as *mut ::core::ffi::c_void,
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_expr(
    mut v: *mut ecs_script_eval_visitor_t,
    mut expr_ptr: *mut *mut ecs_expr_node_t,
    mut value: *mut ecs_value_t,
) -> ::core::ffi::c_int {
    if (*expr_ptr).is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"*expr_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            719 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*expr_ptr).is_null() {} else {
            __assert_fail(
                b"*expr_ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                719 as ::core::ffi::c_uint,
                b"int flecs_script_eval_expr(ecs_script_eval_visitor_t *, ecs_expr_node_t **, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (**expr_ptr).type_info.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"(*expr_ptr)->type_info != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            720 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(**expr_ptr).type_info.is_null() {} else {
            __assert_fail(
                b"(*expr_ptr)->type_info != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                720 as ::core::ffi::c_uint,
                b"int flecs_script_eval_expr(ecs_script_eval_visitor_t *, ecs_expr_node_t **, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc: ecs_expr_eval_desc_t = flecs_script_expr_desc(v, (*value).type_0);
    return flecs_expr_visit_eval(
        &raw mut (*(*v).base.script).pub_0,
        *expr_ptr,
        &raw mut desc,
        value,
    );
}
unsafe extern "C" fn flecs_script_eval_scope_enter(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_scope_t,
    mut state: *mut flecs_script_scope_state_t,
) {
    (*state).parent = (*v).parent;
    (*state).scope_slot = (*v).scope_slot;
    (*v).scope_slot = (*node).scope_slot;
    if (*node).scope_slot >= 0 as int32_t
        && (*node).scope_slot < ecs_vec_count(&raw mut (*(*v).state).scope_slots)
    {
        *(ecs_vec_get(
            &raw mut (*(*v).state).scope_slots,
            ::core::mem::size_of::<int32_t>() as ecs_size_t,
            (*node).scope_slot,
        ) as *mut int32_t)
            .offset(0 as ::core::ffi::c_int as isize) = (*v).visit;
    }
    let mut i: int32_t = (*v).base.depth - 2 as int32_t;
    while i >= 0 as int32_t {
        if (*(*v).base.nodes[i as usize]).kind as ::core::ffi::c_uint
            == EcsAstScope as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*node).parent = (*v).base.nodes[i as usize] as *mut ecs_script_scope_t;
            break;
        } else {
            i -= 1;
        }
    }
    (*v).vars = flecs_script_vars_push(
        (*v).vars,
        &raw mut (*(*v).r).stack,
        (*(*v).r).allocator,
    );
}
unsafe extern "C" fn flecs_script_eval_scope_leave(
    mut v: *mut ecs_script_eval_visitor_t,
    mut state: *const flecs_script_scope_state_t,
) {
    (*v).vars = ecs_script_vars_pop((*v).vars);
    (*v).parent = (*state).parent;
    (*v).scope_slot = (*state).scope_slot;
}
unsafe extern "C" fn flecs_script_apply_tree_scope(
    mut scope: *mut ecs_script_scope_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut tree: *const flecs_script_tree_ctx_t = ctx as *const flecs_script_tree_ctx_t;
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(&raw mut (*scope).stmts)
        as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0 as int32_t;
    while i < ecs_vec_count(&raw mut (*scope).stmts) {
        let mut stmt: *mut ecs_script_node_t = *stmts.offset(i as isize);
        if !((*stmt).kind as ::core::ffi::c_uint
            == EcsAstTemplate as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*stmt).kind as ::core::ffi::c_uint
                == EcsAstFunction as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            if (*stmt).kind as ::core::ffi::c_uint
                == EcsAstEntity as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut entity: *mut ecs_script_entity_t = stmt
                    as *mut ecs_script_entity_t;
                (*entity).non_fragmenting_parent = (*tree).non_fragmenting_parent;
                if (*tree).annotated {
                    (*entity).tree_annot = true_0 != 0;
                }
            }
            if (*stmt).kind as ::core::ffi::c_uint
                == EcsAstScope as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                flecs_script_apply_tree_scope(stmt as *mut ecs_script_scope_t, ctx);
            } else {
                flecs_script_visit_scopes(
                    stmt,
                    Some(
                        flecs_script_apply_tree_scope
                            as unsafe extern "C" fn(
                                *mut ecs_script_scope_t,
                                *mut ::core::ffi::c_void,
                            ) -> ::core::ffi::c_int,
                    ),
                    ctx,
                );
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_apply_tree(
    mut node: *mut ecs_script_entity_t,
    mut non_fragmenting_parent: bool,
    mut annotated: bool,
) {
    let mut ctx: flecs_script_tree_ctx_t = flecs_script_tree_ctx_t {
        non_fragmenting_parent: non_fragmenting_parent,
        annotated: annotated,
    };
    (*node).non_fragmenting_parent = non_fragmenting_parent;
    if annotated {
        (*node).tree_annot = true_0 != 0;
    }
    if !(*node).scope.is_null() {
        flecs_script_apply_tree_scope(
            (*node).scope,
            &raw mut ctx as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_apply_tree_annot(
    mut annot: *mut ecs_script_annot_t,
    mut node: *mut ecs_script_entity_t,
) {
    if strcmp((*annot).name, b"tree\0" as *const u8 as *const ::core::ffi::c_char) != 0 {
        return;
    }
    if strcmp((*annot).expr, b"Parent\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        flecs_script_apply_tree(node, true_0 != 0, true_0 != 0);
    } else if strcmp(
        (*annot).expr,
        b"ChildOf\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        flecs_script_apply_tree(node, false_0 != 0, true_0 != 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_apply_annot(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_entity_t,
    mut entity: ecs_entity_t,
    mut annot: *mut ecs_script_annot_t,
) -> ::core::ffi::c_int {
    let mut e: ecs_entity_t = entity;
    if strcmp((*annot).name, b"name\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        ecs_doc_set_name((*v).world, e, (*annot).expr);
    } else if strcmp(
        (*annot).name,
        b"brief\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        ecs_doc_set_brief((*v).world, e, (*annot).expr);
    } else if strcmp(
        (*annot).name,
        b"detail\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        ecs_doc_set_detail((*v).world, e, (*annot).expr);
    } else if strcmp((*annot).name, b"link\0" as *const u8 as *const ::core::ffi::c_char)
        == 0
    {
        ecs_doc_set_link((*v).world, e, (*annot).expr);
    } else if strcmp(
        (*annot).name,
        b"color\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        ecs_doc_set_color((*v).world, e, (*annot).expr);
    } else if strcmp((*annot).name, b"uuid\0" as *const u8 as *const ::core::ffi::c_char)
        == 0
    {
        ecs_doc_set_uuid((*v).world, e, (*annot).expr);
    } else if strcmp((*annot).name, b"tree\0" as *const u8 as *const ::core::ffi::c_char)
        == 0
    {
        if strcmp((*annot).expr, b"Parent\0" as *const u8 as *const ::core::ffi::c_char)
            != 0
            && strcmp(
                (*annot).expr,
                b"ChildOf\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0
        {
            flecs_script_eval_error_(
                v,
                annot as *const ecs_script_node_t,
                b"invalid value for tree annotation: '%s' (expected 'Parent' or 'ChildOf')\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*annot).expr,
            );
            return -(1 as ::core::ffi::c_int);
        }
        flecs_script_apply_tree_annot(annot, node);
    } else {
        flecs_script_eval_error_(
            v,
            annot as *const ecs_script_node_t,
            b"unknown annotation '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            (*annot).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_add_entity_kind(
    mut v: *mut ecs_script_eval_visitor_t,
    mut entity: ecs_entity_t,
    mut kind: ecs_entity_t,
    mut w_expr: bool,
) {
    let mut world: *mut ecs_world_t = ecs_get_world(
        (*v).world as *const ::core::ffi::c_void,
    ) as uintptr_t as *mut ecs_world_t;
    let mut stage: *mut ecs_stage_t = *(*world)
        .stages
        .offset(0 as ::core::ffi::c_int as isize);
    let mut ensure_add: *const ecs_stage_ensure_t = (*stage).ensure_add;
    let mut ensure_add_type: ecs_stage_ensure_t = ecs_stage_ensure_t {
        entity: entity,
        ids: ecs_type_t {
            array: &raw mut kind,
            count: 1 as int32_t,
        },
    };
    if w_expr {
        (*stage).ensure_add = &raw mut ensure_add_type;
    }
    ecs_add_id((*v).world, entity, kind as ecs_id_t);
    (*stage).ensure_add = ensure_add;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_scope_add_ids(
    mut v: *mut ecs_script_eval_visitor_t,
    mut entity: ecs_entity_t,
    mut scope: *mut ecs_script_scope_t,
    mut ids: *const ecs_id_t,
    mut count: int32_t,
) {
    let mut world: *mut ecs_world_t = ecs_get_world(
        (*v).world as *const ::core::ffi::c_void,
    ) as uintptr_t as *mut ecs_world_t;
    let mut stage: *mut ecs_stage_t = *(*world)
        .stages
        .offset(0 as ::core::ffi::c_int as isize);
    let mut ensure_add: *const ecs_stage_ensure_t = (*stage).ensure_add;
    let mut ensure_add_type: ecs_stage_ensure_t = ecs_stage_ensure_t {
        entity: entity,
        ids: ecs_type_t {
            array: ecs_vec_first(&raw mut (*scope).set_components) as *mut ecs_id_t,
            count: ecs_vec_count(&raw mut (*scope).set_components),
        },
    };
    if ensure_add_type.ids.count != 0 {
        (*stage).ensure_add = &raw mut ensure_add_type;
    }
    flecs_add_ids((*v).world, entity, ids, count);
    (*stage).ensure_add = ensure_add;
}
unsafe extern "C" fn flecs_script_self_template_check(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut entity: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut tmpl: *const EcsScript = ecs_get_id(
        (*v).world,
        entity,
        FLECS_IDEcsScriptID_ as ecs_id_t,
    ) as *const EcsScript;
    if !tmpl.is_null() && !(*tmpl).template_.is_null() {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"cannot instantiate template '%s' on itself\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_entity_enter_w_name(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_entity_t,
    mut name: *const ecs_value_t,
    mut state: *mut flecs_script_entity_state_t,
) -> ::core::ffi::c_int {
    let mut i: int32_t = 0;
    let mut count: int32_t = 0;
    let mut current_block: u64;
    (*state).node = node;
    (*state).eval = 0 as ecs_entity_t;
    (*state).eval_kind = 0 as ecs_entity_t;
    (*state).prev_entity = (*v).entity;
    (*state).prev_is_with_scope = (*v).is_with_scope;
    (*state).prev_template_entity = (*v).template_entity;
    (*state).prev_force = (*v).force;
    (*state).symbol = -(1 as ::core::ffi::c_int) as int32_t;
    (*state).for_slot = -(1 as ::core::ffi::c_int) as int32_t;
    (*state).created = false_0 != 0;
    if !(*v).entity.is_null() && (*(*v).entity).eval_kind != 0 && (*node).kind.is_null()
        && ecs_vec_count(&raw mut (*(*node).scope).stmts) == 0
        && ecs_has_id(
            (*v).world,
            (*(*v).entity).eval_kind,
            FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ) as ::core::ffi::c_int != 0
    {
        let mut parent_kind: *const ::core::ffi::c_char = (*(*(*v).entity).node).kind;
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"invalid declaration for '%s', did you mean '%s %s(%s ...)'?\0" as *const u8
                as *const ::core::ffi::c_char,
            if !(*node).name.is_null() {
                (*node).name
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            if !parent_kind.is_null() {
                parent_kind
            } else {
                b"struct\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*(*(*v).entity).node).name,
            if !(*node).name.is_null() {
                (*node).name
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !(*node).kind.is_null() {
        (*state).eval_kind = (*node).eval_kind;
        if (*node).kind_symbol != -(1 as int32_t) {
            (*state).eval_kind = flecs_script_symbol_entity(v, (*node).kind_symbol);
        } else if (*node).kind_sp != -(1 as int32_t) {
            let mut var: *mut ecs_script_var_t = ecs_script_vars_from_sp(
                (*v).vars,
                (*node).kind_sp,
            );
            if !var.is_null() && !(*var).value.ptr.is_null()
                && (*var).value.type_0 == FLECS_IDecs_entity_tID_
            {
                (*state).eval_kind = *((*var).value.ptr as *mut ecs_entity_t);
            }
        }
        if (*state).eval_kind == 0 {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"unresolved identifier '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).kind,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if (*node).symbol != -(1 as int32_t) {
        (*state).symbol = flecs_script_symbol_runtime_slot(v, (*node).symbol);
        (*state).eval = flecs_script_symbol_entity(v, (*node).symbol);
        if (*state).eval != 0
            && (!ecs_is_alive((*v).world, (*state).eval)
                || ecs_get_target((*v).world, (*state).eval, EcsChildOf, 0 as int32_t)
                    != (*v).parent)
        {
            (*state).eval = 0 as ecs_entity_t;
        }
    } else if (*node).eval != 0
        && ecs_is_alive((*v).world, (*node).eval) as ::core::ffi::c_int != 0
    {
        (*state).eval = (*node).eval;
    }
    let mut apply_with: bool = (*state).eval != 0 as ecs_entity_t;
    if !(*node).name_expr.is_null() {
        let mut is_ref: bool = !name.is_null()
            && (*name).type_0 == FLECS_IDecs_entity_tID_;
        if name.is_null()
            || !is_ref && (*((*name).ptr as *mut *mut ::core::ffi::c_char)).is_null()
        {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"failed to evaluate entity name\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        let mut eval: ecs_entity_t = if is_ref as ::core::ffi::c_int != 0 {
            *((*name).ptr as *mut ecs_entity_t)
        } else {
            flecs_script_create_entity(
                v,
                *((*name).ptr as *mut *mut ::core::ffi::c_char),
            )
        };
        if eval == 0 {
            return -(1 as ::core::ffi::c_int);
        }
        if is_ref {
            flecs_script_apply_with(v, eval);
        } else if (*state).eval != 0 && (*state).eval != eval
            && ecs_is_alive((*v).world, (*state).eval) as ::core::ffi::c_int != 0
        {
            ecs_delete((*v).world, (*state).eval);
        }
        (*state).eval = eval;
        (*state).created = true_0 != 0;
    } else if (*state).eval == 0 {
        (*state).eval = flecs_script_create_entity(v, (*node).name);
        (*state).created = true_0 != 0;
    }
    if apply_with as ::core::ffi::c_int != 0 && (*node).name_expr.is_null()
        && (*v).force as ::core::ffi::c_int != 0
    {
        flecs_script_apply_with(v, (*state).eval);
    }
    if (*node).symbol != -(1 as int32_t) {
        flecs_script_symbol_set(v, (*node).symbol, (*state).eval);
    }
    if (*v).for_slot >= 0 as int32_t
        && (*v).for_slot < ecs_vec_count(&raw mut (*(*v).state).for_slots)
        && !flecs_script_is_builtin((*v).world, (*state).eval)
    {
        let mut named: bool = false_0 != 0;
        flecs_script_for_slot_track(
            (*v).world,
            ecs_vec_get(
                &raw mut (*(*v).state).for_slots,
                ::core::mem::size_of::<ecs_script_for_slot_t>() as ecs_size_t,
                (*v).for_slot,
            ) as *mut ecs_script_for_slot_t,
            (*state).eval,
            (*v).visit,
            &raw mut named,
        );
        if named {
            (*state).for_slot = (*v).for_slot;
        }
    }
    if (*v).body_template != 0
        && ((*state).created as ::core::ffi::c_int != 0
            || (*v).force as ::core::ffi::c_int != 0)
    {
        ecs_add_id(
            (*v).world,
            (*state).eval,
            ECS_PAIR
                | (EcsScriptTemplate << 32 as ::core::ffi::c_int)
                    .wrapping_add((*v).body_template as uint32_t as ecs_id_t),
        );
    }
    (*v).entity = state;
    if (*state).eval_kind != 0
        && flecs_script_eval_force(
            v,
            &raw mut (*node).node,
            (*state).created as ::core::ffi::c_int != 0
                || (*v).force as ::core::ffi::c_int != 0,
        ) as ::core::ffi::c_int != 0
    {
        if (*state).eval_kind == (*state).eval
            && flecs_script_self_template_check(
                v,
                node as *const ::core::ffi::c_void,
                (*state).eval_kind,
                (*node).kind,
            ) != 0
        {
            current_block = 9334344835038516767;
        } else if ecs_id_is_wildcard((*state).eval_kind as ecs_id_t) {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"cannot use wildcard '%s' as kind of entity '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).kind,
                (*node).name,
            );
            current_block = 9334344835038516767;
        } else {
            flecs_script_add_entity_kind(
                v,
                (*state).eval,
                (*state).eval_kind,
                (*node).kind_w_expr,
            );
            current_block = 5181772461570869434;
        }
    } else {
        current_block = 5181772461570869434;
    }
    match current_block {
        5181772461570869434 => {
            i = 0;
            count = ecs_vec_count(&raw mut (*(*v).r).annot);
            if count != 0 {
                let mut annots: *mut *mut ecs_script_annot_t = ecs_vec_first(
                    &raw mut (*(*v).r).annot,
                ) as *mut *mut ecs_script_annot_t;
                i = 0 as ::core::ffi::c_int as int32_t;
                loop {
                    if !(i < count) {
                        current_block = 18038362259723567392;
                        break;
                    }
                    if flecs_script_apply_annot(
                        v,
                        node,
                        (*state).eval,
                        *annots.offset(i as isize),
                    ) != 0
                    {
                        current_block = 9334344835038516767;
                        break;
                    }
                    i += 1;
                }
                match current_block {
                    9334344835038516767 => {}
                    _ => {
                        ecs_vec_clear(&raw mut (*(*v).r).annot);
                        current_block = 15462640364611497761;
                    }
                }
            } else {
                current_block = 15462640364611497761;
            }
            match current_block {
                9334344835038516767 => {}
                _ => {
                    (*v).is_with_scope = false_0 != 0;
                    (*v).template_entity = 0 as ecs_entity_t;
                    (*v).force = flecs_script_eval_force(
                        v,
                        &raw mut (*node).node,
                        (*state).prev_force,
                    );
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
        _ => {}
    }
    (*v).entity = (*state).prev_entity;
    (*v).force = (*state).prev_force;
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_entity_enter(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_entity_t,
    mut state: *mut flecs_script_entity_state_t,
) -> ::core::ffi::c_int {
    let mut name: ecs_value_t = ecs_value_t {
        type_0: 0 as ecs_entity_t,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if !(*node).name_expr.is_null() {
        name.type_0 = (*(*node).name_expr).type_0;
        if flecs_script_eval_expr(v, &raw mut (*node).name_expr, &raw mut name) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut result: ::core::ffi::c_int = flecs_script_eval_entity_enter_w_name(
        v,
        node,
        if !name.ptr.is_null() {
            &raw mut name
        } else {
            ::core::ptr::null_mut::<ecs_value_t>()
        },
        state,
    );
    if !name.ptr.is_null() {
        ecs_ptr_free((*v).world, name.type_0, name.ptr);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_entity_leave(
    mut v: *mut ecs_script_eval_visitor_t,
    mut state: *mut flecs_script_entity_state_t,
) {
    let mut node: *mut ecs_script_entity_t = (*state).node;
    (*v).template_entity = (*state).prev_template_entity;
    (*v).is_with_scope = (*state).prev_is_with_scope;
    (*v).force = (*state).prev_force;
    if (*state).eval_kind != 0 {
        if !(*node).kind_w_expr {
            if !ecs_get_type_info((*v).world, (*state).eval_kind as ecs_id_t).is_null() {
                ecs_modified_id(
                    (*v).world,
                    (*state).eval,
                    (*state).eval_kind as ecs_id_t,
                );
            }
        }
    }
    (*v).entity = (*state).prev_entity;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_get_src(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
) -> ecs_entity_t {
    if entity == EcsVariable {
        if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            return ecs_get_alive(
                world,
                ((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t,
            )
        } else {
            return (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t
        }
    }
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_can_default_ctor(
    mut world: *mut ecs_world_t,
    mut component: ecs_id_t,
) -> bool {
    let mut type_0: ecs_entity_t = ecs_get_typeid(world, component);
    if type_0 != 0 {
        let mut ti: *const ecs_type_info_t = ecs_get_type_info(
            world,
            type_0 as ecs_id_t,
        );
        if ti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1167 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !ti.is_null() {} else {
                __assert_fail(
                    b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1167 as ::core::ffi::c_uint,
                    b"_Bool flecs_script_can_default_ctor(ecs_world_t *, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*ti).hooks.flags & ECS_TYPE_HOOK_CTOR_ILLEGAL != 0 {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_track_component(
    mut v: *mut ecs_script_eval_visitor_t,
    mut component_slot: int32_t,
    mut component: ecs_id_t,
) {
    if !(*v).entity.is_null() && (*(*v).entity).for_slot >= 0 as int32_t
        && (*(*v).entity).for_slot < ecs_vec_count(&raw mut (*(*v).state).for_slots)
    {
        flecs_script_for_slot_track_component(
            ecs_vec_get(
                &raw mut (*(*v).state).for_slots,
                ::core::mem::size_of::<ecs_script_for_slot_t>() as ecs_size_t,
                (*(*v).entity).for_slot,
            ) as *mut ecs_script_for_slot_t,
            (*(*v).entity).eval,
            component,
            (*v).visit,
        );
        return;
    }
    if (*v).entity.is_null() || (*(*v).entity).symbol < 0 as int32_t
        || component_slot < 0 as int32_t
        || component_slot >= ecs_vec_count(&raw mut (*(*v).state).component_slots)
    {
        return;
    }
    let mut entity_slot: int32_t = (*(*v).entity).symbol;
    let mut slot: *mut ecs_script_component_slot_t = ecs_vec_get(
        &raw mut (*(*v).state).component_slots,
        ::core::mem::size_of::<ecs_script_component_slot_t>() as ecs_size_t,
        component_slot,
    ) as *mut ecs_script_component_slot_t;
    if (*slot).component != 0
        && ((*slot).component != component || (*slot).entity_slot != entity_slot)
    {
        let mut src: ecs_entity_t = flecs_script_state_component_src(
            (*v).world,
            (*v).state,
            slot,
        );
        if src != 0 && ecs_is_alive((*v).world, src) as ::core::ffi::c_int != 0 {
            ecs_remove_id((*v).world, src, (*slot).component);
        }
    }
    (*slot).entity_slot = entity_slot;
    (*slot).component = component;
    (*slot).scope_slot = (*v).scope_slot;
}
unsafe extern "C" fn flecs_script_default_ctor_check(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut id: *const ecs_script_id_t,
    mut eval: ecs_id_t,
) -> ::core::ffi::c_int {
    if flecs_script_can_default_ctor((*v).world, eval) {
        return 0 as ::core::ffi::c_int;
    }
    if !(*id).second.is_null() {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"cannot add (%s, %s), type is not default constructible\0" as *const u8
                as *const ::core::ffi::c_char,
            (*id).first,
            (*id).second,
        );
    } else {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"cannot add %s, type is not default constructible\0" as *const u8
                as *const ::core::ffi::c_char,
            (*id).first,
        );
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_script_set_template_ref(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut src: ecs_entity_t,
    mut id: ecs_id_t,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut ti: *const ecs_type_info_t = flecs_script_get_type_info(v, node, id);
    if ti.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    alloca_allocations.push(::std::vec::from_elem(0, (*ti).size as size_t as usize));
    let mut value: *mut ::core::ffi::c_void = alloca_allocations
        .last_mut()
        .unwrap()
        .as_mut_ptr();
    if !flecs_type_info_ctor(value, 1 as int32_t, ti) {
        memset(value, 0 as ::core::ffi::c_int, (*ti).size as size_t);
    }
    let mut result: ::core::ffi::c_int = flecs_script_template_ref_apply(
        (*v).world,
        (*v).id_ref,
        ti,
        value,
    );
    if result == 0 {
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
    }
    flecs_type_info_dtor(value, 1 as int32_t, ti);
    return result;
}
unsafe extern "C" fn flecs_script_eval_struct_base(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_tag_t,
    mut id: ecs_id_t,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = (*(*(*v).entity).node).name;
    let mut base: ecs_entity_t = ecs_get_alive(
        (*v).world,
        id as uint32_t as ecs_entity_t,
    );
    if !ecs_has_id((*v).world, base, FLECS_IDEcsStructID_ as ecs_id_t) {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"base '%s' of struct '%s' is not a struct type\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).id.second,
            name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if base == (*(*v).entity).eval {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"struct '%s' cannot inherit from itself\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_struct_is_derived_from((*v).world, base, (*(*v).entity).eval) {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"inheritance cycle between struct '%s' and base '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
            (*node).id.second,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut i: int32_t = 0 as int32_t;
    let mut existing: ecs_entity_t = 0;
    loop {
        let fresh7 = i;
        i = i + 1;
        existing = ecs_get_target((*v).world, (*(*v).entity).eval, EcsIsA, fresh7);
        if !(existing != 0) {
            break;
        }
        if existing != base
            && ecs_has_id((*v).world, existing, FLECS_IDEcsStructID_ as ecs_id_t)
                as ::core::ffi::c_int != 0
        {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"struct '%s' cannot have multiple base types\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_tag_id(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_tag_t,
    mut id: ecs_id_t,
    mut resolved: bool,
) -> ::core::ffi::c_int {
    if id == FLECS_IDEcsParentID_ {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"Parent component cannot be added as tag (set to valid parent)\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*node).id.interface != 0 && id != 0
        && !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        && !ecs_is_alive((*v).world, id as ecs_entity_t)
    {
        flecs_script_eval_interface_id(
            v,
            node as *const ::core::ffi::c_void,
            &raw const (*node).id,
            &raw mut id,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !resolved
        && flecs_script_default_ctor_check(
            v,
            node as *const ::core::ffi::c_void,
            &raw const (*node).id,
            id,
        ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (*v).entity.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"v->entity != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1329 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*v).entity.is_null() {} else {
            __assert_fail(
                b"v->entity != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1329 as ::core::ffi::c_uint,
                b"int flecs_script_eval_tag_id(ecs_script_eval_visitor_t *, const ecs_script_tag_t *, ecs_id_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*v).entity).eval_kind == FLECS_IDEcsStructID_
        && (id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        && ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsIsA
        && flecs_script_eval_struct_base(v, node, id) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut src: ecs_entity_t = flecs_script_get_src(
        (*v).world,
        (*(*v).entity).eval,
        id,
    );
    if (*node).id.interface != 0 && !(*v).id_ref.is_null()
        && !(*(*v).id_ref).value.is_null()
    {
        if flecs_script_set_template_ref(v, node as *const ::core::ffi::c_void, src, id)
            != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        ecs_add_id((*v).world, src, id);
    }
    flecs_script_track_component(v, (*node).component_slot, id);
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_script_eval_tag(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_tag_t,
) -> ::core::ffi::c_int {
    let mut resolved: bool = (*node).id.eval != 0 as ecs_id_t;
    if flecs_script_eval_id(v, node as *mut ::core::ffi::c_void, &raw mut (*node).id)
        != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_script_eval_tag_id(v, node, (*node).id.eval, resolved);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_component_check(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_component_t,
    mut id: ecs_id_t,
    mut resolved: bool,
) -> ::core::ffi::c_int {
    if !resolved
        && flecs_script_default_ctor_check(
            v,
            node as *const ::core::ffi::c_void,
            &raw const (*node).id,
            id,
        ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (*v).entity.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"v->entity != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1373 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*v).entity.is_null() {} else {
            __assert_fail(
                b"v->entity != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1373 as ::core::ffi::c_uint,
                b"int flecs_script_eval_component_check(ecs_script_eval_visitor_t *, const ecs_script_component_t *, ecs_id_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_script_get_src((*v).world, (*(*v).entity).eval, id) == id {
        return flecs_script_self_template_check(
            v,
            node as *const ::core::ffi::c_void,
            id as ecs_entity_t,
            (*node).id.first,
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_partial_check(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_component_t,
    mut id: ecs_id_t,
    mut check_released: bool,
) -> ::core::ffi::c_int {
    let mut src: ecs_entity_t = flecs_script_get_src(
        (*v).world,
        (*(*v).entity).eval,
        id,
    );
    if !ecs_has_id((*v).world, src, id)
        || check_released as ::core::ffi::c_int != 0
            && flecs_script_component_released(v, src, id) as ::core::ffi::c_int != 0
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"cannot assign to '%s': entity does not have component\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str((*v).world, id)),
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_component_visit(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_component_t,
    mut id: ecs_id_t,
    mut visitor: *const EcsScriptVisitor,
) -> ::core::ffi::c_int {
    if (*v).entity.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"v->entity != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1406 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*v).entity.is_null() {} else {
            __assert_fail(
                b"v->entity != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1406 as ::core::ffi::c_uint,
                b"int flecs_script_eval_component_visit(ecs_script_eval_visitor_t *, const ecs_script_component_t *, ecs_id_t, const EcsScriptVisitor *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*v).entity).eval == EcsVariable {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"cannot use '%s' in singleton scope\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).id.first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !(*node).expr.is_null()
        && (*(*node).expr).kind as ::core::ffi::c_uint
            != EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*(*node).expr).kind as ::core::ffi::c_uint
            != EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"expected initializer for '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).id.first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut ctx: ecs_script_visitor_ctx_t = ecs_script_visitor_ctx_t {
        world: (*v).world,
        entity: (*(*v).entity).eval,
        kind: id as ecs_entity_t,
        initializer: (*node).expr as *mut ecs_expr_initializer_t,
        eval: v as *mut ecs_script_eval_visitor_t,
        ctx: (*visitor).ctx,
    };
    if (*visitor).visit.is_none() {
        ecs_assert_log_(
            1 as int32_t,
            b"visitor->visit != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1431 as int32_t,
            b"EcsScriptVisitor component without visit callback\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*visitor).visit.is_some() {} else {
            __assert_fail(
                b"visitor->visit != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1431 as ::core::ffi::c_uint,
                b"int flecs_script_eval_component_visit(ecs_script_eval_visitor_t *, const ecs_script_component_t *, ecs_id_t, const EcsScriptVisitor *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*visitor).visit.expect("non-null function pointer")(&raw mut ctx);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_component_add(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_component_t,
    mut id: ecs_id_t,
) -> ::core::ffi::c_int {
    let mut src: ecs_entity_t = flecs_script_get_src(
        (*v).world,
        (*(*v).entity).eval,
        id,
    );
    if (*node).id.interface != 0 {
        if flecs_script_set_template_ref(v, node as *const ::core::ffi::c_void, src, id)
            != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        ecs_add_id((*v).world, src, id);
    }
    flecs_script_track_component(v, (*node).component_slot, id);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_eval_component(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_component_t,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut resolved: bool = (*node).id.eval != 0 as ecs_id_t;
    if (*node).id.interface != 0 && (*node).id.index_expr.is_null() {
        if flecs_script_eval_interface_id(
            v,
            node as *const ::core::ffi::c_void,
            &raw mut (*node).id,
            &raw mut (*node).id.eval,
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if flecs_script_eval_id(
        v,
        node as *mut ::core::ffi::c_void,
        &raw mut (*node).id,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int)
    }
    if (*node).id.second.is_null() {
        let mut visitor: *const EcsScriptVisitor = ecs_get_id(
            (*v).world,
            (*node).id.eval as ecs_entity_t,
            FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ) as *const EcsScriptVisitor;
        if !visitor.is_null() {
            return flecs_script_eval_component_visit(v, node, (*node).id.eval, visitor);
        }
    }
    if flecs_script_eval_component_check(v, node, (*node).id.eval, resolved) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if (*node).is_partial as ::core::ffi::c_int != 0
        && flecs_script_eval_partial_check(v, node, (*node).id.eval, true_0 != 0) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut src: ecs_entity_t = flecs_script_get_src(
        (*v).world,
        (*(*v).entity).eval,
        (*node).id.eval,
    );
    if !(*node).expr.is_null() {
        let mut ti: *const ecs_type_info_t = flecs_script_get_type_info(
            v,
            node as *const ::core::ffi::c_void,
            (*node).id.eval,
        );
        if ti.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        let mut needs_set: bool = (*ti).hooks.on_replace.is_some();
        let mut existing: *const ::core::ffi::c_void = ::core::ptr::null::<
            ::core::ffi::c_void,
        >();
        if (*node).is_partial {
            existing = ecs_get_id((*v).world, src, (*node).id.eval);
        }
        alloca_allocations.push(::std::vec::from_elem(0, (*ti).size as size_t as usize));
        let mut value: ecs_value_t = ecs_value_t {
            type_0: (*ti).component,
            ptr: alloca_allocations.last_mut().unwrap().as_mut_ptr(),
        };
        if (*ti).hooks.ctor.is_none() {
            memset(value.ptr, 0 as ::core::ffi::c_int, (*ti).size as size_t);
        } else {
            flecs_type_info_ctor(value.ptr, 1 as int32_t, ti);
        }
        if (*node).id.interface != 0 && !(*v).id_ref.is_null()
            && !(*(*v).id_ref).value.is_null()
        {
            if flecs_script_template_ref_apply((*v).world, (*v).id_ref, ti, value.ptr)
                != 0
            {
                flecs_type_info_dtor(value.ptr, 1 as int32_t, ti);
                return -(1 as ::core::ffi::c_int);
            }
        } else if !existing.is_null() {
            ecs_ptr_copy_w_type_info((*v).world, ti, value.ptr, existing);
        }
        if src == 0 {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"cannot set component '%s' on invalid entity\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).id.first,
            );
            flecs_type_info_dtor(value.ptr, 1 as int32_t, ti);
            return -(1 as ::core::ffi::c_int);
        }
        if flecs_script_eval_expr(v, &raw mut (*node).expr, &raw mut value) != 0 {
            flecs_type_info_dtor(value.ptr, 1 as int32_t, ti);
            return -(1 as ::core::ffi::c_int);
        }
        if needs_set {
            ecs_set_id(
                (*v).world,
                src,
                (*node).id.eval,
                flecs_ito_(
                    ::core::mem::size_of::<size_t>() as size_t,
                    flecs_signed_size_t__ != 0,
                    (*ti).size < 0 as ecs_size_t,
                    (*ti).size as uint64_t,
                    b"illegal conversion from value ((ti->size)) to type size_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as size_t,
                value.ptr,
            );
            flecs_type_info_dtor(value.ptr, 1 as int32_t, ti);
        } else {
            let mut dst: *mut ::core::ffi::c_void = ecs_ensure_id(
                (*v).world,
                src,
                (*node).id.eval,
                flecs_ito_(
                    ::core::mem::size_of::<size_t>() as size_t,
                    flecs_signed_size_t__ != 0,
                    (*ti).size < 0 as ecs_size_t,
                    (*ti).size as uint64_t,
                    b"illegal conversion from value (ti->size) to type size_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as size_t,
            );
            flecs_type_info_move_dtor(dst, value.ptr, 1 as int32_t, ti);
            ecs_modified_id((*v).world, src, (*node).id.eval);
        }
    } else {
        return flecs_script_eval_component_add(v, node, (*node).id.eval)
    }
    flecs_script_track_component(v, (*node).component_slot, (*node).id.eval);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_with_tag_id(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_tag_t,
    mut id: ecs_id_t,
) -> ::core::ffi::c_int {
    if (*node).id.interface != 0 && !(*v).id_ref.is_null()
        && !(*(*v).id_ref).value.is_null()
    {
        let mut ti: *const ecs_type_info_t = flecs_script_get_type_info(
            v,
            node as *const ::core::ffi::c_void,
            id,
        );
        if ti.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        let mut value: *mut ecs_value_t = flecs_script_with_append(v, ti);
        (*value).type_0 = id as ecs_entity_t;
        (*value).ptr = flecs_stack_alloc(
            &raw mut (*(*v).r).stack,
            (*ti).size,
            (*ti).alignment,
        );
        flecs_type_info_ctor((*value).ptr, 1 as int32_t, ti);
        return flecs_script_template_ref_apply(
            (*v).world,
            (*v).id_ref,
            ti,
            (*value).ptr,
        );
    }
    let mut value_0: *mut ecs_value_t = flecs_script_with_append(
        v,
        ::core::ptr::null::<ecs_type_info_t>(),
    );
    (*value_0).type_0 = id as ecs_entity_t;
    (*value_0).ptr = NULL;
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_script_eval_with_tag(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_tag_t,
) -> ::core::ffi::c_int {
    if flecs_script_eval_id(v, node as *mut ::core::ffi::c_void, &raw mut (*node).id)
        != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_script_eval_with_tag_id(v, node, (*node).id.eval);
}
#[inline(never)]
unsafe extern "C" fn flecs_script_eval_with_component(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_component_t,
) -> ::core::ffi::c_int {
    if flecs_script_eval_id(v, node as *mut ::core::ffi::c_void, &raw mut (*node).id)
        != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut ti: *const ecs_type_info_t = flecs_script_get_type_info(
        v,
        node as *const ::core::ffi::c_void,
        (*node).id.eval,
    );
    if ti.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut value: *mut ecs_value_t = flecs_script_with_append(v, ti);
    (*value).ptr = flecs_stack_alloc(
        &raw mut (*(*v).r).stack,
        (*ti).size,
        (*ti).alignment,
    );
    (*value).type_0 = (*ti).component;
    flecs_type_info_ctor((*value).ptr, 1 as int32_t, ti);
    if (*node).id.interface != 0
        && flecs_script_template_ref_apply((*v).world, (*v).id_ref, ti, (*value).ptr)
            != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_script_eval_expr(v, &raw mut (*node).expr, value) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*value).type_0 = (*node).id.eval as ecs_entity_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_with_enter(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_with_t,
    mut state: *mut flecs_script_with_state_t,
) -> ::core::ffi::c_int {
    (*state).with_count = ecs_vec_count(&raw mut (*(*v).r).with);
    (*state).cursor = flecs_stack_get_cursor(&raw mut (*(*v).r).stack);
    (*state).is_with_scope = (*v).is_with_scope;
    (*state).force = (*v).force;
    let mut depth: int32_t = (*v).base.depth;
    let mut nodes: *mut *mut ecs_script_node_t = ecs_vec_first(
        &raw mut (*(*node).expressions).stmts,
    ) as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*node).expressions).stmts);
    if !((depth + 1 as int32_t) < 64 as int32_t * 2 as int32_t + 4 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"depth + 1 < ECS_SCRIPT_VISIT_MAX_DEPTH\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1651 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (depth + 1 as int32_t) < 64 as int32_t * 2 as int32_t + 4 as int32_t {} else {
            __assert_fail(
                b"depth + 1 < (((64) * 2) + 4)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1651 as ::core::ffi::c_uint,
                b"int flecs_script_eval_with_enter(ecs_script_eval_visitor_t *, ecs_script_with_t *, flecs_script_with_state_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let fresh2 = (*v).base.depth;
    (*v).base.depth = (*v).base.depth + 1;
    (*v).base.nodes[fresh2 as usize] = (*node).expressions as *mut ecs_script_node_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        (*v).base.prev = if i != 0 {
            *nodes.offset((i - 1 as int32_t) as isize)
        } else {
            ::core::ptr::null_mut::<ecs_script_node_t>()
        };
        (*v).base.next = if (i + 1 as int32_t) < count {
            *nodes.offset((i + 1 as int32_t) as isize)
        } else {
            ::core::ptr::null_mut::<ecs_script_node_t>()
        };
        if !((*v).base.depth < 64 as int32_t * 2 as int32_t + 4 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"v->base.depth < ECS_SCRIPT_VISIT_MAX_DEPTH\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1657 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*v).base.depth < 64 as int32_t * 2 as int32_t + 4 as int32_t {} else {
                __assert_fail(
                    b"v->base.depth < (((64) * 2) + 4)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1657 as ::core::ffi::c_uint,
                    b"int flecs_script_eval_with_enter(ecs_script_eval_visitor_t *, ecs_script_with_t *, flecs_script_with_state_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh3 = (*v).base.depth;
        (*v).base.depth = (*v).base.depth + 1;
        (*v).base.nodes[fresh3 as usize] = *nodes.offset(i as isize);
        if flecs_script_eval_node(&raw mut (*v).base, *nodes.offset(i as isize)) != 0 {
            (*v).base.depth = depth;
            flecs_script_eval_with_leave(v, state);
            return -(1 as ::core::ffi::c_int);
        }
        (*v).base.depth -= 1;
        i += 1;
    }
    (*v).base.depth = depth;
    (*v).is_with_scope = true_0 != 0;
    (*v).force = flecs_script_eval_force(v, &raw mut (*node).node, (*state).force);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_with_leave(
    mut v: *mut ecs_script_eval_visitor_t,
    mut state: *const flecs_script_with_state_t,
) {
    (*v).is_with_scope = (*state).is_with_scope;
    (*v).force = (*state).force;
    flecs_script_with_set_count(v, (*state).with_count);
    flecs_stack_restore_cursor(&raw mut (*(*v).r).stack, (*state).cursor);
}
#[inline(never)]
unsafe extern "C" fn flecs_script_eval_using(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_using_t,
) -> ::core::ffi::c_int {
    let mut a: *mut ecs_allocator_t = (*(*v).r).allocator;
    let mut len: int32_t = strlen((*node).name) as int32_t;
    let mut wildcard: bool = len > 2 as int32_t
        && strcmp(
            (*node).name.offset((len - 2 as int32_t) as isize)
                as *const ::core::ffi::c_char,
            b".*\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0;
    let mut from: ecs_entity_t = (*node).eval;
    if !(from != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"from != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1694 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if from != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"from != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1694 as ::core::ffi::c_uint,
                b"int flecs_script_eval_using(ecs_script_eval_visitor_t *, ecs_script_using_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if wildcard {
        let mut it: ecs_iter_t = ecs_children((*v).world, from);
        while ecs_children_next(&raw mut it) {
            let mut i: int32_t = 0;
            let mut count: int32_t = it.count;
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                *(ecs_vec_append(
                    a as *mut ecs_allocator_t,
                    &raw mut (*(*v).r).using,
                    ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                ) as *mut ecs_entity_t)
                    .offset(0 as ::core::ffi::c_int as isize) = *it
                    .entities
                    .offset(i as isize);
                i += 1;
            }
        }
    } else {
        *(ecs_vec_append(
            a as *mut ecs_allocator_t,
            &raw mut (*(*v).r).using,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        ) as *mut ecs_entity_t)
            .offset(0 as ::core::ffi::c_int as isize) = from;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_eval_module(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_module_t,
) -> ::core::ffi::c_int {
    if !((*node).eval != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"node->eval != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1716 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*node).eval != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"node->eval != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1716 as ::core::ffi::c_uint,
                b"int flecs_script_eval_module(ecs_script_eval_visitor_t *, ecs_script_module_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*v).module = (*node).eval;
    (*v).parent = (*node).eval;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_computed_get(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ecs_script_var_node_t,
) -> *mut ecs_script_computed_t {
    if (*node).computed == 0
        || (*node).computed > ecs_vec_count(&raw mut (*(*v).state).computed)
    {
        return ::core::ptr::null_mut::<ecs_script_computed_t>();
    }
    return ecs_vec_get(
        &raw mut (*(*v).state).computed,
        ::core::mem::size_of::<ecs_script_computed_t>() as ecs_size_t,
        (*node).computed - 1 as int32_t,
    ) as *mut ecs_script_computed_t;
}
unsafe extern "C" fn flecs_script_computed_equals(
    mut ti: *const ecs_type_info_t,
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> bool {
    if (*ti).hooks.equals.is_some()
        && (*ti).hooks.flags & ECS_TYPE_HOOK_EQUALS_ILLEGAL == 0
    {
        return flecs_type_info_equals(a, b, ti);
    }
    if (*ti).hooks.ctor.is_none() && (*ti).hooks.copy.is_none()
        && (*ti).hooks.move_0.is_none() && (*ti).hooks.dtor.is_none()
    {
        return memcmp(a, b, (*ti).size as size_t) == 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_computed_store(
    mut v: *mut ecs_script_eval_visitor_t,
    mut slot: *mut ecs_script_computed_t,
    mut index: int32_t,
    mut ti: *const ecs_type_info_t,
    mut value: *const ::core::ffi::c_void,
) -> bool {
    let mut changed: bool = true_0 != 0;
    if (*slot).ptr.is_null() {
        (*slot).ptr = ecs_os_api.malloc_.expect("non-null function pointer")((*ti).size);
        flecs_type_info_ctor((*slot).ptr, 1 as int32_t, ti);
        (*slot).ti = ti;
    } else if (*slot).ti != ti {
        if !(*slot).ti.is_null() && (*(*slot).ti).hooks.dtor.is_some() {
            flecs_type_info_dtor((*slot).ptr, 1 as int32_t, (*slot).ti);
        }
        ecs_os_api.free_.expect("non-null function pointer")((*slot).ptr);
        (*slot).ptr = ecs_os_api.malloc_.expect("non-null function pointer")((*ti).size);
        flecs_type_info_ctor((*slot).ptr, 1 as int32_t, ti);
        (*slot).ti = ti;
        (*slot).valid = false_0 != 0;
    } else if (*slot).valid {
        changed = !flecs_script_computed_equals(ti, (*slot).ptr, value);
    }
    if changed {
        if (*ti).hooks.copy.is_some() {
            (*ti)
                .hooks
                .copy
                .expect(
                    "non-null function pointer",
                )((*slot).ptr, value, 1 as int32_t, ti);
        } else {
            memcpy((*slot).ptr, value, (*ti).size as size_t);
        }
        (*v).internal |= (1 as ::core::ffi::c_int as uint64_t) << index;
    }
    (*slot).valid = true_0 != 0;
    return changed;
}
unsafe extern "C" fn flecs_script_const_declare(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_var_node_t,
) -> *mut ecs_script_var_t {
    let mut var: *mut ecs_script_var_t = ecs_script_vars_declare(
        (*v).vars,
        if (*v).template_entity != 0 {
            ::core::ptr::null::<::core::ffi::c_char>()
        } else {
            (*node).name
        },
    );
    if var.is_null() {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"variable '%s' redeclared\0" as *const u8 as *const ::core::ffi::c_char,
            (*node).name,
        );
    }
    return var;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_const_cached(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_var_node_t,
) -> ::core::ffi::c_int {
    let mut slot: *mut ecs_script_computed_t = flecs_script_computed_get(v, node);
    if !(!slot.is_null() && (*slot).valid as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            7 as int32_t,
            b"slot != NULL && slot->valid\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1813 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !slot.is_null() && (*slot).valid as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"slot != ((void*)0) && slot->valid\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1813 as ::core::ffi::c_uint,
                b"int flecs_script_eval_const_cached(ecs_script_eval_visitor_t *, ecs_script_var_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut var: *mut ecs_script_var_t = flecs_script_const_declare(v, node);
    if var.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    flecs_script_const_var_init(
        var,
        (*slot).ti,
        (*node).eval_type,
        (*slot).ptr,
        false_0 != 0,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_const(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_var_node_t,
    mut export: bool,
) -> ::core::ffi::c_int {
    let mut const_var: ecs_entity_t = 0;
    let mut kind_str: *const ::core::ffi::c_char = if (*node).node.kind
        as ::core::ffi::c_uint
        == EcsAstExportMut as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        b"mut\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"const\0" as *const u8 as *const ::core::ffi::c_char
    };
    let mut var: *mut ecs_script_var_t = ::core::ptr::null_mut::<ecs_script_var_t>();
    if !export {
        var = flecs_script_const_declare(v, node);
        if var.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut type_0: ecs_entity_t = (*node).eval_type;
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1844 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1844 as ::core::ffi::c_uint,
                b"int flecs_script_eval_const(ecs_script_eval_visitor_t *, ecs_script_var_node_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(
        (*v).world,
        type_0 as ecs_id_t,
    );
    if ti.is_null() {
        flecs_script_eval_error_(
            v,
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
    let mut result: ecs_value_t = ecs_value_t {
        type_0: type_0,
        ptr: flecs_stack_calloc(&raw mut (*(*v).r).stack, (*ti).size, (*ti).alignment),
    };
    flecs_type_info_ctor(result.ptr, 1 as int32_t, ti);
    let mut ret: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if flecs_script_eval_expr(v, &raw mut (*node).expr, &raw mut result) != 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"failed to evaluate expression for %s variable '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            kind_str,
            (*node).name,
        );
    } else if !export {
        let mut slot: *mut ecs_script_computed_t = flecs_script_computed_get(v, node);
        if slot.is_null() {
            flecs_script_const_var_init(var, ti, type_0, result.ptr, true_0 != 0);
            return 0 as ::core::ffi::c_int;
        }
        flecs_script_computed_store(
            v,
            slot,
            (*node).computed - 1 as int32_t,
            ti,
            result.ptr,
        );
        flecs_script_const_var_init(var, ti, type_0, (*slot).ptr, false_0 != 0);
        ret = 0 as ::core::ffi::c_int;
    } else {
        const_var = if (*node).node.kind as ::core::ffi::c_uint
            == EcsAstExportMut as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut fresh4: ecs_mut_var_desc_t = ecs_mut_var_desc_t {
                name: (*node).name,
                parent: (*v).parent,
                type_0: type_0,
                value: result.ptr,
            };
            ecs_mut_var_init((*v).world, &raw mut fresh4)
        } else {
            let mut fresh5: ecs_const_var_desc_t = ecs_const_var_desc_t {
                name: (*node).name,
                parent: (*v).parent,
                type_0: type_0,
                value: result.ptr,
            };
            ecs_const_var_init((*v).world, &raw mut fresh5)
        };
        if const_var == 0 {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"failed to create exported %s variable '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                kind_str,
                (*node).name,
            );
        } else {
            if (*v).script_tag != 0 {
                ecs_add_id((*v).world, const_var, (*v).script_tag);
            }
            if (*node).symbol != -(1 as int32_t) {
                flecs_script_symbol_set(v, (*node).symbol, const_var);
            }
            ret = 0 as ::core::ffi::c_int;
        }
    }
    if (*ti).hooks.dtor.is_some() {
        flecs_type_info_dtor(result.ptr, 1 as int32_t, ti);
    }
    flecs_stack_free(result.ptr, (*ti).size);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_pair_elem(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut name: *const *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut eval: ecs_entity_t,
    mut symbol: int32_t,
    mut sp: int32_t,
    mut out: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    if flecs_script_eval_id_elem(v, node, name, eval, symbol, sp, out) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if *out != 0 {
        return 0 as ::core::ffi::c_int;
    }
    if symbol == -(1 as int32_t) {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"unresolved identifier '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            str,
        );
        return -(1 as ::core::ffi::c_int);
    }
    *out = flecs_script_create_entity(v, str);
    if *out == 0 {
        return -(1 as ::core::ffi::c_int);
    }
    flecs_script_symbol_set(v, symbol, *out);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_pair_scope_leave(
    mut v: *mut ecs_script_eval_visitor_t,
    mut state: *const flecs_script_pair_scope_state_t,
) {
    if (*state).second != 0 {
        let mut value: *mut ecs_value_t = &raw mut (*((ecs_vec_get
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
        (*value).type_0 = (ECS_PAIR
            | ((*v).with_relationship << 32 as ::core::ffi::c_int)
                .wrapping_add((*state).second as uint32_t as ecs_id_t)) as ecs_entity_t;
    } else {
        flecs_script_with_set_count(v, (*v).with_relationship_sp);
    }
    (*v).with_relationship = (*state).with_relationship;
    (*v).with_relationship_sp = (*state).with_relationship_sp;
    (*v).force = (*state).force;
}
#[inline(never)]
unsafe extern "C" fn flecs_script_eval_annot(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_annot_t,
) -> ::core::ffi::c_int {
    let ref mut fresh6 = *(ecs_vec_append(
        (*(*v).r).allocator as *mut ecs_allocator_t,
        &raw mut (*(*v).r).annot,
        ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
    ) as *mut *mut ecs_script_annot_t)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = node;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_user_function_bind(
    mut v: *mut ecs_script_eval_visitor_t,
    mut uf: *const ecs_script_user_function_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut named: bool,
) {
    let mut a: *mut ecs_allocator_t = (*(*v).r).allocator;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*uf).using);
    let mut using: *mut ecs_entity_t = ecs_vec_first(&raw const (*uf).using)
        as *mut ecs_entity_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        *(ecs_vec_append(
            a as *mut ecs_allocator_t,
            &raw mut (*(*v).r).using,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        ) as *mut ecs_entity_t)
            .offset(0 as ::core::ffi::c_int as isize) = *using.offset(i as isize);
        i += 1;
    }
    (*v).vars = flecs_script_vars_push((*v).vars, &raw mut (*(*v).r).stack, a);
    let mut params: *mut ecs_script_fn_param_t = ecs_vec_first(
        &raw mut (*(*uf).node).params,
    ) as *mut ecs_script_fn_param_t;
    count = ecs_vec_count(&raw mut (*(*uf).node).params);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < argc && i < count {
        let mut ti: *const ecs_type_info_t = ecs_get_type_info(
            (*v).world,
            (*argv.offset(i as isize)).type_0 as ecs_id_t,
        );
        let mut var: *mut ecs_script_var_t = ecs_script_vars_declare(
            (*v).vars,
            if named as ::core::ffi::c_int != 0 {
                (*params.offset(i as isize)).name
            } else {
                ::core::ptr::null::<::core::ffi::c_char>()
            },
        );
        (*var).value.type_0 = (*argv.offset(i as isize)).type_0;
        (*var).type_info = ti;
        if !ti.is_null() {
            (*var).value.ptr = flecs_stack_calloc(
                &raw mut (*(*v).r).stack,
                (*ti).size,
                (*ti).alignment,
            );
            flecs_type_info_ctor((*var).value.ptr, 1 as int32_t, ti);
            ecs_ptr_copy_w_type_info(
                (*v).world,
                ti,
                (*var).value.ptr,
                (*argv.offset(i as isize)).ptr,
            );
            (*var).owned = true_0 != 0;
        } else {
            (*var).value.ptr = (*argv.offset(i as isize)).ptr;
            (*var).owned = false_0 != 0;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_user_function_callback(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut current_block: u64;
    let mut world: *mut ecs_world_t = (*ctx).world;
    let mut real_world: *mut ecs_world_t = world;
    flecs_stage_from_world(&raw mut real_world);
    let mut failed: bool = false_0 != 0;
    let mut fcomp: *const EcsScriptFunction = ecs_get_id(
        real_world,
        (*ctx).function,
        FLECS_IDEcsScriptFunctionID_ as ecs_id_t,
    ) as *const EcsScriptFunction;
    if fcomp.is_null() || (*fcomp).binding_ctx.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2030 as int32_t,
            b"script function entity is missing binding context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*flecs_script_runtime_get(world)).error = true_0 != 0;
        return;
    }
    let mut uf: *mut ecs_script_user_function_t = (*fcomp).binding_ctx
        as *mut ecs_script_user_function_t;
    let mut node: *mut ecs_script_function_node_t = (*uf).node;
    let mut impl_0: *mut ecs_script_impl_t = (*uf).script as *mut ecs_script_impl_t;
    if (*impl_0).ir_enabled {
        flecs_script_ir_call_function(ctx, uf, argc, argv, result);
        return;
    }
    let mut v: ecs_script_eval_visitor_t = ecs_script_eval_visitor_t {
        base: ecs_script_visit_t {
            script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
            nodes: [::core::ptr::null_mut::<ecs_script_node_t>(); 132],
            prev: ::core::ptr::null_mut::<ecs_script_node_t>(),
            next: ::core::ptr::null_mut::<ecs_script_node_t>(),
            depth: 0,
        },
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        r: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
        template: ::core::ptr::null_mut::<ecs_script_template_t>(),
        instance_template: ::core::ptr::null_mut::<ecs_script_template_t>(),
        template_entity: 0,
        template_instance: 0,
        body_template: 0,
        script_entity: 0,
        script_tag: 0,
        module: 0,
        parent: 0,
        entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
        with_relationship: 0,
        with_relationship_sp: 0,
        is_with_scope: false,
        vars: ::core::ptr::null_mut::<ecs_script_vars_t>(),
        type_visitor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        input: 0,
        internal: 0,
        state: ::core::ptr::null_mut::<ecs_script_state_t>(),
        run_refs: ::core::ptr::null_mut::<ecs_vec_t>(),
        symbol_offset: 0,
        visit: 0,
        scope_slot: 0,
        for_slot: 0,
        force: false,
        id_ref: ::core::ptr::null::<ecs_script_template_ref_t>(),
    };
    let mut runtime: *mut ecs_script_runtime_t = flecs_script_runtime_get(world);
    let mut desc: ecs_script_eval_desc_t = ecs_script_eval_desc_t {
        runtime: flecs_script_runtime_acquire_call(runtime),
        skip_unknown: false,
        ir: false,
    };
    flecs_script_eval_visit_init(impl_0, &raw mut v, &raw mut desc);
    flecs_script_user_function_bind(&raw mut v, uf, argc, argv, true_0 != 0);
    let mut i: int32_t = 0;
    let mut stmt_count: int32_t = ecs_vec_count(&raw mut (*(*node).body).stmts);
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
        &raw mut (*(*node).body).stmts,
    ) as *mut *mut ecs_script_node_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(i < stmt_count) {
            current_block = 5143058163439228106;
            break;
        }
        if flecs_script_eval_node(
            &raw mut v as *mut ecs_script_visit_t,
            *stmts.offset(i as isize),
        ) != 0
        {
            failed = true_0 != 0;
            current_block = 12433833209767556663;
            break;
        } else {
            i += 1;
        }
    }
    match current_block {
        5143058163439228106 => {
            if !(*node).return_expr.is_null() {
                if flecs_script_eval_expr(
                    &raw mut v,
                    &raw mut (*node).return_expr,
                    result,
                ) != 0
                {
                    failed = true_0 != 0;
                }
            }
        }
        _ => {}
    }
    v.vars = ecs_script_vars_pop(v.vars);
    flecs_script_eval_visit_fini(&raw mut v, &raw mut desc);
    flecs_script_runtime_release_call(runtime, desc.runtime);
    if failed {
        (*flecs_script_runtime_get(world)).error = true_0 != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_user_function_ctx_free(
    mut ctx: *mut ::core::ffi::c_void,
) {
    let mut uf: *mut ecs_script_user_function_t = ctx as *mut ecs_script_user_function_t;
    if !(*uf).script.is_null() {
        ecs_script_free((*uf).script);
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*uf).refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*uf).using,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    ecs_os_api.free_.expect("non-null function pointer")(uf as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_script_function_ref(
    mut ref_0: *const ecs_script_ref_t,
    mut dynamic: *mut ecs_expr_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if (*ref_0).entity != 0 {
        flecs_script_ref_ensure(ctx as *mut ecs_vec_t, ref_0);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_function(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_function_node_t,
    mut fn_entity: ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = (*v).world;
    if !((*node).eval_return_type != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"node->eval_return_type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2110 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*node).eval_return_type != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"node->eval_return_type != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2110 as ::core::ffi::c_uint,
                b"int flecs_script_eval_function(ecs_script_eval_visitor_t *, ecs_script_function_node_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fn_refs: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut fn_refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ref_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut stmt_count: int32_t = ecs_vec_count(&raw mut (*(*node).body).stmts);
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
        &raw mut (*(*node).body).stmts,
    ) as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0 as int32_t;
    while i < stmt_count {
        let mut var: *mut ecs_script_var_node_t = *stmts.offset(i as isize)
            as *mut ecs_script_var_node_t;
        if !(!(*var).expr.is_null() && !(*(*var).expr).type_info.is_null()) {
            ecs_assert_log_(
                7 as int32_t,
                b"var->expr != NULL && var->expr->type_info != NULL\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2120 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !(*var).expr.is_null() && !(*(*var).expr).type_info.is_null() {} else {
                __assert_fail(
                    b"var->expr != ((void*)0) && var->expr->type_info != ((void*)0)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    2120 as ::core::ffi::c_uint,
                    b"int flecs_script_eval_function(ecs_script_eval_visitor_t *, ecs_script_function_node_t *, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if flecs_expr_visit_refs(
            &raw mut (*(*v).base.script).pub_0,
            (*var).expr,
            Some(
                flecs_script_function_ref
                    as unsafe extern "C" fn(
                        *const ecs_script_ref_t,
                        *mut ecs_expr_node_t,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            &raw mut fn_refs as *mut ::core::ffi::c_void,
        ) != 0
        {
            ecs_vec_fini(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut fn_refs,
                ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
            );
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    if !(*node).return_expr.is_null()
        && flecs_expr_visit_refs(
            &raw mut (*(*v).base.script).pub_0,
            (*node).return_expr,
            Some(
                flecs_script_function_ref
                    as unsafe extern "C" fn(
                        *const ecs_script_ref_t,
                        *mut ecs_expr_node_t,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            &raw mut fn_refs as *mut ::core::ffi::c_void,
        ) != 0
    {
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut fn_refs,
            ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut uf: *mut ecs_script_user_function_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_script_user_function_t>() as ecs_size_t)
        as *mut ecs_script_user_function_t;
    (*uf).script = &raw mut (*(*v).base.script).pub_0;
    (*(*v).base.script).refcount += 1;
    (*uf).node = node;
    (*uf).refs = fn_refs;
    (*uf).using = ecs_vec_copy(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*(*v).r).using,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    let mut fcomp: *mut EcsScriptFunction = ecs_ensure_id(
        world,
        fn_entity,
        FLECS_IDEcsScriptFunctionID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptFunction>() as size_t,
    ) as *mut EcsScriptFunction;
    if !(*fcomp).binding_ctx.is_null() && (*fcomp).binding_ctx_free.is_some() {
        (*fcomp)
            .binding_ctx_free
            .expect("non-null function pointer")((*fcomp).binding_ctx);
    }
    (*fcomp).binding_ctx = uf as *mut ::core::ffi::c_void;
    (*fcomp).binding_ctx_free = Some(
        flecs_script_user_function_ctx_free
            as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
    ) as ecs_ctx_free_t;
    ecs_modified_id(world, fn_entity, FLECS_IDEcsScriptFunctionID_ as ecs_id_t);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_assign_value(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_assign_t,
    mut src: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = (*v).world;
    if (*node).global != 0 {
        let mut mv: *mut EcsScriptMutVar = ::core::ptr::null_mut::<EcsScriptMutVar>();
        if ecs_is_alive(world, (*node).global) {
            mv = ecs_get_mut_id(
                world,
                (*node).global,
                FLECS_IDEcsScriptMutVarID_ as ecs_id_t,
            ) as *mut EcsScriptMutVar;
        }
        if mv.is_null() || (*mv).value.type_0 != (*node).eval_type {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"cannot assign to '%s': mut variable is no longer alive\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        let mut ti: *const ecs_type_info_t = ecs_get_type_info(
            world,
            (*node).eval_type as ecs_id_t,
        );
        if ti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2177 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !ti.is_null() {} else {
                __assert_fail(
                    b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    2177 as ::core::ffi::c_uint,
                    b"int flecs_script_assign_value(ecs_script_eval_visitor_t *, ecs_script_assign_t *, const void *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        ecs_ptr_copy_w_type_info(world, ti, (*mv).value.ptr, src);
        ecs_modified_id(world, (*node).global, FLECS_IDEcsScriptMutVarID_ as ecs_id_t);
        return 0 as ::core::ffi::c_int;
    }
    let mut instance: ecs_entity_t = (*v).template_instance;
    if (*node).parent as ::core::ffi::c_int != 0 && instance != 0
        && ecs_is_alive(world, instance) as ::core::ffi::c_int != 0
    {
        instance = ecs_get_parent(world, instance);
    }
    if instance == 0 || !ecs_is_alive(world, instance)
        || !ecs_has_id(world, instance, (*node).component as ecs_id_t)
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"cannot assign to '%s': template instance is no longer alive\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut component: ecs_id_t = (*node).component as ecs_id_t;
    ecs_search(world, ecs_get_table(world, instance), component, &raw mut component);
    let mut ti_0: *const ecs_type_info_t = ecs_get_type_info(
        world,
        (*node).eval_type as ecs_id_t,
    );
    if ti_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2201 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !ti_0.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2201 as ::core::ffi::c_uint,
                b"int flecs_script_assign_value(ecs_script_eval_visitor_t *, ecs_script_assign_t *, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut comp_ti: *const ecs_type_info_t = ecs_get_type_info(world, component);
    if comp_ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"comp_ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2203 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !comp_ti.is_null() {} else {
            __assert_fail(
                b"comp_ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2203 as ::core::ffi::c_uint,
                b"int flecs_script_assign_value(ecs_script_eval_visitor_t *, ecs_script_assign_t *, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cur: *const ::core::ffi::c_void = ecs_get_id(world, instance, component);
    if cur.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cur != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2206 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !cur.is_null() {} else {
            __assert_fail(
                b"cur != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2206 as ::core::ffi::c_uint,
                b"int flecs_script_assign_value(ecs_script_eval_visitor_t *, ecs_script_assign_t *, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut copy: *mut ::core::ffi::c_void = ecs_ptr_new_w_type_info(world, comp_ti);
    ecs_ptr_copy_w_type_info(world, comp_ti, copy, cur);
    ecs_ptr_copy_w_type_info(
        world,
        ti_0,
        (copy as uintptr_t).wrapping_add((*node).offset as uintptr_t)
            as *mut ::core::ffi::c_void,
        src,
    );
    ecs_set_id(
        world,
        instance,
        component,
        flecs_ito_(
            ::core::mem::size_of::<size_t>() as size_t,
            flecs_signed_size_t__ != 0,
            (*comp_ti).size < 0 as ecs_size_t,
            (*comp_ti).size as uint64_t,
            b"illegal conversion from value (comp_ti->size) to type size_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as size_t,
        copy,
    );
    ecs_ptr_free_w_type_info(world, comp_ti, copy);
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_script_eval_assign(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_assign_t,
) -> ::core::ffi::c_int {
    let mut type_0: ecs_entity_t = (*node).eval_type;
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2222 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2222 as ::core::ffi::c_uint,
                b"int flecs_script_eval_assign(ecs_script_eval_visitor_t *, ecs_script_assign_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(
        (*v).world,
        type_0 as ecs_id_t,
    );
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2224 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2224 as ::core::ffi::c_uint,
                b"int flecs_script_eval_assign(ecs_script_eval_visitor_t *, ecs_script_assign_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut value: ecs_value_t = ecs_value_t {
        type_0: type_0,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    value.ptr = flecs_stack_calloc(
        &raw mut (*(*v).r).stack,
        (*ti).size,
        (*ti).alignment,
    );
    flecs_type_info_ctor(value.ptr, 1 as int32_t, ti);
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if flecs_script_eval_expr(v, &raw mut (*node).expr, &raw mut value) != 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"failed to evaluate expression for assignment to '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).name,
        );
        result = -(1 as ::core::ffi::c_int);
    } else {
        result = flecs_script_assign_value(v, node, value.ptr);
    }
    if (*ti).hooks.dtor.is_some() {
        flecs_type_info_dtor(value.ptr, 1 as int32_t, ti);
    }
    flecs_stack_free(value.ptr, (*ti).size);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_value_to_bool(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *const ::core::ffi::c_void,
    mut value: *const ecs_value_t,
    mut out: *mut bool,
) -> ::core::ffi::c_int {
    if (*value).type_0 == FLECS_IDecs_bool_tID_ {
        *out = *((*value).ptr as *mut bool);
        return 0 as ::core::ffi::c_int;
    }
    let mut type_0: *const EcsType = ecs_get_id(
        (*v).world,
        (*value).type_0,
        FLECS_IDEcsTypeID_ as ecs_id_t,
    ) as *const EcsType;
    if type_0.is_null()
        || (*type_0).kind as ::core::ffi::c_uint
            != EcsPrimitiveType as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*type_0).kind as ::core::ffi::c_uint
                != EcsEnumType as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*type_0).kind as ::core::ffi::c_uint
                != EcsBitmaskType as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"value of type '%s' cannot be used as condition\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    (*v).world,
                    0 as ecs_entity_t,
                    (*value).type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut cur: ecs_meta_cursor_t = ecs_meta_cursor(
        (*v).world,
        (*value).type_0,
        (*value).ptr,
    );
    *out = ecs_meta_get_bool(&raw mut cur);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_eval_cond(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_node_t,
    mut expr: *mut *mut ecs_expr_node_t,
    mut cond_out: *mut bool,
) -> ::core::ffi::c_int {
    let mut condval: ecs_value_t = ecs_value_t {
        type_0: 0 as ecs_entity_t,
        ptr: NULL,
    };
    if flecs_script_eval_expr(v, expr, &raw mut condval) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if condval.type_0 == FLECS_IDecs_bool_tID_ {
        *cond_out = *(condval.ptr as *mut bool);
    } else {
        result = flecs_script_value_to_bool(
            v,
            node as *const ::core::ffi::c_void,
            &raw mut condval,
            cond_out,
        );
    }
    ecs_ptr_free((*v).world, condval.type_0, condval.ptr);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_node(
    mut _v: *mut ecs_script_visit_t,
    mut node: *mut ecs_script_node_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = _v as *mut ecs_script_eval_visitor_t;
    if v.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"v != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2301 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !v.is_null() {} else {
            __assert_fail(
                b"v != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2301 as ::core::ffi::c_uint,
                b"int flecs_script_eval_node(ecs_script_visit_t *, ecs_script_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*v).template.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"v->template == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2302 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*v).template.is_null() {} else {
            __assert_fail(
                b"v->template == ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2302 as ::core::ffi::c_uint,
                b"int flecs_script_eval_node(ecs_script_visit_t *, ecs_script_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*node).skip {
        return 0 as ::core::ffi::c_int;
    }
    match (*node).kind as ::core::ffi::c_uint {
        1 => return flecs_script_eval_tag(v, node as *mut ecs_script_tag_t),
        2 => return flecs_script_eval_component(v, node as *mut ecs_script_component_t),
        3 => return flecs_script_eval_with_tag(v, node as *mut ecs_script_tag_t),
        4 => {
            return flecs_script_eval_with_component(
                v,
                node as *mut ecs_script_component_t,
            );
        }
        6 => return flecs_script_eval_using(v, node as *mut ecs_script_using_t),
        7 => return flecs_script_eval_module(v, node as *mut ecs_script_module_t),
        8 => return flecs_script_eval_annot(v, node as *mut ecs_script_annot_t),
        9 => {
            ecs_vec_clear(&raw mut (*(*v).r).annot);
            return flecs_script_template_update_vars(
                v,
                node as *mut ecs_script_template_node_t,
            );
        }
        10 => return 0 as ::core::ffi::c_int,
        11 => {
            if (*v).template_entity == 0 {
                flecs_script_eval_error_(
                    v,
                    node as *const ecs_script_node_t,
                    b"mut variables are only allowed in templates\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            return 0 as ::core::ffi::c_int;
        }
        12 => {
            return flecs_script_eval_const(
                v,
                node as *mut ecs_script_var_node_t,
                false_0 != 0,
            );
        }
        13 | 14 => return 0 as ::core::ffi::c_int,
        19 => return flecs_script_eval_include(v, node as *mut ecs_script_include_t),
        20 => return 0 as ::core::ffi::c_int,
        24 => return flecs_script_async_spawn(v, node as *mut ecs_script_async_t),
        26 => return flecs_script_eval_assign(v, node as *mut ecs_script_assign_t),
        _ => {}
    }
    ecs_abort_(
        7 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
            as *const u8 as *const ::core::ffi::c_char,
        2368 as int32_t,
        b"corrupt AST node kind\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_script_frame_at(
    mut r: *const ecs_script_runner_t,
    mut frame_index: int32_t,
) -> *mut flecs_script_frame_t {
    let mut index: uint32_t = flecs_ito_(
        ::core::mem::size_of::<uint32_t>() as size_t,
        flecs_signed_uint32_t__ != 0,
        frame_index < 0 as int32_t,
        frame_index as uint64_t,
        b"illegal conversion from value (frame_index) to type uint32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as uint32_t;
    return (*(&raw const (*r).frames as *const *mut flecs_script_frame_t)
        .offset(index.wrapping_div(ECS_SCRIPT_FRAME_CHUNK_SIZE as uint32_t) as isize))
        .offset(index.wrapping_rem(ECS_SCRIPT_FRAME_CHUNK_SIZE as uint32_t) as isize)
        as *mut flecs_script_frame_t;
}
unsafe extern "C" fn flecs_script_runner_frames_fini(mut r: *mut ecs_script_runner_t) {
    let mut i: int32_t = 0;
    i = 1 as ::core::ffi::c_int as int32_t;
    while i
        < (::core::mem::size_of::<[*mut flecs_script_frame_t; 9]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut flecs_script_frame_t>() as usize)
            as int32_t
    {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*r).frames[i as usize] as *mut ::core::ffi::c_void);
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_frame_push(
    mut r: *mut ecs_script_runner_t,
    mut node: *mut ecs_script_node_t,
) -> *mut flecs_script_frame_t {
    let mut bv: *mut ecs_script_visit_t = &raw mut (*r).v.base;
    if !((*bv).depth < 64 as int32_t * 2 as int32_t + 4 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"bv->depth < ECS_SCRIPT_VISIT_MAX_DEPTH\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2403 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*bv).depth < 64 as int32_t * 2 as int32_t + 4 as int32_t {} else {
            __assert_fail(
                b"bv->depth < (((64) * 2) + 4)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2403 as ::core::ffi::c_uint,
                b"flecs_script_frame_t *flecs_script_frame_push(ecs_script_runner_t *, ecs_script_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*r).frame_count < 64 as int32_t * 2 as int32_t + 4 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"r->frame_count < ECS_SCRIPT_VISIT_MAX_DEPTH\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2405 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*r).frame_count < 64 as int32_t * 2 as int32_t + 4 as int32_t {} else {
            __assert_fail(
                b"r->frame_count < (((64) * 2) + 4)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2405 as ::core::ffi::c_uint,
                b"flecs_script_frame_t *flecs_script_frame_push(ecs_script_runner_t *, ecs_script_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let fresh0 = (*bv).depth;
    (*bv).depth = (*bv).depth + 1;
    (*bv).nodes[fresh0 as usize] = node;
    let mut chunk: uint32_t = ((*r).frame_count as uint32_t)
        .wrapping_div(ECS_SCRIPT_FRAME_CHUNK_SIZE as uint32_t);
    if (*r).frames[chunk as usize].is_null() {
        (*r).frames[chunk as usize] = ecs_os_api
            .malloc_
            .expect(
                "non-null function pointer",
            )(
            ::core::mem::size_of::<flecs_script_frame_t>() as ecs_size_t
                * 16 as ecs_size_t,
        ) as *mut flecs_script_frame_t;
    }
    let fresh1 = (*r).frame_count;
    (*r).frame_count = (*r).frame_count + 1;
    let mut frame: *mut flecs_script_frame_t = flecs_script_frame_at(r, fresh1);
    (*frame).node = node;
    (*frame).pc = 0 as ::core::ffi::c_int as int32_t;
    return frame;
}
unsafe extern "C" fn flecs_script_frame_leave(
    mut r: *mut ecs_script_runner_t,
    mut frame: *mut flecs_script_frame_t,
) {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*r).v;
    match (*(*frame).node).kind as ::core::ffi::c_uint {
        0 => {
            flecs_script_eval_scope_leave(v, &raw mut (*frame).state.scope);
        }
        15 => {
            if (*frame).pc >= 1 as int32_t {
                flecs_script_eval_entity_leave(v, &raw mut (*frame).state.entity);
            }
        }
        5 => {
            if (*frame).pc >= 1 as int32_t {
                flecs_script_eval_with_leave(v, &raw mut (*frame).state.with);
            }
        }
        16 => {
            if (*frame).pc >= 1 as int32_t {
                flecs_script_eval_pair_scope_leave(
                    v,
                    &raw mut (*frame).state.pair_scope,
                );
            }
        }
        18 => {
            if (*frame).pc >= 1 as int32_t {
                flecs_script_eval_for_leave(v, &raw mut (*frame).state.for_);
            }
        }
        17 => {
            if (*frame).pc >= 1 as int32_t {
                (*v).force = (*frame).state.if_.force;
            }
        }
        22 | 25 => {}
        _ => {
            ecs_abort_(
                7 as int32_t,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2459 as int32_t,
                b"corrupt script frame node\0" as *const u8 as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
    }
    flecs_script_frame_pop(r);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_frame_pop(mut r: *mut ecs_script_runner_t) {
    let mut bv: *mut ecs_script_visit_t = &raw mut (*r).v.base;
    (*bv).depth -= 1;
    if !((*bv).nodes[(*bv).depth as usize]
        == (*flecs_script_frame_at(r, (*r).frame_count - 1 as int32_t)).node)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"bv->nodes[bv->depth] == flecs_script_frame_at(r, r->frame_count - 1)->node\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2470 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*bv).nodes[(*bv).depth as usize]
            == (*flecs_script_frame_at(r, (*r).frame_count - 1 as int32_t)).node
        {} else {
            __assert_fail(
                b"bv->nodes[bv->depth] == flecs_script_frame_at(r, r->frame_count - 1)->node\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2470 as ::core::ffi::c_uint,
                b"void flecs_script_frame_pop(ecs_script_runner_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*r).frame_count -= 1;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_scope_push(
    mut r: *mut ecs_script_runner_t,
    mut scope: *mut ecs_script_scope_t,
) {
    let mut frame: *mut flecs_script_frame_t = flecs_script_frame_push(
        r,
        scope as *mut ecs_script_node_t,
    );
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*r).v;
    flecs_script_eval_scope_enter(v, scope, &raw mut (*frame).state.scope);
    if !(*v).entity.is_null() {
        let mut src: ecs_entity_t = (*(*v).entity).eval;
        let mut count: int32_t = ecs_vec_count(&raw mut (*scope).components);
        if src != EcsVariable && count != 0 {
            flecs_script_scope_add_ids(
                v,
                src,
                scope,
                ecs_vec_first(&raw mut (*scope).components) as *const ecs_id_t,
                count,
            );
        }
    }
}
unsafe extern "C" fn flecs_script_mark_node(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_node_t,
) {
    if (*node).region == 0 {
        return;
    }
    let mut region: *const ecs_script_region_t = ecs_vec_get(
        &raw mut (*(*v).base.script).regions,
        ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t,
        (*node).region - 1 as int32_t,
    ) as *mut ecs_script_region_t;
    flecs_script_state_mark((*v).state, region, (*v).visit);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_stmt_support(
    mut node: *const ecs_script_node_t,
) -> bool {
    return (*node).kind as ::core::ffi::c_uint
        == EcsAstConst as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*(node as *const ecs_script_var_node_t)).computed == 0
        || (*node).kind as ::core::ffi::c_uint
            == EcsAstUsing as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).kind as ::core::ffi::c_uint
            == EcsAstModule as ::core::ffi::c_int as ::core::ffi::c_uint;
}
unsafe extern "C" fn flecs_script_stmt_run(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_node_t,
) -> bool {
    if (*node).skip {
        return false_0 != 0;
    }
    return (*v).force as ::core::ffi::c_int != 0
        || flecs_script_stmt_support(node) as ::core::ffi::c_int != 0
        || (*node).input & (*v).input != 0 as uint64_t
        || (*node).internal & (*v).internal != 0 as uint64_t;
}
unsafe extern "C" fn flecs_script_step_scope(
    mut r: *mut ecs_script_runner_t,
    mut frame: *mut flecs_script_frame_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*r).v;
    let mut scope: *mut ecs_script_scope_t = (*frame).node as *mut ecs_script_scope_t;
    let mut nodes: *mut *mut ecs_script_node_t = ecs_vec_first(&raw mut (*scope).stmts)
        as *mut *mut ecs_script_node_t;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    while (*frame).pc < count {
        let mut stmt: *mut ecs_script_node_t = *nodes.offset((*frame).pc as isize);
        (*v).base.prev = if (*frame).pc != 0 {
            *nodes.offset(((*frame).pc - 1 as int32_t) as isize)
        } else {
            ::core::ptr::null_mut::<ecs_script_node_t>()
        };
        (*v).base.next = if ((*frame).pc + 1 as int32_t) < count {
            *nodes.offset(((*frame).pc + 1 as int32_t) as isize)
        } else {
            ::core::ptr::null_mut::<ecs_script_node_t>()
        };
        if !flecs_script_stmt_run(v, stmt) {
            let mut slot: *mut ecs_script_computed_t = if (*stmt).kind
                as ::core::ffi::c_uint
                == EcsAstConst as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                flecs_script_computed_get(v, stmt as *mut ecs_script_var_node_t)
            } else {
                ::core::ptr::null_mut::<ecs_script_computed_t>()
            };
            if slot.is_null() || (*slot).valid as ::core::ffi::c_int != 0 {
                if !slot.is_null() {
                    if flecs_script_eval_const_cached(
                        v,
                        stmt as *mut ecs_script_var_node_t,
                    ) != 0
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                flecs_script_mark_node(v, stmt);
                (*frame).pc += 1;
                continue;
            }
        }
        if (*stmt).kind as ::core::ffi::c_uint
            == EcsAstContinue as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*v).base.nodes[(*v).base.depth as usize] = stmt;
            return 2 as ::core::ffi::c_int;
        }
        if (*stmt).kind as ::core::ffi::c_uint
            == EcsAstScope as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*frame).pc += 1;
            flecs_script_scope_push(r, stmt as *mut ecs_script_scope_t);
            return 0 as ::core::ffi::c_int;
        } else if (*stmt).kind as ::core::ffi::c_uint
            == EcsAstEntity as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(stmt as *mut ecs_script_entity_t)).is_type as ::core::ffi::c_int != 0
        {
            ecs_vec_clear(&raw mut (*(*v).r).annot);
            flecs_script_mark_node(v, stmt);
            (*frame).pc += 1;
        } else if (*stmt).kind as ::core::ffi::c_uint
            == EcsAstEntity as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*stmt).kind as ::core::ffi::c_uint
                == EcsAstIf as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*stmt).kind as ::core::ffi::c_uint
                == EcsAstFor as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*stmt).kind as ::core::ffi::c_uint
                == EcsAstWith as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*stmt).kind as ::core::ffi::c_uint
                == EcsAstPairScope as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*stmt).kind as ::core::ffi::c_uint
                == EcsAstWhile as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*frame).pc += 1;
            flecs_script_frame_push(r, stmt);
            return 0 as ::core::ffi::c_int;
        } else if (*stmt).kind as ::core::ffi::c_uint
            == EcsAstTry as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*r).can_suspend {
                (*frame).pc += 1;
                flecs_script_frame_push(r, stmt);
                return 0 as ::core::ffi::c_int;
            }
            flecs_script_eval_error_(
                v,
                stmt as *const ecs_script_node_t,
                b"try requires resumable script execution\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        } else {
            if !((*v).base.depth < 64 as int32_t * 2 as int32_t + 4 as int32_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"v->base.depth < ECS_SCRIPT_VISIT_MAX_DEPTH\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    2598 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if (*v).base.depth < 64 as int32_t * 2 as int32_t + 4 as int32_t
                {} else {
                    __assert_fail(
                        b"v->base.depth < (((64) * 2) + 4)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2598 as ::core::ffi::c_uint,
                        b"int flecs_script_step_scope(ecs_script_runner_t *, flecs_script_frame_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let fresh8 = (*v).base.depth;
            (*v).base.depth = (*v).base.depth + 1;
            (*v).base.nodes[fresh8 as usize] = stmt;
            let mut res: ::core::ffi::c_int = 0;
            if (*stmt).kind as ::core::ffi::c_uint
                == EcsAstAwait as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*stmt).kind as ::core::ffi::c_uint
                    == EcsAstConst as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*(stmt as *mut ecs_script_var_node_t)).is_await
                        as ::core::ffi::c_int != 0
            {
                res = flecs_script_step_await(r, stmt);
            } else {
                res = flecs_script_eval_node(&raw mut (*v).base, stmt);
            }
            (*v).base.depth -= 1;
            if res != 0 {
                return res;
            }
            (*frame).pc += 1;
        }
    }
    flecs_script_eval_scope_leave(v, &raw mut (*frame).state.scope);
    flecs_script_frame_pop(r);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_step_entity(
    mut r: *mut ecs_script_runner_t,
    mut frame: *mut flecs_script_frame_t,
) -> ::core::ffi::c_int {
    let mut node: *mut ecs_script_entity_t = (*frame).node as *mut ecs_script_entity_t;
    if (*frame).pc == 0 as int32_t {
        if flecs_script_eval_entity_enter(
            &raw mut (*r).v,
            node,
            &raw mut (*frame).state.entity,
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        (*frame).pc = 1 as ::core::ffi::c_int as int32_t;
        flecs_script_scope_push(r, (*node).scope);
        if (*r).v.template.is_null() {
            (*r).v.parent = (*frame).state.entity.eval;
        }
        return 0 as ::core::ffi::c_int;
    }
    (*r).last_entity = (*frame).state.entity.eval;
    flecs_script_eval_entity_leave(&raw mut (*r).v, &raw mut (*frame).state.entity);
    flecs_script_frame_pop(r);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_control_enter(
    mut r: *mut ecs_script_runner_t,
    mut frame: *mut flecs_script_frame_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*r).v;
    let mut scope: *mut ecs_script_scope_t = ::core::ptr::null_mut::<
        ecs_script_scope_t,
    >();
    match (*(*frame).node).kind as ::core::ffi::c_uint {
        17 => {
            let mut node: *mut ecs_script_if_t = (*frame).node as *mut ecs_script_if_t;
            (*frame).state.if_.force = (*v).force;
            let mut cond: bool = false;
            if flecs_script_eval_cond(
                v,
                &raw mut (*node).node,
                &raw mut (*node).expr,
                &raw mut cond,
            ) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            (*v).force = flecs_script_eval_force(
                v,
                &raw mut (*node).node,
                (*frame).state.if_.force,
            );
            scope = if cond as ::core::ffi::c_int != 0 {
                (*node).if_true
            } else {
                (*node).if_false
            };
        }
        5 => {
            let mut node_0: *mut ecs_script_with_t = (*frame).node
                as *mut ecs_script_with_t;
            if flecs_script_eval_with_enter(v, node_0, &raw mut (*frame).state.with) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            scope = (*node_0).scope;
        }
        16 => {
            let mut node_1: *mut ecs_script_pair_scope_t = (*frame).node
                as *mut ecs_script_pair_scope_t;
            let mut args: flecs_script_id_args_t = flecs_script_id_args_t {
                first: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                second: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                index: 0,
            };
            let mut res: ::core::ffi::c_int = flecs_script_eval_id_args(
                v,
                &raw mut (*node_1).id,
                &raw mut args,
            );
            if res == 0 {
                res = flecs_script_eval_pair_scope_enter(
                    v,
                    node_1,
                    args.first,
                    args.second,
                    &raw mut (*frame).state.pair_scope,
                );
            }
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(args.first as *mut ::core::ffi::c_void);
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(args.second as *mut ::core::ffi::c_void);
            if res != 0 {
                return -(1 as ::core::ffi::c_int);
            }
            scope = (*node_1).scope;
        }
        22 => {
            scope = (*((*frame).node as *mut ecs_script_try_t)).try_scope;
        }
        _ => {
            ecs_abort_(
                7 as int32_t,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2709 as int32_t,
                b"corrupt script frame node\0" as *const u8 as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
    }
    (*frame).pc = 1 as ::core::ffi::c_int as int32_t;
    flecs_script_scope_push(r, scope);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_runner_abandon(mut r: *mut ecs_script_runner_t) {
    while (*r).frame_count != 0 {
        flecs_script_frame_leave(
            r,
            flecs_script_frame_at(r, (*r).frame_count - 1 as int32_t),
        );
    }
}
unsafe extern "C" fn flecs_script_runner_continue(
    mut r: *mut ecs_script_runner_t,
) -> bool {
    let mut frame: int32_t = (*r).frame_count;
    while frame > 0 as int32_t {
        let mut kind: ecs_script_node_kind_t = (*(*flecs_script_frame_at(
            r,
            frame - 1 as int32_t,
        ))
            .node)
            .kind;
        if kind as ::core::ffi::c_uint
            == EcsAstFor as ::core::ffi::c_int as ::core::ffi::c_uint
            || kind as ::core::ffi::c_uint
                == EcsAstWhile as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            break;
        }
        frame -= 1;
    }
    if frame == 0 {
        return false_0 != 0;
    }
    while (*r).frame_count > frame {
        flecs_script_frame_leave(
            r,
            flecs_script_frame_at(r, (*r).frame_count - 1 as int32_t),
        );
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_runner_unwind(
    mut r: *mut ecs_script_runner_t,
) -> bool {
    while (*r).frame_count != 0 {
        let mut frame: *mut flecs_script_frame_t = flecs_script_frame_at(
            r,
            (*r).frame_count - 1 as int32_t,
        );
        if flecs_script_try_catch(r, frame) {
            return true_0 != 0;
        }
        flecs_script_frame_leave(r, frame);
    }
    if !(*r).async_0.thrown.is_null() {
        flecs_script_report_throw(&raw mut (*r).v, &raw mut (*r).async_0);
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_step_while(
    mut r: *mut ecs_script_runner_t,
    mut frame: *mut flecs_script_frame_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*r).v;
    let mut node: *mut ecs_script_while_t = (*frame).node as *mut ecs_script_while_t;
    let mut cond: bool = false;
    if flecs_script_eval_cond(
        v,
        &raw mut (*node).node,
        &raw mut (*node).expr,
        &raw mut cond,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if cond {
        (*frame).pc = 1 as ::core::ffi::c_int as int32_t;
        flecs_script_scope_push(r, (*node).scope);
        return 0 as ::core::ffi::c_int;
    }
    flecs_script_frame_leave(r, frame);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_runner_exec(
    mut r: *mut ecs_script_runner_t,
) -> flecs_script_run_status_t {
    while (*r).frame_count != 0 {
        if (*r).v.script_entity != 0 && !ecs_is_alive((*r).v.world, (*r).v.script_entity)
        {
            return FlecsScriptRunError;
        }
        let mut frame: *mut flecs_script_frame_t = flecs_script_frame_at(
            r,
            (*r).frame_count - 1 as int32_t,
        );
        let mut res: ::core::ffi::c_int = 0;
        match (*(*frame).node).kind as ::core::ffi::c_uint {
            0 => {
                res = flecs_script_step_scope(r, frame);
            }
            15 => {
                res = flecs_script_step_entity(r, frame);
            }
            18 => {
                res = flecs_script_step_for(r, frame);
            }
            25 => {
                res = flecs_script_step_while(r, frame);
            }
            _ => {
                if (*frame).pc == 0 {
                    res = flecs_script_control_enter(r, frame);
                } else {
                    flecs_script_frame_leave(r, frame);
                    res = 0 as ::core::ffi::c_int;
                }
            }
        }
        if res == -(1 as ::core::ffi::c_int) {
            if !flecs_script_runner_unwind(r) {
                return FlecsScriptRunError;
            }
        } else if res == 1 as ::core::ffi::c_int {
            return FlecsScriptRunSuspended
        } else if res == 2 as ::core::ffi::c_int {
            if !flecs_script_runner_continue(r) {
                flecs_script_eval_error_(
                    &raw mut (*r).v,
                    (*frame).node as *const ecs_script_node_t,
                    b"continue is only allowed inside a loop\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                if !flecs_script_runner_unwind(r) {
                    return FlecsScriptRunError;
                }
            }
        }
    }
    return FlecsScriptRunDone;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_runner_init(
    mut r: *mut ecs_script_runner_t,
    mut v: *const ecs_script_eval_visitor_t,
) {
    (*r).v = *v;
    memset(
        &raw mut (*r).frames as *mut *mut flecs_script_frame_t
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut flecs_script_frame_t; 9]>(),
    );
    (*r).frames[0 as ::core::ffi::c_int as usize] = &raw mut (*r).frame_storage
        as *mut flecs_script_frame_t;
    (*r).frame_count = 0 as ::core::ffi::c_int as int32_t;
    (*r).last_entity = 0 as ecs_entity_t;
    (*r).can_suspend = false_0 != 0;
    memset(
        &raw mut (*r).async_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<flecs_script_async_state_t>() as ecs_size_t as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_runner_fini(
    mut r: *mut ecs_script_runner_t,
    mut desc: *const ecs_script_eval_desc_t,
) {
    flecs_script_runner_abandon(r);
    flecs_script_async_fini(&raw mut (*r).async_0);
    flecs_script_runner_frames_fini(r);
    flecs_script_eval_visit_fini(&raw mut (*r).v, desc);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_runner_run_scope(
    mut r: *mut ecs_script_runner_t,
    mut scope: *mut ecs_script_scope_t,
) -> flecs_script_run_status_t {
    if (*r).frame_count == 0 {
        if scope.is_null() {
            return FlecsScriptRunError;
        }
        flecs_script_scope_push(r, scope);
    }
    return flecs_script_runner_exec(r);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_entity(
    mut v: *mut ecs_script_eval_visitor_t,
    mut script: *const ecs_script_t,
    mut vars: *const ecs_script_vars_t,
    mut node: *mut ecs_script_entity_t,
    mut out: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut runner: ecs_script_runner_t = ecs_script_runner_t {
        v: ecs_script_eval_visitor_t {
            base: ecs_script_visit_t {
                script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
                nodes: [::core::ptr::null_mut::<ecs_script_node_t>(); 132],
                prev: ::core::ptr::null_mut::<ecs_script_node_t>(),
                next: ::core::ptr::null_mut::<ecs_script_node_t>(),
                depth: 0,
            },
            world: ::core::ptr::null_mut::<ecs_world_t>(),
            r: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
            template: ::core::ptr::null_mut::<ecs_script_template_t>(),
            instance_template: ::core::ptr::null_mut::<ecs_script_template_t>(),
            template_entity: 0,
            template_instance: 0,
            body_template: 0,
            script_entity: 0,
            script_tag: 0,
            module: 0,
            parent: 0,
            entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
            with_relationship: 0,
            with_relationship_sp: 0,
            is_with_scope: false,
            vars: ::core::ptr::null_mut::<ecs_script_vars_t>(),
            type_visitor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            input: 0,
            internal: 0,
            state: ::core::ptr::null_mut::<ecs_script_state_t>(),
            run_refs: ::core::ptr::null_mut::<ecs_vec_t>(),
            symbol_offset: 0,
            visit: 0,
            scope_slot: 0,
            for_slot: 0,
            force: false,
            id_ref: ::core::ptr::null::<ecs_script_template_ref_t>(),
        },
        frames: [::core::ptr::null_mut::<flecs_script_frame_t>(); 9],
        frame_storage: [flecs_script_frame_t {
            node: ::core::ptr::null_mut::<ecs_script_node_t>(),
            pc: 0,
            state: C2RustUnnamed_6 {
                scope: flecs_script_scope_state_t {
                    parent: 0,
                    scope_slot: 0,
                },
            },
        }; 16],
        frame_count: 0,
        last_entity: 0,
        can_suspend: false,
        async_0: flecs_script_async_state_t {
            future: ::core::ptr::null_mut::<ecs_script_future_t>(),
            entity: 0,
            thrown: ::core::ptr::null_mut::<ecs_script_future_t>(),
            throw_node: ::core::ptr::null::<ecs_script_node_t>(),
        },
    };
    let mut desc: ecs_script_eval_desc_t = ecs_script_eval_desc_t {
        runtime: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
        skip_unknown: false,
        ir: false,
    };
    if !v.is_null() {
        flecs_script_runner_init(&raw mut runner, v);
    } else {
        flecs_script_eval_visit_init(
            script as *const ecs_script_impl_t,
            &raw mut runner.v,
            &raw mut desc,
        );
        flecs_script_runner_init(&raw mut runner, &raw mut runner.v);
        if !vars.is_null() {
            flecs_script_eval_push_vars(&raw mut runner.v, vars);
        }
    }
    flecs_script_frame_push(&raw mut runner, node as *mut ecs_script_node_t);
    let mut status: flecs_script_run_status_t = flecs_script_runner_exec(
        &raw mut runner,
    );
    if status as ::core::ffi::c_uint
        == FlecsScriptRunDone as ::core::ffi::c_int as ::core::ffi::c_uint
        && !out.is_null()
    {
        *out = runner.last_entity;
    }
    if !(runner.frame_count == 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"runner.frame_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2929 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if runner.frame_count == 0 as int32_t {} else {
            __assert_fail(
                b"runner.frame_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2929 as ::core::ffi::c_uint,
                b"int flecs_script_eval_entity(ecs_script_eval_visitor_t *, const ecs_script_t *, const ecs_script_vars_t *, ecs_script_entity_t *, ecs_entity_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !v.is_null() {
        flecs_script_runner_frames_fini(&raw mut runner);
    } else {
        if !vars.is_null() {
            flecs_script_eval_pop_vars(&raw mut runner.v);
        }
        flecs_script_runner_fini(&raw mut runner, &raw mut desc);
    }
    return if status as ::core::ffi::c_uint
        == FlecsScriptRunDone as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_runner_stmt_pos(
    mut r: *const ecs_script_runner_t,
) -> *const ::core::ffi::c_char {
    let mut i: int32_t = 0;
    i = (*r).frame_count - 1 as int32_t;
    while i >= 0 as int32_t {
        let mut frame: *const flecs_script_frame_t = flecs_script_frame_at(r, i);
        if !((*(*frame).node).kind as ::core::ffi::c_uint
            != EcsAstScope as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            let mut scope: *mut ecs_script_scope_t = (*frame).node
                as *mut ecs_script_scope_t;
            if (*frame).pc < ecs_vec_count(&raw mut (*scope).stmts) {
                let mut nodes: *mut *mut ecs_script_node_t = ecs_vec_first(
                    &raw mut (*scope).stmts,
                ) as *mut *mut ecs_script_node_t;
                return (**nodes.offset((*frame).pc as isize)).pos;
            }
        }
        i -= 1;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_visit_init(
    mut script: *const ecs_script_impl_t,
    mut v: *mut ecs_script_eval_visitor_t,
    mut desc: *const ecs_script_eval_desc_t,
) {
    (*v).base.script = script as uintptr_t as *mut ecs_script_impl_t;
    (*v).base.prev = ::core::ptr::null_mut::<ecs_script_node_t>();
    (*v).base.next = ::core::ptr::null_mut::<ecs_script_node_t>();
    (*v).base.depth = 0 as ::core::ffi::c_int as int32_t;
    memset(
        &raw mut (*v).world as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<ecs_script_eval_visitor_t>() as ecs_size_t
            - 1088 as ::core::ffi::c_ulong as ecs_size_t) as size_t,
    );
    (*v).world = (*script).pub_0.world;
    (*v).r = if !desc.is_null() {
        (*desc).runtime
    } else {
        ::core::ptr::null_mut::<ecs_script_runtime_t>()
    };
    (*v).state = &raw const (*script).state as uintptr_t as *mut ecs_script_state_t;
    (*v).input = UINT64_MAX as uint64_t;
    (*v).scope_slot = -(1 as ::core::ffi::c_int) as int32_t;
    (*v).for_slot = -(1 as ::core::ffi::c_int) as int32_t;
    (*v).force = true_0 != 0;
    if (*v).r.is_null() {
        (*v).r = ecs_script_runtime_new();
    }
    let mut tag: ecs_id_t = (*flecs_script_runtime_get((*v).world)).current_tag;
    if tag != 0 {
        (*v).script_tag = tag;
        if tag & ECS_PAIR != 0 {
            if ((tag as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                == FLECS_IDEcsScriptID_
            {
                (*v).script_entity = ecs_get_alive(
                    (*v).world,
                    tag as uint32_t as ecs_entity_t,
                );
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_visit_fini(
    mut v: *mut ecs_script_eval_visitor_t,
    mut desc: *const ecs_script_eval_desc_t,
) {
    if desc.is_null() || (*v).r != (*desc).runtime {
        ecs_script_runtime_free((*v).r);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_begin(
    mut v: *mut ecs_script_eval_visitor_t,
    mut input: uint64_t,
    mut visit: int32_t,
) {
    (*v).input = input;
    (*v).internal = 0 as uint64_t;
    (*v).visit = visit;
    (*v).scope_slot = -(1 as ::core::ffi::c_int) as int32_t;
    (*v).for_slot = -(1 as ::core::ffi::c_int) as int32_t;
    (*v).force = input == UINT64_MAX as uint64_t;
}
unsafe extern "C" fn flecs_script_slot_visited(
    mut scope_slots: *const ecs_vec_t,
    mut visit: int32_t,
    mut slot: int32_t,
) -> bool {
    if slot < 0 as int32_t || slot >= ecs_vec_count(scope_slots) {
        return true_0 != 0;
    }
    return *((*scope_slots).array as *const int32_t).offset(slot as isize) == visit;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_scope_visited(
    mut v: *mut ecs_script_eval_visitor_t,
    mut slot: int32_t,
) -> bool {
    return flecs_script_slot_visited(
        &raw mut (*(*v).state).scope_slots,
        (*v).visit,
        slot,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_component_released(
    mut v: *mut ecs_script_eval_visitor_t,
    mut src: ecs_entity_t,
    mut component: ecs_id_t,
) -> bool {
    let mut slots: *const ecs_script_component_slot_t = ecs_vec_first(
        &raw mut (*(*v).state).component_slots,
    ) as *const ecs_script_component_slot_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*v).state).component_slots);
    let mut released: bool = false_0 != 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut slot: *const ecs_script_component_slot_t = slots.offset(i as isize)
            as *const ecs_script_component_slot_t;
        if !((*slot).component != component
            || flecs_script_state_component_src((*v).world, (*v).state, slot) != src)
        {
            if flecs_script_scope_visited(v, (*slot).scope_slot) {
                return false_0 != 0;
            }
            released = true_0 != 0;
        }
        i += 1;
    }
    return released;
}
unsafe extern "C" fn flecs_script_cleanup_slots(mut v: *mut ecs_script_eval_visitor_t) {
    let mut scope_slots: ecs_vec_t = (*(*v).state).scope_slots;
    let mut visit: int32_t = (*v).visit;
    let mut slots: *mut ecs_script_component_slot_t = ecs_vec_first(
        &raw mut (*(*v).state).component_slots,
    ) as *mut ecs_script_component_slot_t;
    let mut i: int32_t = 0;
    let mut j: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*v).state).component_slots);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut slot: *mut ecs_script_component_slot_t = slots.offset(i as isize)
            as *mut ecs_script_component_slot_t;
        if !((*slot).component == 0
            || flecs_script_slot_visited(&raw mut scope_slots, visit, (*slot).scope_slot)
                as ::core::ffi::c_int != 0)
        {
            let mut src: ecs_entity_t = flecs_script_state_component_src(
                (*v).world,
                (*v).state,
                slot,
            );
            let mut active: bool = false_0 != 0;
            j = 0 as ::core::ffi::c_int as int32_t;
            while j < count {
                if !(i == j
                    || (*slots.offset(j as isize)).component != (*slot).component)
                {
                    if flecs_script_slot_visited(
                        &raw mut scope_slots,
                        visit,
                        (*slots.offset(j as isize)).scope_slot,
                    ) {
                        if (*slots.offset(j as isize)).entity_slot == (*slot).entity_slot
                        {
                            active = true_0 != 0;
                            break;
                        } else if src != 0
                            && flecs_script_state_component_src(
                                (*v).world,
                                (*v).state,
                                slots.offset(j as isize) as *mut ecs_script_component_slot_t,
                            ) == src
                        {
                            active = true_0 != 0;
                            break;
                        }
                    }
                }
                j += 1;
            }
            if src != 0 && ecs_is_alive((*v).world, src) as ::core::ffi::c_int != 0
                && !active
            {
                ecs_remove_id((*v).world, src, (*slot).component);
            }
            memset(
                slot as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<ecs_script_component_slot_t>() as ecs_size_t
                    as size_t,
            );
        }
        i += 1;
    }
    let mut symbol_slots: *mut ecs_vec_t = &raw mut (*(*v).state).symbol_slots;
    let mut symbols: *mut ecs_script_symbol_slot_t = ecs_vec_first(symbol_slots)
        as *mut ecs_script_symbol_slot_t;
    let mut i_0: int32_t = 0;
    let mut j_0: int32_t = 0;
    let mut count_0: int32_t = ecs_vec_count(symbol_slots);
    i_0 = 0 as ::core::ffi::c_int as int32_t;
    while i_0 < count_0 {
        let mut slot_0: *mut ecs_script_symbol_slot_t = symbols.offset(i_0 as isize)
            as *mut ecs_script_symbol_slot_t;
        if !((*slot_0).entity == 0
            || flecs_script_slot_visited(
                &raw mut scope_slots,
                visit,
                (*slot_0).scope_slot,
            ) as ::core::ffi::c_int != 0)
        {
            if !(ecs_is_alive((*v).world, (*slot_0).entity) as ::core::ffi::c_int != 0
                && flecs_script_is_builtin((*v).world, (*slot_0).entity)
                    as ::core::ffi::c_int != 0)
            {
                let mut active_0: bool = false_0 != 0;
                j_0 = 0 as ::core::ffi::c_int as int32_t;
                while j_0 < count_0 {
                    if !(i_0 == j_0
                        || (*symbols.offset(j_0 as isize)).entity != (*slot_0).entity)
                    {
                        if flecs_script_slot_visited(
                            &raw mut scope_slots,
                            visit,
                            (*symbols.offset(j_0 as isize)).scope_slot,
                        ) {
                            active_0 = true_0 != 0;
                            break;
                        }
                    }
                    j_0 += 1;
                }
                if !active_0
                    && ecs_is_alive((*v).world, (*slot_0).entity) as ::core::ffi::c_int
                        != 0
                {
                    ecs_delete((*v).world, (*slot_0).entity);
                }
                memset(
                    slot_0 as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t
                        as size_t,
                );
            }
        }
        i_0 += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_cleanup(
    mut v: *mut ecs_script_eval_visitor_t,
    mut dirty: bool,
) {
    if dirty as ::core::ffi::c_int != 0 || (*v).input == UINT64_MAX as uint64_t {
        flecs_script_cleanup_slots(v);
    }
    if dirty as ::core::ffi::c_int != 0 && (*v).template_instance != 0 {
        flecs_script_async_cleanup(v);
    }
    let mut slots: *mut ecs_script_for_slot_t = ecs_vec_first(
        &raw mut (*(*v).state).for_slots,
    ) as *mut ecs_script_for_slot_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*v).state).for_slots);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut slot: *mut ecs_script_for_slot_t = slots.offset(i as isize)
            as *mut ecs_script_for_slot_t;
        if !flecs_script_scope_visited(v, (*slot).scope_slot) {
            flecs_script_for_slot_clear((*v).world, slot, true_0 != 0);
        } else {
            flecs_script_for_slot_purge((*v).world, slot, (*v).visit);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_push_vars(
    mut v: *mut ecs_script_eval_visitor_t,
    mut vars: *const ecs_script_vars_t,
) {
    (*v).vars = flecs_script_vars_push(
        (*v).vars,
        &raw mut (*(*v).r).stack,
        (*(*v).r).allocator,
    );
    (*(*v).vars).parent = vars as uintptr_t as *mut ecs_script_vars_t
        as *mut ecs_script_vars_t;
    (*(*v).vars).sp = ecs_vec_count(&raw const (*vars).vars);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_pop_vars(
    mut v: *mut ecs_script_eval_visitor_t,
) {
    (*v).vars = ecs_script_vars_pop((*v).vars);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_run(
    mut runner: *mut ecs_script_runner_t,
    mut node: *mut ecs_script_node_t,
) -> ::core::ffi::c_int {
    let mut impl_0: *mut ecs_script_impl_t = (*runner).v.base.script;
    if (*impl_0).ir_enabled {
        return flecs_script_ir_eval(&raw mut (*runner).v, impl_0, node);
    }
    let mut scope: *mut ecs_script_scope_t = if (*node).kind as ::core::ffi::c_uint
        == EcsAstTemplate as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*(node as *mut ecs_script_template_node_t)).scope
    } else {
        node as *mut ecs_script_scope_t
    };
    if flecs_script_runner_run_scope(runner, scope) as ::core::ffi::c_uint
        != FlecsScriptRunDone as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return -(1 as ::core::ffi::c_int);
    }
    flecs_script_eval_cleanup(&raw mut (*runner).v, true_0 != 0);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_compile(
    mut v: *mut ecs_script_eval_visitor_t,
) -> ::core::ffi::c_int {
    let mut impl_0: *mut ecs_script_impl_t = (*v).base.script;
    if (*impl_0).compiled {
        return 0 as ::core::ffi::c_int;
    }
    if flecs_script_visit_include(v, (*impl_0).root) != 0
        || flecs_script_visit_type(v, (*impl_0).root) != 0
        || flecs_script_analyze_dependencies(v, (*impl_0).root) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*impl_0).compiled = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval(
    mut script: *const ecs_script_t,
    mut desc: *const ecs_script_eval_desc_t,
    mut tag: ecs_id_t,
    mut input: uint64_t,
    mut result: *mut ecs_script_eval_result_t,
) -> ::core::ffi::c_int {
    let mut runner: ecs_script_runner_t = ecs_script_runner_t {
        v: ecs_script_eval_visitor_t {
            base: ecs_script_visit_t {
                script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
                nodes: [::core::ptr::null_mut::<ecs_script_node_t>(); 132],
                prev: ::core::ptr::null_mut::<ecs_script_node_t>(),
                next: ::core::ptr::null_mut::<ecs_script_node_t>(),
                depth: 0,
            },
            world: ::core::ptr::null_mut::<ecs_world_t>(),
            r: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
            template: ::core::ptr::null_mut::<ecs_script_template_t>(),
            instance_template: ::core::ptr::null_mut::<ecs_script_template_t>(),
            template_entity: 0,
            template_instance: 0,
            body_template: 0,
            script_entity: 0,
            script_tag: 0,
            module: 0,
            parent: 0,
            entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
            with_relationship: 0,
            with_relationship_sp: 0,
            is_with_scope: false,
            vars: ::core::ptr::null_mut::<ecs_script_vars_t>(),
            type_visitor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            input: 0,
            internal: 0,
            state: ::core::ptr::null_mut::<ecs_script_state_t>(),
            run_refs: ::core::ptr::null_mut::<ecs_vec_t>(),
            symbol_offset: 0,
            visit: 0,
            scope_slot: 0,
            for_slot: 0,
            force: false,
            id_ref: ::core::ptr::null::<ecs_script_template_ref_t>(),
        },
        frames: [::core::ptr::null_mut::<flecs_script_frame_t>(); 9],
        frame_storage: [flecs_script_frame_t {
            node: ::core::ptr::null_mut::<ecs_script_node_t>(),
            pc: 0,
            state: C2RustUnnamed_6 {
                scope: flecs_script_scope_state_t {
                    parent: 0,
                    scope_slot: 0,
                },
            },
        }; 16],
        frame_count: 0,
        last_entity: 0,
        can_suspend: false,
        async_0: flecs_script_async_state_t {
            future: ::core::ptr::null_mut::<ecs_script_future_t>(),
            entity: 0,
            thrown: ::core::ptr::null_mut::<ecs_script_future_t>(),
            throw_node: ::core::ptr::null::<ecs_script_node_t>(),
        },
    };
    let mut impl_0: *mut ecs_script_impl_t = script as uintptr_t as *mut ecs_script_t
        as *mut ecs_script_impl_t;
    let mut priv_desc: ecs_script_eval_desc_t = ecs_script_eval_desc_t {
        runtime: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
        skip_unknown: false,
        ir: false,
    };
    if !desc.is_null() {
        priv_desc = *desc;
    }
    if priv_desc.runtime.is_null() {
        priv_desc.runtime = flecs_script_runtime_get((*script).world);
    }
    let mut runtime: *mut ecs_script_runtime_t = flecs_script_runtime_get(
        (*script).world,
    );
    flecs_script_runtime_error_reset(runtime);
    if !result.is_null() {
        flecs_log_capture_push(true_0 != 0);
    }
    let mut prev_tag: ecs_id_t = (*runtime).current_tag;
    (*runtime).current_tag = tag;
    let mut use_ir: bool = priv_desc.ir as ::core::ffi::c_int != 0
        || (*impl_0).ir_enabled as ::core::ffi::c_int != 0;
    if use_ir {
        (*impl_0).ir_enabled = true_0 != 0;
    }
    flecs_script_eval_visit_init(impl_0, &raw mut runner.v, &raw mut priv_desc);
    flecs_script_runner_init(&raw mut runner, &raw mut runner.v);
    let mut r: ::core::ffi::c_int = flecs_script_compile(&raw mut runner.v);
    if r == 0 && input != 0 {
        runner.v.run_refs = &raw mut (*impl_0).run_refs;
        flecs_script_eval_begin(
            &raw mut runner.v,
            input,
            flecs_script_state_next(&raw mut (*impl_0).state),
        );
        (*runtime).eval_depth += 1;
        r = flecs_script_eval_run(&raw mut runner, &raw mut (*(*impl_0).root).node);
        (*runtime).eval_depth -= 1;
    }
    flecs_script_runner_fini(&raw mut runner, &raw mut priv_desc);
    (*runtime).current_tag = prev_tag;
    if (*runtime).error {
        (*runtime).error = false_0 != 0;
        r = -(1 as ::core::ffi::c_int);
    }
    if !result.is_null() {
        (*result).error = flecs_log_capture_pop();
        flecs_log_get_captured_error_pos(
            &raw mut (*result).line,
            &raw mut (*result).column,
        );
        if r == 0 && !(*result).error.is_null() {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                3307 as int32_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                (*result).error,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )((*result).error as *mut ::core::ffi::c_void);
            (*result).error = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    ecs_script_runtime_clear(priv_desc.runtime);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_eval(
    mut script: *const ecs_script_t,
    mut desc: *const ecs_script_eval_desc_t,
    mut result: *mut ecs_script_eval_result_t,
) -> ::core::ffi::c_int {
    let mut prev_scope: ecs_entity_t = ecs_set_scope((*script).world, 0 as ecs_entity_t);
    let mut r: ::core::ffi::c_int = flecs_script_eval(
        script,
        desc,
        0 as ecs_id_t,
        UINT64_MAX as uint64_t,
        result,
    );
    ecs_set_scope((*script).world, prev_scope);
    return r;
}

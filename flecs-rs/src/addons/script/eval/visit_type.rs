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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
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
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn flecs_stack_calloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    fn flecs_strdup(
        a: *mut ecs_allocator_t,
        str: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_type_info_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_hashmap_init_(
        hm: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        value_size: ecs_size_t,
        hash: ecs_hash_value_action_t,
        compare: ecs_compare_action_t,
        allocator: *mut ecs_allocator_t,
    );
    fn flecs_hashmap_fini(map: *mut ecs_hashmap_t);
    fn flecs_hashmap_get_(
        map: *const ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_hashmap_ensure_(
        map: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> flecs_hashmap_result_t;
    static ECS_PAIR: ecs_id_t;
    static EcsPairIsTag: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsModule: ecs_entity_t;
    static EcsPrefab: ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_lookup_child(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        name: *const ::core::ffi::c_char,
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
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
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
    static mut FLECS_IDEcsScriptID_: ecs_entity_t;
    static mut FLECS_IDEcsScriptMutVarID_: ecs_entity_t;
    static mut FLECS_IDecs_script_template_ref_tID_: ecs_entity_t;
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
    fn ecs_function_init(
        world: *mut ecs_world_t,
        desc: *const ecs_function_desc_t,
    ) -> ecs_entity_t;
    static FLECS_IDEcsTypeID_: ecs_entity_t;
    static FLECS_IDEcsPrimitiveID_: ecs_entity_t;
    static FLECS_IDEcsEnumID_: ecs_entity_t;
    static FLECS_IDEcsBitmaskID_: ecs_entity_t;
    static FLECS_IDEcsMemberID_: ecs_entity_t;
    static FLECS_IDEcsStructID_: ecs_entity_t;
    static FLECS_IDEcsArrayID_: ecs_entity_t;
    static FLECS_IDEcsVectorID_: ecs_entity_t;
    static FLECS_IDEcsMapID_: ecs_entity_t;
    static FLECS_IDecs_u32_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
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
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_hash(data: *const ::core::ffi::c_void, length: ecs_size_t) -> uint64_t;
    fn flecs_log_capture_set_append(append: bool) -> bool;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_1(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    static mut FLECS_IDEcsScriptVisitorID_: ecs_entity_t;
    fn flecs_script_skip_unknown_warn(
        script: *mut ecs_script_t,
        name: *const ::core::ffi::c_char,
        msg: *const ::core::ffi::c_char,
    );
    fn flecs_script_node_kind_str(
        node: *const ecs_script_node_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_expr_variable_from(
        script: *mut ecs_script_t,
        node: *mut ecs_expr_node_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_expr_variable_t;
    fn flecs_expr_visit_error_(
        script: *const ecs_script_t,
        node: *const ::core::ffi::c_void,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_expr_visit_type(
        script: *mut ecs_script_t,
        node: *mut *mut ecs_expr_node_t,
        desc: *const ecs_expr_eval_desc_t,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_visit_fold(
        script: *mut ecs_script_t,
        node: *mut *mut ecs_expr_node_t,
        desc: *const ecs_expr_eval_desc_t,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_visit_fold_const(
        script: *mut ecs_script_t,
        node: *mut *mut ecs_expr_node_t,
        desc: *const ecs_expr_eval_desc_t,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_visit_free(script: *mut ecs_script_t, node: *mut ecs_expr_node_t);
    fn flecs_script_eval_entity(
        v: *mut ecs_script_eval_visitor_t,
        script: *const ecs_script_t,
        vars: *const ecs_script_vars_t,
        node: *mut ecs_script_entity_t,
        out: *mut ecs_entity_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_error_(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_node_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_script_eval_warn_(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_node_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_script_new_entity(
        v: *mut ecs_script_eval_visitor_t,
        parent: ecs_entity_t,
        name: *const ::core::ffi::c_char,
        non_fragmenting_parent: bool,
    ) -> ecs_entity_t;
    fn flecs_script_create_entity(
        v: *mut ecs_script_eval_visitor_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn flecs_script_expr_desc(
        v: *mut ecs_script_eval_visitor_t,
        type_0: ecs_entity_t,
    ) -> ecs_expr_eval_desc_t;
    fn flecs_script_eval_expr(
        v: *mut ecs_script_eval_visitor_t,
        expr_ptr: *mut *mut ecs_expr_node_t,
        value: *mut ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_id_elem(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ::core::ffi::c_void,
        name: *const *const ::core::ffi::c_char,
        eval: ecs_entity_t,
        slot: int32_t,
        sp: int32_t,
        elem: *mut ecs_entity_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_visit_init(
        script: *const ecs_script_impl_t,
        v: *mut ecs_script_eval_visitor_t,
        desc: *const ecs_script_eval_desc_t,
    );
    fn flecs_script_eval_push_vars(
        v: *mut ecs_script_eval_visitor_t,
        vars: *const ecs_script_vars_t,
    );
    fn flecs_script_eval_pop_vars(v: *mut ecs_script_eval_visitor_t);
    fn flecs_script_eval_visit_fini(
        v: *mut ecs_script_eval_visitor_t,
        desc: *const ecs_script_eval_desc_t,
    );
    fn flecs_script_eval_node(
        v: *mut ecs_script_visit_t,
        node: *mut ecs_script_node_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_symbol_lookup(
        script: *const ecs_script_t,
        desc: *const ecs_expr_eval_desc_t,
        from: ecs_entity_t,
        name: *const ::core::ffi::c_char,
        lookup_kind: ecs_flags32_t,
        symbol: *mut flecs_script_symbol_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_id_elem_lookup(
        script: *const ecs_script_t,
        desc: *const ecs_expr_eval_desc_t,
        first: ecs_entity_t,
        name: *const ::core::ffi::c_char,
        lookup_kind: ecs_flags32_t,
        from_out: *mut ecs_entity_t,
        symbol: *mut flecs_script_symbol_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_symbol_entity(
        v: *const ecs_script_eval_visitor_t,
        slot: int32_t,
    ) -> ecs_entity_t;
    fn flecs_script_symbol_set(
        v: *mut ecs_script_eval_visitor_t,
        slot: int32_t,
        entity: ecs_entity_t,
    );
    fn flecs_script_for_init(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_for_t,
        state: *mut flecs_script_for_state_t,
        collection: *const ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_for_declare_vars(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_for_t,
        state: *mut flecs_script_for_state_t,
        alloc_elem: bool,
    ) -> ::core::ffi::c_int;
    fn flecs_script_can_default_ctor(
        world: *mut ecs_world_t,
        component: ecs_id_t,
    ) -> bool;
    fn flecs_script_eval_const(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_var_node_t,
        export: bool,
    ) -> ::core::ffi::c_int;
    fn flecs_script_apply_tree_annot(
        annot: *mut ecs_script_annot_t,
        node: *mut ecs_script_entity_t,
    );
    fn flecs_script_apply_tree(
        node: *mut ecs_script_entity_t,
        non_fragmenting_parent: bool,
        annotated: bool,
    );
    fn flecs_script_eval_include(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_include_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_meta_type_member(
        world: *const ecs_world_t,
        kind: ecs_entity_t,
        member: *const ::core::ffi::c_char,
        index: int32_t,
    ) -> *const ecs_member_t;
    fn flecs_script_user_function_callback(
        ctx: *const ecs_function_ctx_t,
        argc: int32_t,
        argv: *const ecs_value_t,
        result: *mut ecs_value_t,
    );
    fn flecs_script_eval_function(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_function_node_t,
        fn_entity: ecs_entity_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_template_parent_member(
        world: *mut ecs_world_t,
        template: *const ecs_script_template_t,
        name: *const ::core::ffi::c_char,
        component: *mut ecs_entity_t,
    ) -> *const ecs_member_t;
    fn flecs_script_eval_template(
        v: *mut ecs_script_eval_visitor_t,
        template: *mut ecs_script_template_node_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_template_eval_var(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_var_node_t,
        mut_0: bool,
    ) -> ::core::ffi::c_int;
    fn flecs_script_template_member_interface(
        template: *const ecs_script_template_t,
        sp: int32_t,
    ) -> ecs_entity_t;
    fn flecs_script_template_member_is_vector(
        template: *const ecs_script_template_t,
        sp: int32_t,
    ) -> bool;
    fn flecs_script_unresolved_ref_add(
        impl_0: *mut ecs_script_impl_t,
        pos: *const ::core::ffi::c_char,
        name: *const ::core::ffi::c_char,
        kind: flecs_script_unresolved_kind_t,
    );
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
    fn flecs_script_vector_type(
        world: *mut ecs_world_t,
        elem_type: ecs_entity_t,
    ) -> ecs_entity_t;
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
pub struct flecs_hashmap_result_t {
    pub key: *mut ::core::ffi::c_void,
    pub value: *mut ::core::ffi::c_void,
    pub hash: uint64_t,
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
pub struct ecs_script_parameter_t {
    pub name: *const ::core::ffi::c_char,
    pub type_0: ecs_entity_t,
    pub optional: bool,
    pub brief: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_eval_desc_t {
    pub runtime: *mut ecs_script_runtime_t,
    pub skip_unknown: bool,
    pub ir: bool,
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
pub struct ecs_function_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub parent: ecs_entity_t,
    pub params: [ecs_script_parameter_t; 16],
    pub return_type: ecs_entity_t,
    pub callback: ecs_function_callback_t,
    pub vector_callbacks: [ecs_vector_function_callback_t; 18],
    pub ctx: *mut ::core::ffi::c_void,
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
pub struct EcsType {
    pub kind: ecs_type_kind_t,
    pub existing: bool,
    pub partial: bool,
}
pub type ecs_primitive_kind_t = ::core::ffi::c_uint;
pub const EcsPrimitiveKindLast: ecs_primitive_kind_t = 18;
pub const EcsId: ecs_primitive_kind_t = 18;
pub const EcsEntity: ecs_primitive_kind_t = 17;
pub const EcsString: ecs_primitive_kind_t = 16;
pub const EcsIPtr: ecs_primitive_kind_t = 15;
pub const EcsUPtr: ecs_primitive_kind_t = 14;
pub const EcsF64: ecs_primitive_kind_t = 13;
pub const EcsF32: ecs_primitive_kind_t = 12;
pub const EcsI64: ecs_primitive_kind_t = 11;
pub const EcsI32: ecs_primitive_kind_t = 10;
pub const EcsI16: ecs_primitive_kind_t = 9;
pub const EcsI8: ecs_primitive_kind_t = 8;
pub const EcsU64: ecs_primitive_kind_t = 7;
pub const EcsU32: ecs_primitive_kind_t = 6;
pub const EcsU16: ecs_primitive_kind_t = 5;
pub const EcsU8: ecs_primitive_kind_t = 4;
pub const EcsByte: ecs_primitive_kind_t = 3;
pub const EcsChar: ecs_primitive_kind_t = 2;
pub const EcsBool: ecs_primitive_kind_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPrimitive {
    pub kind: ecs_primitive_kind_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_member_value_range_t {
    pub min: ::core::ffi::c_double,
    pub max: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_member_t {
    pub name: *const ::core::ffi::c_char,
    pub type_0: ecs_entity_t,
    pub count: int32_t,
    pub offset: int32_t,
    pub unit: ecs_entity_t,
    pub use_offset: bool,
    pub range: ecs_member_value_range_t,
    pub error_range: ecs_member_value_range_t,
    pub warning_range: ecs_member_value_range_t,
    pub size: ecs_size_t,
    pub member: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsStruct {
    pub members: ecs_vec_t,
}
pub type C2RustUnnamed_6 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_6 = 8;
pub const _ISpunct: C2RustUnnamed_6 = 4;
pub const _IScntrl: C2RustUnnamed_6 = 2;
pub const _ISblank: C2RustUnnamed_6 = 1;
pub const _ISgraph: C2RustUnnamed_6 = 32768;
pub const _ISprint: C2RustUnnamed_6 = 16384;
pub const _ISspace: C2RustUnnamed_6 = 8192;
pub const _ISxdigit: C2RustUnnamed_6 = 4096;
pub const _ISdigit: C2RustUnnamed_6 = 2048;
pub const _ISalpha: C2RustUnnamed_6 = 1024;
pub const _ISlower: C2RustUnnamed_6 = 512;
pub const _ISupper: C2RustUnnamed_6 = 256;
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
pub type flecs_script_symbol_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptSymbolGlobalVariable: flecs_script_symbol_kind_t = 4;
pub const FlecsScriptSymbolVariable: flecs_script_symbol_kind_t = 3;
pub const FlecsScriptSymbolEntitySlot: flecs_script_symbol_kind_t = 2;
pub const FlecsScriptSymbolEntity: flecs_script_symbol_kind_t = 1;
pub const FlecsScriptSymbolNone: flecs_script_symbol_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_symbol_t {
    pub kind: flecs_script_symbol_kind_t,
    pub entity: ecs_entity_t,
    pub slot: int32_t,
    pub sp: int32_t,
}
pub type flecs_script_lookup_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptLookupDynamic: flecs_script_lookup_kind_t = 4;
pub const FlecsScriptLookupAll: flecs_script_lookup_kind_t = 3;
pub const FlecsScriptLookupVariable: flecs_script_lookup_kind_t = 2;
pub const FlecsScriptLookupEntity: flecs_script_lookup_kind_t = 1;
pub type flecs_script_unresolved_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptUnresolvedVariable: flecs_script_unresolved_kind_t = 2;
pub const FlecsScriptUnresolvedComponent: flecs_script_unresolved_kind_t = 1;
pub const FlecsScriptUnresolvedEntity: flecs_script_unresolved_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_unresolved_ref_t {
    pub name: *const ::core::ffi::c_char,
    pub kind: flecs_script_unresolved_kind_t,
    pub line: int32_t,
    pub column: int32_t,
    pub offset: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_symbol_slot_t {
    pub entity: ecs_entity_t,
    pub scope_slot: int32_t,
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
pub struct ecs_script_with_t {
    pub node: ecs_script_node_t,
    pub expressions: *mut ecs_script_scope_t,
    pub scope: *mut ecs_script_scope_t,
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
pub struct ecs_script_using_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub eval: ecs_entity_t,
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
pub struct ecs_script_await_t {
    pub node: ecs_script_node_t,
    pub expr: *mut ecs_expr_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_catch_t {
    pub error: *const ::core::ffi::c_char,
    pub scope: *mut ecs_script_scope_t,
    pub eval_error: ecs_entity_t,
    pub error_symbol: int32_t,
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
pub struct ecs_script_async_t {
    pub node: ecs_script_node_t,
    pub scope: *mut ecs_script_scope_t,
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
pub struct ecs_script_if_t {
    pub node: ecs_script_node_t,
    pub if_true: *mut ecs_script_scope_t,
    pub if_false: *mut ecs_script_scope_t,
    pub expr: *mut ecs_expr_node_t,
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
pub struct ecs_script_include_t {
    pub node: ecs_script_node_t,
    pub filename: *const ::core::ffi::c_char,
}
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
pub union ecs_expr_small_value_t {
    pub bool_: bool,
    pub char_: ::core::ffi::c_char,
    pub i64_0: int64_t,
    pub u64_0: uint64_t,
    pub f64_0: ::core::ffi::c_double,
    pub string: *mut ::core::ffi::c_char,
    pub entity: ecs_entity_t,
    pub small_data: [::core::ffi::c_char; 24],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_value_node_t {
    pub node: ecs_expr_node_t,
    pub ptr: *mut ::core::ffi::c_void,
    pub storage: ecs_expr_small_value_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_interpolated_string_t {
    pub node: ecs_expr_node_t,
    pub value: *mut ::core::ffi::c_char,
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: ecs_size_t,
    pub fragments: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_initializer_element_t {
    pub member: *const ::core::ffi::c_char,
    pub key: *mut ecs_expr_node_t,
    pub value: *mut ecs_expr_node_t,
    pub offset: uintptr_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_type_visitor_t {
    pub v: *mut ecs_script_eval_visitor_t,
    pub tables: ecs_vec_t,
    pub entities: ecs_vec_t,
    pub skipped_vars: ecs_vec_t,
    pub interface_vars: ecs_vec_t,
    pub names: ecs_hashmap_t,
    pub table: int32_t,
    pub control_depth: int32_t,
    pub for_depth: int32_t,
    pub skip_count: int32_t,
    pub annot_start: int32_t,
    pub template_scope: bool,
    pub function_scope: bool,
    pub async_scope: bool,
    pub reopened: *mut ecs_script_entity_t,
    pub for_static: bool,
    pub for_entity: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_type_entity_t {
    pub node: *mut ecs_script_entity_t,
    pub parent_node: *mut ecs_script_entity_t,
    pub parent: ecs_entity_t,
    pub child_table: int32_t,
    pub slot: int32_t,
    pub in_template: bool,
    pub in_for: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_type_name_t {
    pub name: *const ::core::ffi::c_char,
    pub scope: uint64_t,
    pub length: ecs_size_t,
    pub table: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_type_table_t {
    pub parent: int32_t,
    pub owner: *mut ecs_script_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_member_t {
    pub index: int32_t,
    pub sp: int32_t,
    pub input: uint64_t,
    pub is_mut: bool,
    pub is_vector: bool,
    pub interface: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_type_interface_var_t {
    pub sp: int32_t,
    pub interface: ecs_entity_t,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FLECS_SCRIPT_FUNCTION_ARGS_MAX: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_ecs_size_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_script_type_name_hash(
    mut ptr: *const ::core::ffi::c_void,
) -> uint64_t {
    let mut key: *const flecs_script_type_name_t = ptr
        as *const flecs_script_type_name_t;
    let mut hash: [uint64_t; 3] = [
        flecs_hash((*key).name as *const ::core::ffi::c_void, (*key).length),
        (*key).scope,
        (*key).table as uint64_t,
    ];
    return flecs_hash(
        &raw mut hash as *mut uint64_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 3]>() as ecs_size_t,
    );
}
unsafe extern "C" fn flecs_script_type_name_compare(
    mut first: *const ::core::ffi::c_void,
    mut second: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut a: *const flecs_script_type_name_t = first
        as *const flecs_script_type_name_t;
    let mut b: *const flecs_script_type_name_t = second
        as *const flecs_script_type_name_t;
    if (*a).scope != (*b).scope
        || (*a).table as ::core::ffi::c_int != (*b).table as ::core::ffi::c_int
        || (*a).length != (*b).length
    {
        return 1 as ::core::ffi::c_int;
    }
    return memcmp(
        (*a).name as *const ::core::ffi::c_void,
        (*b).name as *const ::core::ffi::c_void,
        (*a).length as size_t,
    );
}
unsafe extern "C" fn flecs_script_type_var_interface(
    mut t: *const ecs_script_type_visitor_t,
    mut sp: int32_t,
) -> ecs_entity_t {
    let mut interface: ecs_entity_t = if !(*(*t).v).template.is_null() {
        flecs_script_template_member_interface((*(*t).v).template, sp)
    } else {
        0 as ecs_entity_t
    };
    return if interface != 0 {
        interface
    } else {
        flecs_script_type_interface_var(t, sp)
    };
}
unsafe extern "C" fn flecs_script_type_init(mut t: *mut ecs_script_type_visitor_t) {
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).tables,
        ::core::mem::size_of::<ecs_script_type_table_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_type_table_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).entities,
        ::core::mem::size_of::<ecs_script_type_entity_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_type_entity_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).skipped_vars,
        ::core::mem::size_of::<*const ::core::ffi::c_char>() as ecs_size_t,
        0 as int32_t,
        b"vec<const char*>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).interface_vars,
        ::core::mem::size_of::<ecs_script_type_interface_var_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_type_interface_var_t>\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    flecs_hashmap_init_(
        &raw mut (*t).names,
        ::core::mem::size_of::<flecs_script_type_name_t>() as ecs_size_t,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        Some(
            flecs_script_type_name_hash
                as unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t,
        ),
        Some(
            flecs_script_type_name_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        ::core::ptr::null_mut::<ecs_allocator_t>(),
    );
    flecs_script_type_table_new(
        t,
        -(1 as int32_t),
        ::core::ptr::null_mut::<ecs_script_entity_t>(),
    );
}
unsafe extern "C" fn flecs_script_type_fini(mut t: *mut ecs_script_type_visitor_t) {
    flecs_hashmap_fini(&raw mut (*t).names);
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).interface_vars,
        ::core::mem::size_of::<ecs_script_type_interface_var_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).skipped_vars,
        ::core::mem::size_of::<*const ::core::ffi::c_char>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).entities,
        ::core::mem::size_of::<ecs_script_type_entity_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).tables,
        ::core::mem::size_of::<ecs_script_type_table_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_type_table_new(
    mut t: *mut ecs_script_type_visitor_t,
    mut parent: int32_t,
    mut owner: *mut ecs_script_entity_t,
) -> int32_t {
    let mut table: *mut ecs_script_type_table_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).tables,
        ::core::mem::size_of::<ecs_script_type_table_t>() as ecs_size_t,
    ) as *mut ecs_script_type_table_t;
    (*table).parent = parent;
    (*table).owner = owner;
    return ecs_vec_count(&raw mut (*t).tables) - 1 as int32_t;
}
unsafe extern "C" fn flecs_script_type_owner(
    mut t: *mut ecs_script_type_visitor_t,
) -> *mut ecs_script_entity_t {
    return (*(ecs_vec_get(
        &raw mut (*t).tables,
        ::core::mem::size_of::<ecs_script_type_table_t>() as ecs_size_t,
        (*t).table,
    ) as *mut ecs_script_type_table_t))
        .owner;
}
unsafe extern "C" fn flecs_script_type_path_elem(
    mut name: *const ::core::ffi::c_char,
    mut sep: *mut *const ::core::ffi::c_char,
) -> ecs_size_t {
    let mut ptr: *const ::core::ffi::c_char = name;
    loop {
        ptr = strchr(ptr, '.' as i32);
        if ptr.is_null() {
            break;
        }
        if ptr == name
            || *ptr.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                != '\\' as i32
        {
            *sep = ptr;
            return flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                flecs_signed_ecs_size_t__ != 0,
                (ptr.offset_from(name) as ::core::ffi::c_long)
                    < 0 as ::core::ffi::c_long,
                ptr.offset_from(name) as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value (ptr - name) to type ecs_size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_size_t;
        }
        ptr = ptr.offset(1);
    }
    *sep = ::core::ptr::null::<::core::ffi::c_char>();
    return strlen(name) as ecs_size_t;
}
unsafe extern "C" fn flecs_script_type_unresolved_ref(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ::core::ffi::c_void,
    mut name: *const ::core::ffi::c_char,
    mut kind: flecs_script_unresolved_kind_t,
) {
    flecs_script_unresolved_ref_add(
        (*(*t).v).base.script,
        if !node.is_null() {
            (*(node as *mut ecs_script_node_t)).pos
        } else {
            ::core::ptr::null::<::core::ffi::c_char>()
        },
        name,
        kind,
    );
}
unsafe extern "C" fn flecs_script_type_report_unresolved(
    mut v: *mut ecs_script_eval_visitor_t,
) -> ::core::ffi::c_int {
    let mut impl_0: *mut ecs_script_impl_t = (*v).base.script;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*impl_0).unresolved_refs);
    if count == 0 {
        return 0 as ::core::ffi::c_int;
    }
    let mut code: *const ::core::ffi::c_char = (*impl_0).pub_0.code;
    let mut refs: *mut ecs_script_unresolved_ref_t = ecs_vec_first(
        &raw mut (*impl_0).unresolved_refs,
    ) as *mut ecs_script_unresolved_ref_t;
    let mut prev_append: bool = flecs_log_capture_set_append(true_0 != 0);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut ref_0: *mut ecs_script_unresolved_ref_t = refs.offset(i as isize)
            as *mut ecs_script_unresolved_ref_t;
        if (*ref_0).offset != -(1 as int32_t) {
            ecs_parser_error_(
                (*impl_0).pub_0.name,
                code,
                (*ref_0).offset as int64_t,
                b"unresolved reference '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ref_0).name,
            );
        } else {
            ecs_parser_error_(
                (*impl_0).pub_0.name,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as int64_t,
                b"unresolved reference '%s' (line %d, column %d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ref_0).name,
                (*ref_0).line,
                (*ref_0).column,
            );
        }
        i += 1;
    }
    flecs_log_capture_set_append(prev_append);
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_script_type_find_in(
    mut t: *mut ecs_script_type_visitor_t,
    mut scope: uint64_t,
    mut table: bool,
    mut name: *const ::core::ffi::c_char,
    mut length: ecs_size_t,
) -> *mut ecs_script_type_entity_t {
    let mut key: flecs_script_type_name_t = flecs_script_type_name_t {
        name: name,
        scope: scope,
        length: length,
        table: table,
    };
    let mut index: *const int32_t = flecs_hashmap_get_(
        &raw mut (*t).names,
        ::core::mem::size_of::<flecs_script_type_name_t>() as ecs_size_t,
        &raw mut key as *const ::core::ffi::c_void,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    ) as *mut int32_t;
    return if !index.is_null() {
        ecs_vec_get(
            &raw mut (*t).entities,
            ::core::mem::size_of::<ecs_script_type_entity_t>() as ecs_size_t,
            *index,
        ) as *mut ecs_script_type_entity_t
    } else {
        ::core::ptr::null_mut::<ecs_script_type_entity_t>()
    };
}
unsafe extern "C" fn flecs_script_type_find(
    mut t: *mut ecs_script_type_visitor_t,
    mut name: *const ::core::ffi::c_char,
) -> *mut ecs_script_type_entity_t {
    let mut sep: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut length: ecs_size_t = flecs_script_type_path_elem(name, &raw mut sep);
    let mut table: int32_t = (*t).table;
    let mut entity: *mut ecs_script_type_entity_t = ::core::ptr::null_mut::<
        ecs_script_type_entity_t,
    >();
    while entity.is_null() && table != -(1 as int32_t) {
        entity = flecs_script_type_find_in(
            t,
            table as uint64_t,
            true_0 != 0,
            name,
            length,
        );
        table = (*(ecs_vec_get(
            &raw mut (*t).tables,
            ::core::mem::size_of::<ecs_script_type_table_t>() as ecs_size_t,
            table,
        ) as *mut ecs_script_type_table_t))
            .parent;
    }
    while !entity.is_null() && !sep.is_null() {
        name = sep.offset(1 as ::core::ffi::c_int as isize);
        length = flecs_script_type_path_elem(name, &raw mut sep);
        let mut next: *mut ecs_script_type_entity_t = ::core::ptr::null_mut::<
            ecs_script_type_entity_t,
        >();
        if (*entity).child_table != -(1 as int32_t) {
            next = flecs_script_type_find_in(
                t,
                (*entity).child_table as uint64_t,
                true_0 != 0,
                name,
                length,
            );
        }
        if next.is_null() {
            let mut parent: ecs_entity_t = flecs_script_symbol_entity(
                (*t).v,
                (*entity).slot,
            );
            if parent != 0 {
                next = flecs_script_type_find_in(
                    t,
                    parent as uint64_t,
                    false_0 != 0,
                    name,
                    length,
                );
            }
        }
        entity = next;
    }
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_type_slot_new(
    mut t: *mut ecs_script_type_visitor_t,
    mut expected: int32_t,
) -> int32_t {
    let mut impl_0: *mut ecs_script_impl_t = (*(*t).v).base.script;
    if expected != -(1 as int32_t) {
        if !(expected < ecs_vec_count(&raw mut (*impl_0).state.symbol_slots)) {
            ecs_assert_log_(
                7 as int32_t,
                b"expected < ecs_vec_count(&impl->state.symbol_slots)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                209 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if expected < ecs_vec_count(&raw mut (*impl_0).state.symbol_slots) {} else {
                __assert_fail(
                    b"expected < ecs_vec_count(&impl->state.symbol_slots)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_type.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    209 as ::core::ffi::c_uint,
                    b"int32_t flecs_script_type_slot_new(ecs_script_type_visitor_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        return expected;
    }
    let mut result: int32_t = ecs_vec_count(&raw mut (*impl_0).state.symbol_slots);
    let mut slot: *mut ecs_script_symbol_slot_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*impl_0).state.symbol_slots,
        ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
    ) as *mut ecs_script_symbol_slot_t;
    (*slot).entity = 0 as ecs_entity_t;
    (*slot).scope_slot = -(1 as ::core::ffi::c_int) as int32_t;
    return result;
}
unsafe extern "C" fn flecs_script_type_declare(
    mut t: *mut ecs_script_type_visitor_t,
    mut name: *const ::core::ffi::c_char,
    mut node: *mut ecs_script_entity_t,
    mut slot: *mut int32_t,
    mut has_scope: bool,
) -> *mut ecs_script_type_entity_t {
    let mut length: ecs_size_t = strlen(name) as ecs_size_t;
    let mut entity: *mut ecs_script_type_entity_t = flecs_script_type_find_in(
        t,
        (*t).table as uint64_t,
        true_0 != 0,
        name,
        length,
    );
    if !entity.is_null() {
        *slot = (*entity).slot;
        if !node.is_null() && (*entity).node.is_null() {
            (*entity).node = node;
        }
        if !node.is_null() && (*entity).node == node {
            (*node).type_index = entity
                .offset_from(
                    ecs_vec_first(&raw mut (*t).entities)
                        as *mut ecs_script_type_entity_t,
                ) as ::core::ffi::c_long as int32_t + 1 as int32_t;
        }
        if has_scope as ::core::ffi::c_int != 0
            && (*entity).child_table == -(1 as int32_t)
        {
            (*entity).child_table = flecs_script_type_table_new(t, (*t).table, node);
        } else if !node.is_null() && (*entity).child_table != -(1 as int32_t) {
            let mut child_table: *mut ecs_script_type_table_t = ecs_vec_get(
                &raw mut (*t).tables,
                ::core::mem::size_of::<ecs_script_type_table_t>() as ecs_size_t,
                (*entity).child_table,
            ) as *mut ecs_script_type_table_t;
            if (*child_table).owner.is_null() {
                (*child_table).owner = node;
            }
        }
        return entity;
    }
    entity = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).entities,
        ::core::mem::size_of::<ecs_script_type_entity_t>() as ecs_size_t,
    ) as *mut ecs_script_type_entity_t;
    (*entity).node = node;
    (*entity).parent_node = flecs_script_type_owner(t);
    (*entity).parent = (*(*t).v).parent;
    (*entity).child_table = -(1 as ::core::ffi::c_int) as int32_t;
    (*entity).slot = flecs_script_type_slot_new(t, *slot);
    (*entity).in_template = (*t).template_scope;
    (*entity).in_for = (*t).for_depth != 0 as int32_t;
    let mut index: int32_t = ecs_vec_count(&raw mut (*t).entities) - 1 as int32_t;
    let mut key: flecs_script_type_name_t = flecs_script_type_name_t {
        name: name,
        scope: (*t).table as uint64_t,
        length: length,
        table: true_0 != 0,
    };
    let mut result: flecs_hashmap_result_t = flecs_hashmap_ensure_(
        &raw mut (*t).names,
        ::core::mem::size_of::<flecs_script_type_name_t>() as ecs_size_t,
        &raw mut key as *const ::core::ffi::c_void,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    );
    *(result.value as *mut int32_t) = index;
    if (*entity).parent_node.is_null() {
        key.scope = (*entity).parent as uint64_t;
        key.table = false_0 != 0;
        result = flecs_hashmap_ensure_(
            &raw mut (*t).names,
            ::core::mem::size_of::<flecs_script_type_name_t>() as ecs_size_t,
            &raw mut key as *const ::core::ffi::c_void,
            ::core::mem::size_of::<int32_t>() as ecs_size_t,
        );
        *(result.value as *mut int32_t) = index;
    }
    if !node.is_null() {
        (*node).type_index = index + 1 as int32_t;
    }
    *slot = (*entity).slot;
    if has_scope {
        (*entity).child_table = flecs_script_type_table_new(t, (*t).table, node);
    }
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_type_symbol_lookup(
    mut ctx: *mut ::core::ffi::c_void,
    mut name: *const ::core::ffi::c_char,
    mut symbol: *mut flecs_script_symbol_t,
) -> ::core::ffi::c_int {
    let mut t: *mut ecs_script_type_visitor_t = ctx as *mut ecs_script_type_visitor_t;
    let mut entity: *mut ecs_script_type_entity_t = flecs_script_type_find(t, name);
    if entity.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    (*symbol).kind = FlecsScriptSymbolEntitySlot;
    (*symbol).slot = (*entity).slot;
    (*symbol).sp = -(1 as ::core::ffi::c_int) as int32_t;
    (*symbol).entity = flecs_script_symbol_entity((*t).v, (*entity).slot);
    if (*symbol).entity != 0
        && !flecs_script_global_var_get(
                (*(*t).v).world,
                (*symbol).entity,
                ::core::ptr::null_mut::<ecs_id_t>(),
            )
            .ptr
            .is_null()
    {
        (*symbol).kind = FlecsScriptSymbolGlobalVariable;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_entity_from_node(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_entity_t,
) -> *mut ecs_script_type_entity_t {
    return if (*node).type_index != 0 {
        ecs_vec_get(
            &raw mut (*t).entities,
            ::core::mem::size_of::<ecs_script_type_entity_t>() as ecs_size_t,
            (*node).type_index - 1 as int32_t,
        ) as *mut ecs_script_type_entity_t
    } else {
        ::core::ptr::null_mut::<ecs_script_type_entity_t>()
    };
}
unsafe extern "C" fn flecs_script_type_lookup(
    mut t: *mut ecs_script_type_visitor_t,
    mut first: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
    mut lookup_kind: ecs_flags32_t,
    mut from_out: *mut ecs_entity_t,
    mut symbol: *mut flecs_script_symbol_t,
) -> ::core::ffi::c_int {
    let mut desc: ecs_expr_eval_desc_t = flecs_script_expr_desc(
        (*t).v,
        0 as ecs_entity_t,
    );
    return flecs_script_id_elem_lookup(
        &raw mut (*(*(*t).v).base.script).pub_0,
        &raw mut desc,
        first,
        name,
        lookup_kind,
        from_out,
        symbol,
    );
}
unsafe extern "C" fn flecs_script_type_resolve_type(
    mut t: *mut ecs_script_type_visitor_t,
    mut name: *const ::core::ffi::c_char,
    mut type_0: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: 0,
        sp: 0,
    };
    if flecs_script_type_lookup(
        t,
        0 as ecs_entity_t,
        name,
        FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t,
        ::core::ptr::null_mut::<ecs_entity_t>(),
        &raw mut symbol,
    ) != 0 || symbol.entity == 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    *type_0.offset(0 as ::core::ffi::c_int as isize) = symbol.entity;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_skip_unknown_skip_refs(
    mut t: *mut ecs_script_type_visitor_t,
    mut prev_unresolved: int32_t,
) {
    let mut impl_0: *mut ecs_script_impl_t = (*(*t).v).base.script;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*impl_0).unresolved_refs);
    let mut refs: *mut ecs_script_unresolved_ref_t = ecs_vec_first(
        &raw mut (*impl_0).unresolved_refs,
    ) as *mut ecs_script_unresolved_ref_t;
    i = prev_unresolved;
    while i < count {
        flecs_script_skip_unknown_warn(
            &raw mut (*impl_0).pub_0,
            (*refs.offset(i as isize)).name,
            b"skipped expression with unresolved reference\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        i += 1;
    }
    ecs_vec_set_count(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*impl_0).unresolved_refs,
        ::core::mem::size_of::<ecs_script_unresolved_ref_t>() as ecs_size_t,
        prev_unresolved,
    );
    (*t).skip_count += 1;
    let mut base: *mut ecs_script_visit_t = &raw mut (*(*t).v).base;
    if (*base).depth != 0 {
        (*(*base).nodes[((*base).depth - 1 as int32_t) as usize]).skip = true_0 != 0;
    }
}
unsafe extern "C" fn flecs_script_type_skip_var(
    mut t: *mut ecs_script_type_visitor_t,
    mut name: *const ::core::ffi::c_char,
) {
    (*t).skip_count += 1;
    if name.is_null() {
        return;
    }
    let ref mut fresh3 = *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).skipped_vars,
        ::core::mem::size_of::<*const ::core::ffi::c_char>() as ecs_size_t,
    ) as *mut *const ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh3 = name;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_type_is_skipped_var(
    mut t: *mut ecs_script_type_visitor_t,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*t).skipped_vars);
    let mut vars: *mut *const ::core::ffi::c_char = ecs_vec_first(
        &raw mut (*t).skipped_vars,
    ) as *mut *const ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut len: ecs_size_t = strlen(*vars.offset(i as isize)) as ecs_size_t;
        if !(strncmp(name, *vars.offset(i as isize), len as size_t) != 0) {
            if *name.offset(len as isize) == 0
                || *name.offset(len as isize) as ::core::ffi::c_int == '.' as i32
            {
                return true_0 != 0;
            }
        }
        i += 1;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_type_prune_skipped_refs(
    mut t: *mut ecs_script_type_visitor_t,
    mut prev_unresolved: int32_t,
) {
    if ecs_vec_count(&raw mut (*t).skipped_vars) == 0 {
        return;
    }
    let mut impl_0: *mut ecs_script_impl_t = (*(*t).v).base.script;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*impl_0).unresolved_refs);
    let mut refs: *mut ecs_script_unresolved_ref_t = ecs_vec_first(
        &raw mut (*impl_0).unresolved_refs,
    ) as *mut ecs_script_unresolved_ref_t;
    let mut dst: int32_t = prev_unresolved;
    i = prev_unresolved;
    while i < count {
        if !((*refs.offset(i as isize)).kind as ::core::ffi::c_uint
            != FlecsScriptUnresolvedComponent as ::core::ffi::c_int
                as ::core::ffi::c_uint
            && flecs_script_type_is_skipped_var(t, (*refs.offset(i as isize)).name)
                as ::core::ffi::c_int != 0)
        {
            let fresh2 = dst;
            dst = dst + 1;
            *refs.offset(fresh2 as isize) = *refs.offset(i as isize);
        }
        i += 1;
    }
    ecs_vec_set_count(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*impl_0).unresolved_refs,
        ::core::mem::size_of::<ecs_script_unresolved_ref_t>() as ecs_size_t,
        dst,
    );
}
unsafe extern "C" fn flecs_script_type_check_expr(
    mut t: *mut ecs_script_type_visitor_t,
    mut expr_ptr: *mut *mut ecs_expr_node_t,
    mut type_0: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (*t).v;
    let mut script: *mut ecs_script_t = &raw mut (*(*v).base.script).pub_0;
    let mut expected_type: ecs_entity_t = if !type_0.is_null() {
        *type_0.offset(0 as ::core::ffi::c_int as isize)
    } else {
        0 as ecs_entity_t
    };
    let mut desc: ecs_expr_eval_desc_t = flecs_script_expr_desc(v, expected_type);
    let mut was_typed: bool = !(**expr_ptr.offset(0 as ::core::ffi::c_int as isize))
        .type_info
        .is_null();
    if !was_typed {
        let mut prev_unresolved: int32_t = ecs_vec_count(
            &raw mut (*(*v).base.script).unresolved_refs,
        );
        if flecs_expr_visit_type(script, expr_ptr, &raw mut desc) != 0 {
            if ecs_vec_count(&raw mut (*(*v).base.script).unresolved_refs)
                > prev_unresolved
            {
                flecs_script_type_prune_skipped_refs(t, prev_unresolved);
                if (*(*v).base.script).skip_unknown {
                    flecs_script_skip_unknown_skip_refs(t, prev_unresolved);
                }
                return 1 as ::core::ffi::c_int;
            }
            return -(1 as ::core::ffi::c_int);
        }
    }
    if was_typed {
        if expected_type != 0
            && (**expr_ptr.offset(0 as ::core::ffi::c_int as isize)).type_0
                != expected_type
            && ((ecs_get_id(
                (*v).world,
                expected_type,
                FLECS_IDEcsPrimitiveID_ as ecs_id_t,
            ) as *const EcsPrimitive)
                .is_null()
                || (ecs_get_id(
                    (*v).world,
                    (**expr_ptr.offset(0 as ::core::ffi::c_int as isize)).type_0,
                    FLECS_IDEcsPrimitiveID_ as ecs_id_t,
                ) as *const EcsPrimitive)
                    .is_null())
        {
            flecs_expr_visit_error_(
                script,
                *expr_ptr.offset(0 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                b"expression of type %s is incompatible with expected type %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                flecs_errstr(
                    ecs_get_path_w_sep(
                        (*v).world,
                        0 as ecs_entity_t,
                        (**expr_ptr.offset(0 as ::core::ffi::c_int as isize)).type_0,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
                flecs_errstr_1(
                    ecs_get_path_w_sep(
                        (*v).world,
                        0 as ecs_entity_t,
                        expected_type,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
            );
            return -(1 as ::core::ffi::c_int);
        }
    } else if flecs_expr_visit_fold(script, expr_ptr, &raw mut desc) != 0 {
        return -(1 as ::core::ffi::c_int)
    }
    if !type_0.is_null() {
        *type_0.offset(0 as ::core::ffi::c_int as isize) = (**expr_ptr
            .offset(0 as ::core::ffi::c_int as isize))
            .type_0;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_skip_unknown_drop_expr(
    mut t: *mut ecs_script_type_visitor_t,
    mut expr: *mut *mut ecs_expr_node_t,
) {
    flecs_expr_visit_free(&raw mut (*(*(*t).v).base.script).pub_0, *expr);
    *expr = ::core::ptr::null_mut::<ecs_expr_node_t>();
}
unsafe extern "C" fn flecs_script_skip_unknown_drop_var(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_var_node_t,
) -> bool {
    if !(*(&raw mut (*(*(*t).v).base.script).pub_0 as *mut ecs_script_impl_t))
        .skip_unknown
    {
        return false_0 != 0;
    }
    flecs_script_skip_unknown_warn(
        &raw mut (*(*(*t).v).base.script).pub_0,
        (*node).type_0,
        b"skipped variable with unresolved type\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    flecs_script_type_skip_var(t, (*node).name);
    if !(*node).expr.is_null() {
        flecs_script_skip_unknown_drop_expr(t, &raw mut (*node).expr);
    }
    (*node).eval_type = 0 as ecs_entity_t;
    (*node).node.skip = true_0 != 0;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_skip_unknown_drop_fn(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_function_node_t,
    mut type_0: *const ::core::ffi::c_char,
) -> bool {
    if !(*(&raw mut (*(*(*t).v).base.script).pub_0 as *mut ecs_script_impl_t))
        .skip_unknown
    {
        return false_0 != 0;
    }
    flecs_script_skip_unknown_warn(
        &raw mut (*(*(*t).v).base.script).pub_0,
        type_0,
        b"skipped function with unresolved type\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    (*node).node.skip = true_0 != 0;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_is_var_name(
    mut name: *const ::core::ffi::c_char,
) -> bool {
    if name.is_null()
        || *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '$' as i32 || *name.offset(1 as ::core::ffi::c_int as isize) == 0
    {
        return false_0 != 0;
    }
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    ptr = name.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char;
    while *ptr.offset(0 as ::core::ffi::c_int as isize) != 0 {
        if *(*__ctype_b_loc())
            .offset(
                *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
            && *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '_' as i32
        {
            return false_0 != 0;
        }
        ptr = ptr.offset(1);
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_type_template_prop_id(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ::core::ffi::c_void,
    mut id: *mut ecs_script_id_t,
    mut name: *const ::core::ffi::c_char,
    mut var_sp: int32_t,
    mut interface: ecs_entity_t,
    mut sp: *mut int32_t,
) -> ::core::ffi::c_int {
    if !(*(*t).v).template.is_null()
        && flecs_script_template_member_is_vector((*(*t).v).template, var_sp)
            as ::core::ffi::c_int != 0
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"prop '%s' is a vector, use '%s[index]' to select an element\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
            name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !(*id).second.is_null() {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"template prop '%s' cannot be used as pair element\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*id).interface = interface;
    *sp = var_sp;
    (*id).dynamic = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_id_elem(
    mut t: *mut ecs_script_type_visitor_t,
    mut id: *mut ecs_script_id_t,
    mut node: *mut ::core::ffi::c_void,
    mut name: *const ::core::ffi::c_char,
    mut name_expr: *mut *mut ecs_expr_node_t,
    mut first: ecs_entity_t,
    mut eval: *mut ecs_entity_t,
    mut slot: *mut int32_t,
    mut sp: *mut int32_t,
) -> ::core::ffi::c_int {
    if !name_expr.is_null() && !(*name_expr).is_null() {
        if !(*(*t).v).template.is_null()
            && (**name_expr).kind as ::core::ffi::c_uint
                == EcsExprInterpolatedString as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut value: *const ::core::ffi::c_char = (*(*name_expr
                as *mut ecs_expr_interpolated_string_t))
                .value;
            if flecs_script_is_var_name(value) {
                let mut var: *mut ecs_script_var_t = ecs_script_vars_lookup(
                    (*(*t).v).vars,
                    value.offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_char,
                );
                let mut interface: ecs_entity_t = if !var.is_null() {
                    flecs_script_type_var_interface(t, (*var).sp)
                } else {
                    0 as ecs_entity_t
                };
                if interface != 0 {
                    if flecs_script_type_template_prop_id(
                        t,
                        node,
                        id,
                        value.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_char,
                        (*var).sp,
                        interface,
                        sp,
                    ) != 0
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    flecs_expr_visit_free(
                        &raw mut (*(*(*t).v).base.script).pub_0,
                        *name_expr,
                    );
                    *name_expr = ::core::ptr::null_mut::<ecs_expr_node_t>();
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
        let mut type_0: ecs_entity_t = FLECS_IDecs_string_tID_;
        (*id).dynamic = true_0 != 0;
        return flecs_script_type_check_expr(t, name_expr, &raw mut type_0);
    }
    let mut from: ecs_entity_t = 0;
    let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: 0,
        sp: 0,
    };
    if flecs_script_type_lookup(
        t,
        first,
        name,
        FlecsScriptLookupAll as ::core::ffi::c_int as ecs_flags32_t,
        &raw mut from,
        &raw mut symbol,
    ) != 0
    {
        if from != 0 {
            let mut parent_str: *mut ::core::ffi::c_char = ecs_id_str(
                (*(*t).v).world,
                from as ecs_id_t,
            );
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"target '%s' not found in parent '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
                parent_str,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(parent_str as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
        let mut node_kind: ecs_script_node_kind_t = (*(node as *mut ecs_script_node_t))
            .kind;
        if (*(&raw mut (*(*(*t).v).base.script).pub_0 as *mut ecs_script_impl_t))
            .skip_unknown as ::core::ffi::c_int != 0
            && (node_kind as ::core::ffi::c_uint
                == EcsAstTag as ::core::ffi::c_int as ::core::ffi::c_uint
                || node_kind as ::core::ffi::c_uint
                    == EcsAstComponent as ::core::ffi::c_int as ::core::ffi::c_uint
                || node_kind as ::core::ffi::c_uint
                    == EcsAstWithTag as ::core::ffi::c_int as ::core::ffi::c_uint
                || node_kind as ::core::ffi::c_uint
                    == EcsAstWithComponent as ::core::ffi::c_int as ::core::ffi::c_uint)
            && first != EcsIsA && (*id).first_eval != EcsIsA
        {
            flecs_script_skip_unknown_warn(
                &raw mut (*(*(*t).v).base.script).pub_0,
                name,
                b"skipped statement with unresolved component\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*(node as *mut ecs_script_node_t)).skip = true_0 != 0;
            return 1 as ::core::ffi::c_int;
        }
        let mut ref_kind: flecs_script_unresolved_kind_t = FlecsScriptUnresolvedEntity;
        if (*id).second.is_null() {
            if node_kind as ::core::ffi::c_uint
                == EcsAstComponent as ::core::ffi::c_int as ::core::ffi::c_uint
                || node_kind as ::core::ffi::c_uint
                    == EcsAstWithComponent as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if !(*(node as *mut ecs_script_component_t)).expr.is_null() {
                    ref_kind = FlecsScriptUnresolvedComponent;
                }
            }
        }
        flecs_script_type_unresolved_ref(t, node, name, ref_kind);
        return 1 as ::core::ffi::c_int;
    }
    if symbol.kind as ::core::ffi::c_uint
        == FlecsScriptSymbolVariable as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut var_0: *mut ecs_script_var_t = ecs_script_vars_from_sp(
            (*(*t).v).vars,
            symbol.sp,
        );
        let mut interface_0: ecs_entity_t = if !var_0.is_null() {
            flecs_script_type_var_interface(t, symbol.sp)
        } else {
            0 as ecs_entity_t
        };
        if interface_0 != 0 {
            return flecs_script_type_template_prop_id(
                t,
                node,
                id,
                name,
                symbol.sp,
                interface_0,
                sp,
            );
        }
        if var_0.is_null() || (*var_0).value.type_0 != FLECS_IDecs_entity_tID_ {
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"variable '%s' must be of type entity\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        *sp = symbol.sp;
        (*id).dynamic = true_0 != 0;
    } else if symbol.kind as ::core::ffi::c_uint
        == FlecsScriptSymbolEntitySlot as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *slot = symbol.slot;
        (*id).dynamic = true_0 != 0;
    } else {
        *eval = symbol.entity;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_index_id(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ::core::ffi::c_void,
    mut id: *mut ecs_script_id_t,
) -> ::core::ffi::c_int {
    if !(*id).second.is_null() {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"vector prop '%s' cannot be used as pair element\0" as *const u8
                as *const ::core::ffi::c_char,
            (*id).first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut var: *mut ecs_script_var_t = ecs_script_vars_lookup(
        (*(*t).v).vars,
        (*id).first,
    );
    if var.is_null() || (*(*t).v).template.is_null()
        || !flecs_script_template_member_is_vector((*(*t).v).template, (*var).sp)
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"'%s' is not a vector prop, cannot use '[]'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*id).first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut index_type: ecs_entity_t = FLECS_IDecs_i32_tID_;
    let mut result: ::core::ffi::c_int = flecs_script_type_check_expr(
        t,
        &raw mut (*id).index_expr,
        &raw mut index_type,
    );
    if result != 0 {
        return result;
    }
    (*id).interface = flecs_script_template_member_interface(
        (*(*t).v).template,
        (*var).sp,
    );
    (*id).index_sp = (*var).sp;
    (*id).dynamic = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_id(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ::core::ffi::c_void,
    mut id: *mut ecs_script_id_t,
) -> ::core::ffi::c_int {
    if (*id).first.is_null()
        || *(*id).first.offset(0 as ::core::ffi::c_int as isize) == 0
            && (*id).first_expr.is_null()
        || !(*id).second.is_null()
            && *(*id).second.offset(0 as ::core::ffi::c_int as isize) == 0
            && (*id).second_expr.is_null()
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"invalid component identifier\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*id).eval = 0 as ecs_id_t;
    (*id).first_eval = 0 as ecs_entity_t;
    (*id).second_eval = 0 as ecs_entity_t;
    (*id).first_symbol = -(1 as ::core::ffi::c_int) as int32_t;
    (*id).second_symbol = -(1 as ::core::ffi::c_int) as int32_t;
    (*id).first_sp = -(1 as ::core::ffi::c_int) as int32_t;
    (*id).second_sp = -(1 as ::core::ffi::c_int) as int32_t;
    (*id).index_sp = -(1 as ::core::ffi::c_int) as int32_t;
    (*id).interface = 0 as ecs_entity_t;
    (*id).dynamic = !(*id).first_expr.is_null() || !(*id).second_expr.is_null();
    if !(*id).index_expr.is_null() {
        return flecs_script_type_index_id(t, node, id);
    }
    let mut result: ::core::ffi::c_int = flecs_script_type_id_elem(
        t,
        id,
        node,
        (*id).first,
        &raw mut (*id).first_expr,
        0 as ecs_entity_t,
        &raw mut (*id).first_eval,
        &raw mut (*id).first_symbol,
        &raw mut (*id).first_sp,
    );
    if result != 0 {
        return result;
    }
    let mut first: ecs_entity_t = 0;
    if flecs_script_eval_id_elem(
        (*t).v,
        node,
        ::core::ptr::null::<*const ::core::ffi::c_char>(),
        (*id).first_eval,
        (*id).first_symbol,
        (*id).first_sp,
        &raw mut first,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if !(*id).second.is_null() {
        result = flecs_script_type_id_elem(
            t,
            id,
            node,
            (*id).second,
            &raw mut (*id).second_expr,
            first,
            &raw mut (*id).second_eval,
            &raw mut (*id).second_symbol,
            &raw mut (*id).second_sp,
        );
        if result != 0 {
            return result;
        }
        let mut second: ecs_entity_t = 0;
        if flecs_script_eval_id_elem(
            (*t).v,
            node,
            ::core::ptr::null::<*const ::core::ffi::c_char>(),
            (*id).second_eval,
            (*id).second_symbol,
            (*id).second_sp,
            &raw mut second,
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        if first != 0 && second != 0 {
            (*id).eval = (*id).flag
                | (ECS_PAIR
                    | (first << 32 as ::core::ffi::c_int)
                        .wrapping_add(second as uint32_t as ecs_id_t));
        }
    } else if first != 0 {
        (*id).eval = (*id).flag | first as ecs_id_t;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_node_entity(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_entity_t,
) -> ecs_entity_t {
    return if (*node).symbol != -(1 as int32_t) {
        flecs_script_symbol_entity((*t).v, (*node).symbol)
    } else {
        (*node).eval
    };
}
unsafe extern "C" fn flecs_script_type_parent(
    mut t: *mut ecs_script_type_visitor_t,
    mut owner: *mut ecs_script_entity_t,
    mut parent: ecs_entity_t,
) -> ecs_entity_t {
    if owner.is_null() {
        return parent;
    }
    if flecs_script_type_ensure_node(t, owner) != 0 {
        return 0 as ecs_entity_t;
    }
    return flecs_script_type_node_entity(t, owner);
}
unsafe extern "C" fn flecs_script_type_ensure_owner(
    mut t: *mut ecs_script_type_visitor_t,
    mut parent: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut owner: *mut ecs_script_entity_t = flecs_script_type_owner(t);
    *parent = flecs_script_type_parent(t, owner, (*(*t).v).parent);
    return if !owner.is_null() && *parent == 0 {
        -(1 as ::core::ffi::c_int)
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn flecs_script_type_ensure_node(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_entity_t,
) -> ::core::ffi::c_int {
    let mut current: ecs_entity_t = flecs_script_type_node_entity(t, node);
    if current != 0 && ecs_is_alive((*(*t).v).world, current) as ::core::ffi::c_int != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut entry: *mut ecs_script_type_entity_t = flecs_script_type_entity_from_node(
        t,
        node,
    );
    let mut parent_node: *mut ecs_script_entity_t = if !entry.is_null() {
        (*entry).parent_node
    } else {
        ::core::ptr::null_mut::<ecs_script_entity_t>()
    };
    let mut parent: ecs_entity_t = flecs_script_type_parent(
        t,
        parent_node,
        if !entry.is_null() { (*entry).parent } else { 0 as ecs_entity_t },
    );
    if !parent_node.is_null() && parent == 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut value: ecs_value_t = ecs_value_t {
        type_0: 0 as ecs_entity_t,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if !(*node).name_expr.is_null() {
        value.type_0 = (*(*node).name_expr).type_0;
        if flecs_script_eval_expr((*t).v, &raw mut (*node).name_expr, &raw mut value)
            != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    current = if !value.ptr.is_null() && value.type_0 == FLECS_IDecs_entity_tID_ {
        *(value.ptr as *mut ecs_entity_t)
    } else {
        flecs_script_new_entity(
            (*t).v,
            parent,
            if !value.ptr.is_null() {
                *(value.ptr as *mut *mut ::core::ffi::c_char)
                    as *const ::core::ffi::c_char
            } else {
                (*node).name
            },
            !parent_node.is_null()
                && (*parent_node).non_fragmenting_parent as ::core::ffi::c_int != 0,
        )
    };
    if !value.ptr.is_null() {
        ecs_ptr_free((*(*t).v).world, value.type_0, value.ptr);
    }
    if current == 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*node).eval = current;
    if (*node).symbol != -(1 as int32_t) {
        flecs_script_symbol_set((*t).v, (*node).symbol, current);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_ensure_entities(
    mut t: *mut ecs_script_type_visitor_t,
) -> ::core::ffi::c_int {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*t).entities);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut entries: *mut ecs_script_type_entity_t = ecs_vec_first(
            &raw mut (*t).entities,
        ) as *mut ecs_script_type_entity_t;
        let mut node: *mut ecs_script_entity_t = (*entries.offset(i as isize)).node;
        if !((*entries.offset(i as isize)).in_template as ::core::ffi::c_int != 0
            && !(*t).template_scope)
        {
            if !((*entries.offset(i as isize)).in_for as ::core::ffi::c_int != 0
                && (*t).for_depth == 0)
            {
                if !node.is_null() && flecs_script_type_ensure_node(t, node) != 0 {
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_tag(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_tag_t,
) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = flecs_script_type_id(
        t,
        node as *mut ::core::ffi::c_void,
        &raw mut (*node).id,
    );
    if result != 0 {
        return result;
    }
    if (*(*t).v).is_with_scope {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"invalid tag in with scope\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*(*t).v).entity.is_null() {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"missing entity for tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            (*node).id.first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*node).id.eval != 0
        && !flecs_script_can_default_ctor((*(*t).v).world, (*node).id.eval)
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"cannot add %s, type is not default constructible\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).id.first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_component_type(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_component_t,
) -> ecs_entity_t {
    if (*node).id.interface != 0 {
        return (*node).id.interface;
    }
    if (*node).id.eval != 0 {
        return ecs_get_typeid((*(*t).v).world, (*node).id.eval);
    }
    let mut candidates: [ecs_entity_t; 2] = [
        0 as ::core::ffi::c_int as ecs_entity_t,
        0 as ::core::ffi::c_int as ecs_entity_t,
    ];
    if flecs_script_eval_id_elem(
        (*t).v,
        node as *const ::core::ffi::c_void,
        ::core::ptr::null::<*const ::core::ffi::c_char>(),
        (*node).id.first_eval,
        (*node).id.first_symbol,
        (*node).id.first_sp,
        (&raw mut candidates as *mut ecs_entity_t)
            .offset(0 as ::core::ffi::c_int as isize) as *mut ecs_entity_t,
    ) != 0
        || flecs_script_eval_id_elem(
            (*t).v,
            node as *const ::core::ffi::c_void,
            ::core::ptr::null::<*const ::core::ffi::c_char>(),
            (*node).id.second_eval,
            (*node).id.second_symbol,
            (*node).id.second_sp,
            (&raw mut candidates as *mut ecs_entity_t)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ecs_entity_t,
        ) != 0
    {
        return 0 as ecs_entity_t;
    }
    if candidates[0 as ::core::ffi::c_int as usize] != 0 && !(*node).id.second.is_null()
        && ecs_has_id(
            (*(*t).v).world,
            candidates[0 as ::core::ffi::c_int as usize],
            EcsPairIsTag as ecs_id_t,
        ) as ::core::ffi::c_int != 0
    {
        return 0 as ecs_entity_t;
    }
    let mut i: int32_t = 0 as int32_t;
    while i < 2 as int32_t {
        if !(candidates[i as usize] == 0) {
            let mut ti: *const ecs_type_info_t = ecs_get_type_info(
                (*(*t).v).world,
                candidates[i as usize],
            );
            if !ti.is_null() {
                return (*ti).component;
            }
        }
        i += 1;
    }
    return 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_script_type_struct_expr(
    mut t: *mut ecs_script_type_visitor_t,
    mut expr: *mut ecs_expr_node_t,
) -> ::core::ffi::c_int {
    if expr.is_null()
        || (*expr).kind as ::core::ffi::c_uint
            != EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*expr).kind as ::core::ffi::c_uint
                != EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut initializer: *mut ecs_expr_initializer_t = expr
        as *mut ecs_expr_initializer_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*initializer).elements);
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*initializer).elements,
    ) as *mut ecs_expr_initializer_element_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut is_init: bool = !(*elems.offset(i as isize)).value.is_null()
            && ((*(*elems.offset(i as isize)).value).kind as ::core::ffi::c_uint
                == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*(*elems.offset(i as isize)).value).kind as ::core::ffi::c_uint
                    == EcsExprEmptyInitializer as ::core::ffi::c_int
                        as ::core::ffi::c_uint);
        let mut type_0: ecs_entity_t = if is_init as ::core::ffi::c_int != 0 {
            FLECS_IDEcsMemberID_
        } else {
            FLECS_IDecs_entity_tID_
        };
        if is_init {
            (*((*elems.offset(i as isize)).value as *mut ecs_expr_initializer_t))
                .is_partial = true_0 != 0;
        }
        if !(*elems.offset(i as isize)).value.is_null() {
            let mut result: ::core::ffi::c_int = flecs_script_type_check_expr(
                t,
                &raw mut (*elems.offset(i as isize)).value,
                &raw mut type_0,
            );
            if result != 0 {
                return result;
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_constants_expr(
    mut t: *mut ecs_script_type_visitor_t,
    mut expr: *mut ecs_expr_node_t,
    mut is_bitmask: bool,
) -> ::core::ffi::c_int {
    if expr.is_null()
        || (*expr).kind as ::core::ffi::c_uint
            != EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*expr).kind as ::core::ffi::c_uint
                != EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut initializer: *mut ecs_expr_initializer_t = expr
        as *mut ecs_expr_initializer_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*initializer).elements);
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*initializer).elements,
    ) as *mut ecs_expr_initializer_element_t;
    let mut underlying: ecs_entity_t = if is_bitmask as ::core::ffi::c_int != 0 {
        FLECS_IDecs_u32_tID_
    } else {
        0 as ecs_entity_t
    };
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut elem: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
            as *mut ecs_expr_initializer_element_t;
        if !(!(*elem).member.is_null() || (*elem).value.is_null()
            || (*(*elem).value).kind as ::core::ffi::c_uint
                != EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*elem).value).kind as ::core::ffi::c_uint
                    != EcsExprEmptyInitializer as ::core::ffi::c_int
                        as ::core::ffi::c_uint)
        {
            let mut cfg: *mut ecs_expr_initializer_t = (*elem).value
                as *mut ecs_expr_initializer_t;
            let mut c: int32_t = 0;
            let mut cfg_count: int32_t = ecs_vec_count(&raw mut (*cfg).elements);
            let mut cfg_elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
                &raw mut (*cfg).elements,
            ) as *mut ecs_expr_initializer_element_t;
            c = 0 as ::core::ffi::c_int as int32_t;
            while c < cfg_count {
                let mut type_0: ecs_entity_t = FLECS_IDecs_entity_tID_;
                if !(*cfg_elems.offset(c as isize)).value.is_null() {
                    let mut result: ::core::ffi::c_int = flecs_script_type_check_expr(
                        t,
                        &raw mut (*cfg_elems.offset(c as isize)).value,
                        &raw mut type_0,
                    );
                    if result != 0 {
                        return result;
                    }
                }
                if !is_bitmask && !(*cfg_elems.offset(c as isize)).member.is_null()
                    && strcmp(
                        (*cfg_elems.offset(c as isize)).member,
                        b"underlying_type\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                {
                    let mut value: ecs_value_t = ecs_value_t {
                        type_0: FLECS_IDecs_entity_tID_,
                        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    };
                    if flecs_script_eval_expr(
                        (*t).v,
                        &raw mut (*cfg_elems.offset(c as isize)).value,
                        &raw mut value,
                    ) != 0
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    underlying = *(value.ptr as *mut ecs_entity_t);
                    ecs_ptr_free((*(*t).v).world, value.type_0, value.ptr);
                }
                c += 1;
            }
        }
        i += 1;
    }
    if underlying == 0 {
        underlying = FLECS_IDecs_i32_tID_;
    }
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut elem_0: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
            as *mut ecs_expr_initializer_element_t;
        if !(*elem_0).member.is_null() && !(*elem_0).value.is_null() {
            let mut result_0: ::core::ffi::c_int = flecs_script_type_check_expr(
                t,
                &raw mut (*elem_0).value,
                &raw mut underlying,
            );
            if result_0 != 0 {
                return result_0;
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_meta_type_expr(
    mut t: *mut ecs_script_type_visitor_t,
    mut expr: *mut ecs_expr_node_t,
    mut kind: ecs_entity_t,
) -> ::core::ffi::c_int {
    if expr.is_null()
        || (*expr).kind as ::core::ffi::c_uint
            != EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*expr).kind as ::core::ffi::c_uint
                != EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut initializer: *mut ecs_expr_initializer_t = expr
        as *mut ecs_expr_initializer_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*initializer).elements);
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*initializer).elements,
    ) as *mut ecs_expr_initializer_element_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if !(*elems.offset(i as isize)).value.is_null() {
            let mut m: *const ecs_member_t = flecs_script_meta_type_member(
                (*(*t).v).world,
                kind,
                (*elems.offset(i as isize)).member,
                i,
            );
            let mut type_0: ecs_entity_t = if !m.is_null() {
                (*m).type_0
            } else {
                FLECS_IDecs_entity_tID_
            };
            let mut result: ::core::ffi::c_int = flecs_script_type_check_expr(
                t,
                &raw mut (*elems.offset(i as isize)).value,
                &raw mut type_0,
            );
            if result != 0 {
                return result;
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_visitor_expr(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_component_t,
) -> ::core::ffi::c_int {
    if (*node).id.eval == FLECS_IDEcsStructID_ {
        return flecs_script_type_struct_expr(t, (*node).expr);
    }
    if (*node).id.eval == FLECS_IDEcsEnumID_ {
        return flecs_script_type_constants_expr(t, (*node).expr, false_0 != 0);
    }
    if (*node).id.eval == FLECS_IDEcsBitmaskID_ {
        return flecs_script_type_constants_expr(t, (*node).expr, true_0 != 0);
    }
    if (*node).id.eval == FLECS_IDEcsVectorID_ || (*node).id.eval == FLECS_IDEcsArrayID_
        || (*node).id.eval == FLECS_IDEcsMapID_
        || (*node).id.eval == FLECS_IDEcsPrimitiveID_
    {
        return flecs_script_type_meta_type_expr(
            t,
            (*node).expr,
            (*node).id.eval as ecs_entity_t,
        );
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_check_component_expr(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_component_t,
    mut type_0: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut init: *mut ecs_expr_initializer_t = ::core::ptr::null_mut::<
        ecs_expr_initializer_t,
    >();
    if !(*node).expr.is_null()
        && ((*(*node).expr).kind as ::core::ffi::c_uint
            == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*(*node).expr).kind as ::core::ffi::c_uint
                == EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        init = (*node).expr as *mut ecs_expr_initializer_t;
        if (*node).is_partial as ::core::ffi::c_int != 0
            || (*init).is_partial as ::core::ffi::c_int != 0
        {
            (*init).is_partial = true_0 != 0;
            init = ::core::ptr::null_mut::<ecs_expr_initializer_t>();
        } else if (*node).id.interface != 0 {
            (*init).is_partial = true_0 != 0;
        } else {
            init = ::core::ptr::null_mut::<ecs_expr_initializer_t>();
        }
    }
    let mut result: ::core::ffi::c_int = flecs_script_type_check_expr(
        t,
        &raw mut (*node).expr,
        type_0,
    );
    if !init.is_null() && (*node).expr == init as *mut ecs_expr_node_t {
        (*init).is_partial = false_0 != 0;
    }
    return result;
}
unsafe extern "C" fn flecs_script_type_untyped_template_check(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_component_t,
) -> ::core::ffi::c_int {
    if (*node).id.interface != FLECS_IDEcsStructID_ {
        return 0 as ::core::ffi::c_int;
    }
    flecs_script_eval_error_(
        (*t).v,
        node as *const ecs_script_node_t,
        b"cannot assign value to untyped template prop '%s'\0" as *const u8
            as *const ::core::ffi::c_char,
        (*node).id.first,
    );
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_script_type_with_component(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_component_t,
) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = flecs_script_type_id(
        t,
        node as *mut ::core::ffi::c_void,
        &raw mut (*node).id,
    );
    if result != 0 || (*node).expr.is_null() {
        return result;
    }
    if flecs_script_type_untyped_template_check(t, node) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut type_0: ecs_entity_t = flecs_script_type_component_type(t, node);
    if type_0 == 0 {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"unresolved component type '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).id.first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_script_type_check_component_expr(t, node, &raw mut type_0);
}
unsafe extern "C" fn flecs_script_type_check_overwrite(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_component_t,
) {
    let mut id: *mut ecs_script_id_t = &raw mut (*node).id;
    if !(*id).first_expr.is_null() || !(*id).second_expr.is_null()
        || (*id).first_sp != -(1 as int32_t) || (*id).second_sp != -(1 as int32_t)
    {
        return;
    }
    let mut name: *const ::core::ffi::c_char = (*(*(*(*t).v).entity).node).name;
    if (*t).for_entity {
        flecs_script_eval_warn_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"value of '%s' for entity '%s' is overwritten in each loop iteration: a named entity in a loop body refers to the same entity in every iteration\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*id).first,
            name,
        );
        return;
    }
    if (*t).reopened.is_null() {
        return;
    }
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*(*t).reopened).scope).stmts);
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
        &raw mut (*(*(*t).reopened).scope).stmts,
    ) as *mut *mut ecs_script_node_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if !((**stmts.offset(i as isize)).kind as ::core::ffi::c_uint
            != EcsAstComponent as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            let mut prev: *mut ecs_script_id_t = &raw mut (*(*stmts.offset(i as isize)
                as *mut ecs_script_component_t))
                .id;
            if strcmp((*prev).first, (*id).first) == 0
                && ((*prev).second == (*id).second
                    || !(*prev).second.is_null() && !(*id).second.is_null()
                        && strcmp((*prev).second, (*id).second) == 0)
            {
                flecs_script_eval_warn_(
                    (*t).v,
                    node as *const ecs_script_node_t,
                    b"value of '%s' for entity '%s' overwrites the value set by a previous scope: opening a scope for an existing entity does not create a new entity\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*id).first,
                    name,
                );
                return;
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_type_component(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_component_t,
) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = flecs_script_type_id(
        t,
        node as *mut ::core::ffi::c_void,
        &raw mut (*node).id,
    );
    if result != 0 {
        return result;
    }
    if (*(*t).v).entity.is_null() {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"missing entity for component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).id.first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*(*t).v).is_with_scope {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"invalid component in with scope\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*node).expr.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if flecs_script_type_untyped_template_check(t, node) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if !(*node).is_partial {
        flecs_script_type_check_overwrite(t, node);
    }
    if (*node).id.second.is_null() && (*node).id.eval != 0
        && ecs_has_id(
            (*(*t).v).world,
            (*node).id.eval as ecs_entity_t,
            FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ) as ::core::ffi::c_int != 0
    {
        if (*node).is_partial {
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"cannot partially assign '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).id.first,
            );
            return -(1 as ::core::ffi::c_int);
        }
        return flecs_script_type_visitor_expr(t, node);
    }
    let mut component_type: ecs_entity_t = flecs_script_type_component_type(t, node);
    if component_type == 0
        || ecs_get_type_info((*(*t).v).world, component_type as ecs_id_t).is_null()
    {
        if (*(*(*t).v).base.script).skip_unknown {
            flecs_script_skip_unknown_warn(
                &raw mut (*(*(*t).v).base.script).pub_0,
                (*node).id.first,
                b"skipped value for component without reflection data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            flecs_script_skip_unknown_drop_expr(t, &raw mut (*node).expr);
            return 0 as ::core::ffi::c_int;
        }
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            if component_type != 0 {
                b"cannot set value of '%s': not a component\0" as *const u8
                    as *const ::core::ffi::c_char
            } else {
                b"unresolved component type '%s'\0" as *const u8
                    as *const ::core::ffi::c_char
            },
            (*node).id.first,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_script_type_check_component_expr(t, node, &raw mut component_type);
}
unsafe extern "C" fn flecs_script_type_control_scope(
    mut t: *mut ecs_script_type_visitor_t,
    mut scope: *mut ecs_script_scope_t,
) -> ::core::ffi::c_int {
    let mut table: int32_t = flecs_script_type_table_new(
        t,
        (*t).table,
        flecs_script_type_owner(t),
    );
    (*t).control_depth += 1;
    let mut result: ::core::ffi::c_int = flecs_script_type_scope(
        t,
        scope,
        table,
        true_0 != 0,
        false_0 != 0,
    );
    (*t).control_depth -= 1;
    return result;
}
unsafe extern "C" fn flecs_script_type_with(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_with_t,
) -> ::core::ffi::c_int {
    if flecs_script_type_scope(
        t,
        (*node).expressions,
        (*t).table,
        false_0 != 0,
        false_0 != 0,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut old_with: bool = (*(*t).v).is_with_scope;
    (*(*t).v).is_with_scope = true_0 != 0;
    (*t).control_depth += 1;
    let mut result: ::core::ffi::c_int = flecs_script_type_scope(
        t,
        (*node).scope,
        (*t).table,
        true_0 != 0,
        false_0 != 0,
    );
    (*t).control_depth -= 1;
    (*(*t).v).is_with_scope = old_with;
    return result;
}
unsafe extern "C" fn flecs_script_type_annot(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_annot_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (*t).v;
    if (*v).base.next.is_null() {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"annotation '%s' is not applied to anything\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut kind: ecs_script_node_kind_t = (*(*v).base.next).kind;
    if kind as ::core::ffi::c_uint
        != EcsAstEntity as ::core::ffi::c_int as ::core::ffi::c_uint
        && kind as ::core::ffi::c_uint
            != EcsAstTemplate as ::core::ffi::c_int as ::core::ffi::c_uint
        && kind as ::core::ffi::c_uint
            != EcsAstAnnotation as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"annotation must be applied to an entity or template\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*v).base.prev.is_null()
        || (*(*v).base.prev).kind as ::core::ffi::c_uint
            != EcsAstAnnotation as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*t).annot_start = ecs_vec_count(&raw mut (*(*v).r).annot);
    }
    let mut template: *mut ecs_script_template_t = (*v).template;
    (*v).template = ::core::ptr::null_mut::<ecs_script_template_t>();
    let mut result: ::core::ffi::c_int = flecs_script_eval_node(
        &raw mut (*v).base,
        node as *mut ecs_script_node_t,
    );
    (*v).template = template;
    if result == 0
        && kind as ::core::ffi::c_uint
            == EcsAstEntity as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw mut (*(*v).r).annot);
        let mut annots: *mut *mut ecs_script_annot_t = ecs_vec_first(
            &raw mut (*(*v).r).annot,
        ) as *mut *mut ecs_script_annot_t;
        i = (*t).annot_start;
        while i < count {
            flecs_script_apply_tree_annot(
                *annots.offset(i as isize),
                (*v).base.next as *mut ecs_script_entity_t,
            );
            i += 1;
        }
    }
    return result;
}
unsafe extern "C" fn flecs_script_type_const(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_var_node_t,
) -> ::core::ffi::c_int {
    let mut export: bool = (*node).node.kind as ::core::ffi::c_uint
        == EcsAstExportConst as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).node.kind as ::core::ffi::c_uint
            == EcsAstExportMut as ::core::ffi::c_int as ::core::ffi::c_uint;
    if (*node).expr.is_null() {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"const variable '%s' is missing initializer\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut expected_type: ecs_entity_t = 0 as ecs_entity_t;
    if !(*node).type_0.is_null()
        && flecs_script_type_resolve_type(t, (*node).type_0, &raw mut expected_type) != 0
    {
        if flecs_script_skip_unknown_drop_var(t, node) {
            return 0 as ::core::ffi::c_int;
        }
        flecs_script_type_unresolved_ref(
            t,
            node as *mut ::core::ffi::c_void,
            (*node).type_0,
            FlecsScriptUnresolvedComponent,
        );
        if (*(*node).expr).kind as ::core::ffi::c_uint
            == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*(*node).expr).kind as ::core::ffi::c_uint
                == EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut type_0: ecs_entity_t = expected_type;
    let mut prev_unresolved: int32_t = ecs_vec_count(
        &raw mut (*(*(*t).v).base.script).unresolved_refs,
    );
    let mut expr_result: ::core::ffi::c_int = flecs_script_type_check_expr(
        t,
        &raw mut (*node).expr,
        &raw mut type_0,
    );
    if expr_result != 0 {
        if expr_result == 1 as ::core::ffi::c_int {
            flecs_script_type_skip_var(t, (*node).name);
            return 0 as ::core::ffi::c_int;
        }
        return -(1 as ::core::ffi::c_int);
    }
    if export as ::core::ffi::c_int != 0
        && ecs_vec_count(&raw mut (*(*(*t).v).base.script).unresolved_refs)
            > prev_unresolved
    {
        flecs_script_type_skip_var(t, (*node).name);
        return 0 as ::core::ffi::c_int;
    }
    (*node).eval_type = type_0;
    if (*node).is_await as ::core::ffi::c_int != 0 && export as ::core::ffi::c_int != 0 {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"await is not allowed for exported variables\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if export {
        if !ecs_script_vars_lookup((*(*t).v).vars, (*node).name).is_null() {
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"exported variable '%s' shadows a local variable\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        flecs_script_type_declare(
            t,
            (*node).name,
            ::core::ptr::null_mut::<ecs_script_entity_t>(),
            &raw mut (*node).symbol,
            false_0 != 0,
        );
        if flecs_script_type_ensure_entities(t) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        let mut old_parent: ecs_entity_t = (*(*t).v).parent;
        let mut parent: ecs_entity_t = 0;
        if flecs_script_type_ensure_owner(t, &raw mut parent) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        (*(*t).v).parent = parent;
        let mut result: ::core::ffi::c_int = flecs_script_eval_const(
            (*t).v,
            node,
            true_0 != 0,
        );
        (*(*t).v).parent = old_parent;
        if result != 0 || flecs_script_symbol_entity((*t).v, (*node).symbol) == 0 {
            return -(1 as ::core::ffi::c_int);
        }
        return 0 as ::core::ffi::c_int;
    }
    let mut owner: *mut ecs_script_entity_t = flecs_script_type_owner(t);
    let mut parent_0: ecs_entity_t = if !owner.is_null() {
        flecs_script_type_node_entity(t, owner)
    } else {
        (*(*t).v).parent
    };
    if parent_0 != 0 || owner.is_null() {
        let mut existing: ecs_entity_t = ecs_lookup_child(
            (*(*t).v).world,
            parent_0,
            (*node).name,
        );
        if existing != 0
            && !flecs_script_global_var_get(
                    (*(*t).v).world,
                    existing,
                    ::core::ptr::null_mut::<ecs_id_t>(),
                )
                .ptr
                .is_null()
        {
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"local variable '%s' shadows an exported variable\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut var: *mut ecs_script_var_t = ecs_script_vars_declare(
        (*(*t).v).vars,
        (*node).name,
    );
    if var.is_null() {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"variable '%s' redeclared\0" as *const u8 as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*var).value.type_0 = type_0;
    (*var).type_info = ecs_get_type_info((*(*t).v).world, type_0 as ecs_id_t);
    (*var).is_const = true_0 != 0;
    (*node).sp = (*var).sp;
    if (*node).is_await {
        return 0 as ::core::ffi::c_int;
    }
    let mut desc: ecs_expr_eval_desc_t = flecs_script_expr_desc((*t).v, type_0);
    if flecs_expr_visit_fold_const(
        &raw mut (*(*(*t).v).base.script).pub_0,
        &raw mut (*node).expr,
        &raw mut desc,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (*(*node).expr).kind as ::core::ffi::c_uint
        == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut value: *mut ecs_expr_value_node_t = (*node).expr
            as *mut ecs_expr_value_node_t;
        let mut ti: *const ecs_type_info_t = (*var).type_info;
        (*var).value.ptr = flecs_stack_calloc(
            &raw mut (*(*(*t).v).r).stack,
            (*ti).size,
            (*ti).alignment,
        );
        flecs_type_info_ctor((*var).value.ptr, 1 as int32_t, ti);
        ecs_ptr_copy_w_type_info((*(*t).v).world, ti, (*var).value.ptr, (*value).ptr);
        (*var).owned = true_0 != 0;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_template_var(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_var_node_t,
    mut mut_0: bool,
) -> ::core::ffi::c_int {
    if (*node).expr.is_null()
        && (mut_0 as ::core::ffi::c_int != 0
            || (*node).type_0.is_null() && !(*node).type_is_template)
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"%s variable '%s' is missing initializer\0" as *const u8
                as *const ::core::ffi::c_char,
            if mut_0 as ::core::ffi::c_int != 0 {
                b"mut\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"prop\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut type_0: ecs_entity_t = 0 as ecs_entity_t;
    if !(*node).type_0.is_null()
        && flecs_script_type_resolve_type(t, (*node).type_0, &raw mut type_0) != 0
    {
        if flecs_script_skip_unknown_drop_var(t, node) {
            return 0 as ::core::ffi::c_int;
        }
        flecs_script_type_unresolved_ref(
            t,
            node as *mut ::core::ffi::c_void,
            (*node).type_0,
            FlecsScriptUnresolvedComponent,
        );
        if (*node).expr.is_null()
            || (*(*node).expr).kind as ::core::ffi::c_uint
                == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*(*node).expr).kind as ::core::ffi::c_uint
                == EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if type_0 != 0 && !(*(*t).v).template.is_null()
        && type_0 == (*(*(*t).v).template).props.type_0
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"%s '%s' cannot have the type of the template that declares it\0"
                as *const u8 as *const ::core::ffi::c_char,
            if mut_0 as ::core::ffi::c_int != 0 {
                b"mut\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"prop\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*node).type_is_template as ::core::ffi::c_int != 0 && (*node).type_0.is_null() {
        (*node).eval_interface = FLECS_IDEcsStructID_;
        type_0 = FLECS_IDecs_script_template_ref_tID_;
    } else if (*node).type_is_template {
        if type_0 != 0
            && ecs_has_id((*(*t).v).world, type_0, FLECS_IDEcsStructID_ as ecs_id_t)
                as ::core::ffi::c_int != 0
        {
            (*node).eval_interface = type_0;
            type_0 = FLECS_IDecs_script_template_ref_tID_;
        } else {
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"type '%s' of prop '%s' is not a template or struct\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).type_0,
                (*node).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if (*node).type_is_vector {
        type_0 = flecs_script_vector_type(
            (*(*t).v).world,
            FLECS_IDecs_script_template_ref_tID_,
        );
    }
    if type_0 != 0 && ecs_get_type_info((*(*t).v).world, type_0 as ecs_id_t).is_null() {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"type of %s '%s' is not a type\0" as *const u8
                as *const ::core::ffi::c_char,
            if mut_0 as ::core::ffi::c_int != 0 {
                b"mut\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"prop\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !(*node).expr.is_null() {
        let mut result: ::core::ffi::c_int = flecs_script_type_check_expr(
            t,
            &raw mut (*node).expr,
            &raw mut type_0,
        );
        if result != 0 {
            if result == 1 as ::core::ffi::c_int {
                flecs_script_type_skip_var(t, (*node).name);
                return 0 as ::core::ffi::c_int;
            }
            return -(1 as ::core::ffi::c_int);
        }
    }
    (*node).eval_type = type_0;
    return flecs_script_template_eval_var((*t).v, node, mut_0);
}
unsafe extern "C" fn flecs_script_type_interface_var(
    mut t: *const ecs_script_type_visitor_t,
    mut sp: int32_t,
) -> ecs_entity_t {
    let mut vars: *const ecs_script_type_interface_var_t = ecs_vec_first(
        &raw const (*t).interface_vars,
    ) as *const ecs_script_type_interface_var_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*t).interface_vars);
    i = count - 1 as int32_t;
    while i >= 0 as int32_t {
        if (*vars.offset(i as isize)).sp == sp {
            return (*vars.offset(i as isize)).interface;
        }
        i -= 1;
    }
    return 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_script_type_for_interface(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_for_t,
    mut elem_type: ecs_entity_t,
) -> ecs_entity_t {
    if (*node).expr.is_null() || elem_type != FLECS_IDecs_script_template_ref_tID_
        || (*(*t).v).template.is_null()
    {
        return 0 as ecs_entity_t;
    }
    if (*(*node).expr).kind as ::core::ffi::c_uint
        != EcsExprVariable as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ecs_entity_t;
    }
    let mut sp: int32_t = (*((*node).expr as *mut ecs_expr_variable_t)).sp;
    if sp < 0 as int32_t {
        return 0 as ecs_entity_t;
    }
    if !flecs_script_template_member_is_vector((*(*t).v).template, sp) {
        return 0 as ecs_entity_t;
    }
    return flecs_script_template_member_interface((*(*t).v).template, sp);
}
unsafe extern "C" fn flecs_script_type_for(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_for_t,
) -> ::core::ffi::c_int {
    let mut state: flecs_script_for_state_t = flecs_script_for_state_t {
        kind: FlecsScriptForRange,
        vars: ::core::ptr::null_mut::<ecs_script_vars_t>(),
        var_base: 0,
        elem_var: 0,
        key_var: 0,
        index_var: 0,
        var_types: [0; 3],
        index: 0,
        from: 0,
        count: 0,
        elem_size: 0,
        key_size: 0,
        elems: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        collection: ecs_value_t {
            type_0: 0,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        map_it: ecs_map_iter_t {
            map: ::core::ptr::null::<ecs_map_t>(),
            bucket: ::core::ptr::null_mut::<ecs_bucket_t>(),
            entry: ::core::ptr::null_mut::<ecs_bucket_entry_t>(),
            res: ::core::ptr::null_mut::<ecs_map_data_t>(),
            change_count: 0,
        },
        for_slot: 0,
        force: false,
    };
    let mut collection: ecs_value_t = ecs_value_t {
        type_0: 0 as ecs_entity_t,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut expr_result: ::core::ffi::c_int = 0;
    if (*node).expr.is_null() {
        let mut type_0: ecs_entity_t = FLECS_IDecs_i32_tID_;
        expr_result = flecs_script_type_check_expr(
            t,
            &raw mut (*node).from,
            &raw mut type_0,
        );
        if expr_result != 0 {
            return if expr_result == 1 as ::core::ffi::c_int {
                0 as ::core::ffi::c_int
            } else {
                -(1 as ::core::ffi::c_int)
            };
        }
        type_0 = FLECS_IDecs_i32_tID_;
        expr_result = flecs_script_type_check_expr(
            t,
            &raw mut (*node).to,
            &raw mut type_0,
        );
        if expr_result != 0 {
            return if expr_result == 1 as ::core::ffi::c_int {
                0 as ::core::ffi::c_int
            } else {
                -(1 as ::core::ffi::c_int)
            };
        }
    } else {
        expr_result = flecs_script_type_check_expr(
            t,
            &raw mut (*node).expr,
            &raw mut collection.type_0,
        );
        if expr_result != 0 {
            return if expr_result == 1 as ::core::ffi::c_int {
                0 as ::core::ffi::c_int
            } else {
                -(1 as ::core::ffi::c_int)
            };
        }
    }
    if flecs_script_for_init(
        (*t).v,
        node,
        &raw mut state,
        (if !(*node).expr.is_null() {
            &raw mut collection
        } else {
            ::core::ptr::null_mut::<ecs_value_t>()
        }),
    ) != 0
        || flecs_script_for_declare_vars((*t).v, node, &raw mut state, true_0 != 0) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*node).loop_var_count {
        (*node).loop_var_sp[i as usize] = (*(*(*t).v).vars).sp + i;
        i += 1;
    }
    let mut interface_var_count: int32_t = ecs_vec_count(&raw mut (*t).interface_vars);
    let mut elem_interface: ecs_entity_t = flecs_script_type_for_interface(
        t,
        node,
        state.var_types[state.elem_var as usize],
    );
    if elem_interface != 0 {
        let mut iv: *mut ecs_script_type_interface_var_t = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*t).interface_vars,
            ::core::mem::size_of::<ecs_script_type_interface_var_t>() as ecs_size_t,
        ) as *mut ecs_script_type_interface_var_t;
        (*iv).sp = (*node).loop_var_sp[state.elem_var as usize];
        (*iv).interface = elem_interface;
    }
    let mut old_for_static: bool = (*t).for_static;
    let mut old_for_entity: bool = (*t).for_entity;
    (*t).for_static = true_0 != 0;
    (*t).for_entity = false_0 != 0;
    (*t).for_depth += 1;
    let mut result: ::core::ffi::c_int = flecs_script_type_control_scope(
        t,
        (*node).scope,
    );
    (*t).for_depth -= 1;
    (*t).for_static = old_for_static;
    (*t).for_entity = old_for_entity;
    ecs_vec_set_count(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).interface_vars,
        ::core::mem::size_of::<ecs_script_type_interface_var_t>() as ecs_size_t,
        interface_var_count,
    );
    (*(*t).v).vars = ecs_script_vars_pop((*(*t).v).vars);
    return result;
}
unsafe extern "C" fn flecs_script_type_pair_scope(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_pair_scope_t,
) -> ::core::ffi::c_int {
    let mut names: [*const ::core::ffi::c_char; 2] = [
        (*node).id.first,
        (*node).id.second,
    ];
    let mut exprs: [*mut ecs_expr_node_t; 2] = [
        (*node).id.first_expr,
        (*node).id.second_expr,
    ];
    let mut slots: [*mut int32_t; 2] = [
        &raw mut (*node).id.first_symbol,
        &raw mut (*node).id.second_symbol,
    ];
    let mut i: int32_t = 0 as int32_t;
    while i < 2 as int32_t {
        let mut name: *const ::core::ffi::c_char = names[i as usize];
        if !(name.is_null() || !exprs[i as usize].is_null()
            || *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '$' as i32
            || strcmp(name, b"this\0" as *const u8 as *const ::core::ffi::c_char) == 0)
        {
            if i == 1 as int32_t {
                flecs_script_type_declare(
                    t,
                    name,
                    ::core::ptr::null_mut::<ecs_script_entity_t>(),
                    slots[i as usize],
                    true_0 != 0,
                );
            } else {
                let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
                    kind: FlecsScriptSymbolNone,
                    entity: 0,
                    slot: 0,
                    sp: 0,
                };
                if flecs_script_type_lookup(
                    t,
                    0 as ecs_entity_t,
                    name,
                    FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t,
                    ::core::ptr::null_mut::<ecs_entity_t>(),
                    &raw mut symbol,
                ) != 0
                {
                    flecs_script_type_declare(
                        t,
                        name,
                        ::core::ptr::null_mut::<ecs_script_entity_t>(),
                        slots[i as usize],
                        true_0 != 0,
                    );
                }
            }
        }
        i += 1;
    }
    if flecs_script_type_id(t, node as *mut ::core::ffi::c_void, &raw mut (*node).id)
        == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut result: ::core::ffi::c_int = flecs_script_type_control_scope(
        t,
        (*node).scope,
    );
    return result;
}
unsafe extern "C" fn flecs_script_type_if(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_if_t,
) -> ::core::ffi::c_int {
    if flecs_script_type_check_expr(
        t,
        &raw mut (*node).expr,
        ::core::ptr::null_mut::<ecs_entity_t>(),
    ) == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_script_type_control_scope(t, (*node).if_true) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_script_type_control_scope(t, (*node).if_false);
}
unsafe extern "C" fn flecs_script_type_try(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_try_t,
) -> ::core::ffi::c_int {
    if flecs_script_type_control_scope(t, (*node).try_scope) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).catches);
    let mut catches: *mut ecs_script_catch_t = ecs_vec_first(&raw mut (*node).catches)
        as *mut ecs_script_catch_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut catch_: *mut ecs_script_catch_t = catches.offset(i as isize)
            as *mut ecs_script_catch_t;
        (*catch_).eval_error = 0 as ecs_entity_t;
        (*catch_).error_symbol = -(1 as ::core::ffi::c_int) as int32_t;
        if !(*catch_).error.is_null() {
            let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
                kind: FlecsScriptSymbolNone,
                entity: 0,
                slot: 0,
                sp: 0,
            };
            if flecs_script_type_lookup(
                t,
                0 as ecs_entity_t,
                (*catch_).error,
                FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t,
                ::core::ptr::null_mut::<ecs_entity_t>(),
                &raw mut symbol,
            ) != 0
            {
                flecs_script_type_unresolved_ref(
                    t,
                    node as *mut ::core::ffi::c_void,
                    (*catch_).error,
                    FlecsScriptUnresolvedEntity,
                );
            } else if symbol.kind as ::core::ffi::c_uint
                == FlecsScriptSymbolEntitySlot as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                (*catch_).error_symbol = symbol.slot;
            } else {
                (*catch_).eval_error = symbol.entity;
            }
        }
        if flecs_script_type_control_scope(t, (*catch_).scope) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_function(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_function_node_t,
) -> ::core::ffi::c_int {
    let mut fn_desc: ecs_function_desc_t = ecs_function_desc_t {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        parent: 0,
        params: [ecs_script_parameter_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: 0,
            optional: false,
            brief: ::core::ptr::null::<::core::ffi::c_char>(),
        }; 16],
        return_type: 0,
        callback: None,
        vector_callbacks: [None; 18],
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut table: int32_t = 0;
    let mut prev_unresolved: int32_t = 0;
    let mut prev_skip_count: int32_t = 0;
    let mut old_function_scope: bool = false;
    let mut current_block: u64;
    if (*t).template_scope {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"fn is not allowed in template\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if ecs_vec_count(&raw mut (*node).params) > FLECS_SCRIPT_FUNCTION_ARGS_MAX as int32_t
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"too many parameters for function '%s' (max %d)\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).name,
            16 as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int);
    }
    flecs_script_type_declare(
        t,
        (*node).name,
        ::core::ptr::null_mut::<ecs_script_entity_t>(),
        &raw mut (*node).symbol,
        false_0 != 0,
    );
    if flecs_script_type_resolve_type(
        t,
        (*node).return_type,
        &raw mut (*node).eval_return_type,
    ) != 0
    {
        if !flecs_script_skip_unknown_drop_fn(t, node, (*node).return_type) {
            flecs_script_type_unresolved_ref(
                t,
                &raw mut (*node).return_type_node as *mut ::core::ffi::c_void,
                (*node).return_type,
                FlecsScriptUnresolvedComponent,
            );
        }
        return 0 as ::core::ffi::c_int;
    }
    let mut parent: ecs_entity_t = 0;
    if flecs_script_type_ensure_owner(t, &raw mut parent) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut fn_entity: ecs_entity_t = 0 as ecs_entity_t;
    let mut keep: bool = false_0 != 0;
    let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut outer_vars: *mut ecs_script_vars_t = (*(*t).v).vars;
    (*(*t).v).vars = flecs_script_vars_push(
        ::core::ptr::null_mut::<ecs_script_vars_t>(),
        &raw mut (*(*(*t).v).r).stack,
        (*(*(*t).v).r).allocator,
    );
    let mut i: int32_t = 0;
    let mut param_count: int32_t = ecs_vec_count(&raw mut (*node).params);
    let mut params: *mut ecs_script_fn_param_t = ecs_vec_first(&raw mut (*node).params)
        as *mut ecs_script_fn_param_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(i < param_count) {
            current_block = 7056779235015430508;
            break;
        }
        if flecs_script_type_resolve_type(
            t,
            (*params.offset(i as isize)).type_0,
            &raw mut (*params.offset(i as isize)).eval_type,
        ) != 0
        {
            if !flecs_script_skip_unknown_drop_fn(
                t,
                node,
                (*params.offset(i as isize)).type_0,
            ) {
                flecs_script_type_unresolved_ref(
                    t,
                    &raw mut (*params.offset(i as isize)).node
                        as *mut ::core::ffi::c_void,
                    (*params.offset(i as isize)).type_0,
                    FlecsScriptUnresolvedComponent,
                );
            }
            result = 0 as ::core::ffi::c_int;
            current_block = 1790450654133197022;
            break;
        } else {
            let mut var: *mut ecs_script_var_t = ecs_script_vars_declare(
                (*(*t).v).vars,
                (*params.offset(i as isize)).name,
            );
            if var.is_null() {
                flecs_script_eval_error_(
                    (*t).v,
                    &raw mut (*params.offset(i as isize)).node
                        as *const ecs_script_node_t,
                    b"duplicate parameter '%s' in function '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*params.offset(i as isize)).name,
                    (*node).name,
                );
                current_block = 1790450654133197022;
                break;
            } else {
                (*params.offset(i as isize)).sp = (*var).sp;
                (*var).value.type_0 = (*params.offset(i as isize)).eval_type;
                (*var).type_info = ecs_get_type_info(
                    (*(*t).v).world,
                    (*params.offset(i as isize)).eval_type as ecs_id_t,
                );
                i += 1;
            }
        }
    }
    match current_block {
        7056779235015430508 => {
            fn_desc = ecs_function_desc_t {
                name: (*node).name,
                parent: parent,
                params: [ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                }; 16],
                return_type: (*node).eval_return_type,
                callback: Some(
                    flecs_script_user_function_callback
                        as unsafe extern "C" fn(
                            *const ecs_function_ctx_t,
                            int32_t,
                            *const ecs_value_t,
                            *mut ecs_value_t,
                        ) -> (),
                ),
                vector_callbacks: [None; 18],
                ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < param_count {
                fn_desc.params[i as usize].name = (*params.offset(i as isize)).name;
                fn_desc.params[i as usize].type_0 = (*params.offset(i as isize))
                    .eval_type;
                i += 1;
            }
            fn_entity = ecs_function_init((*(*t).v).world, &raw mut fn_desc);
            if fn_entity == 0 {
                flecs_script_eval_error_(
                    (*t).v,
                    node as *const ecs_script_node_t,
                    b"failed to register function '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*node).name,
                );
            } else {
                flecs_script_symbol_set((*t).v, (*node).symbol, fn_entity);
                if !(flecs_script_type_ensure_entities(t) != 0) {
                    table = flecs_script_type_table_new(
                        t,
                        (*t).table,
                        flecs_script_type_owner(t),
                    );
                    prev_unresolved = ecs_vec_count(
                        &raw mut (*(*(*t).v).base.script).unresolved_refs,
                    );
                    prev_skip_count = (*t).skip_count;
                    old_function_scope = (*t).function_scope;
                    (*t).function_scope = true_0 != 0;
                    result = flecs_script_type_scope(
                        t,
                        (*node).body,
                        table,
                        false_0 != 0,
                        false_0 != 0,
                    );
                    if result == 0 && !(*node).return_expr.is_null() {
                        let mut return_type: ecs_entity_t = (*node).eval_return_type;
                        result = flecs_script_type_check_expr(
                            t,
                            &raw mut (*node).return_expr,
                            &raw mut return_type,
                        );
                    }
                    (*t).function_scope = old_function_scope;
                    if result == 0 && (*t).skip_count == prev_skip_count
                        && ecs_vec_count(
                            &raw mut (*(*(*t).v).base.script).unresolved_refs,
                        ) == prev_unresolved
                    {
                        result = flecs_script_eval_function((*t).v, node, fn_entity);
                        keep = result == 0;
                    } else if result != -(1 as ::core::ffi::c_int) {
                        if (*(&raw mut (*(*(*t).v).base.script).pub_0
                            as *mut ecs_script_impl_t))
                            .skip_unknown
                        {
                            flecs_script_skip_unknown_warn(
                                &raw mut (*(*(*t).v).base.script).pub_0,
                                (*node).name,
                                b"skipped function with unresolved reference\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            (*node).node.skip = true_0 != 0;
                        }
                        result = 0 as ::core::ffi::c_int;
                    }
                }
            }
        }
        _ => {}
    }
    ecs_script_vars_pop((*(*t).v).vars);
    (*(*t).v).vars = outer_vars;
    if fn_entity != 0 && !keep {
        ecs_delete((*(*t).v).world, fn_entity);
        flecs_script_symbol_set((*t).v, (*node).symbol, 0 as ecs_entity_t);
    }
    return result;
}
unsafe extern "C" fn flecs_script_type_entity_name_ref(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_entity_t,
) -> bool {
    if !flecs_script_is_var_name((*node).name) {
        return false_0 != 0;
    }
    let mut var: *mut ecs_script_var_t = ecs_script_vars_lookup(
        (*(*t).v).vars,
        (*node).name.offset(1 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_char,
    );
    if var.is_null() || (*var).value.type_0 != FLECS_IDecs_entity_tID_
        || flecs_script_type_var_interface(t, (*var).sp) != 0
    {
        return false_0 != 0;
    }
    let mut expr: *mut ecs_expr_node_t = (*node).name_expr;
    if (*expr).kind as ::core::ffi::c_uint
        == EcsExprInterpolatedString as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut script: *mut ecs_script_t = &raw mut (*(*(*t).v).base.script).pub_0;
        (*node).name_expr = flecs_expr_variable_from(
            script,
            expr,
            (*node).name.offset(1 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char,
        ) as *mut ecs_expr_node_t;
        flecs_expr_visit_free(script, expr);
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_type_entity(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_entity_t,
    mut allow_type: bool,
) -> ::core::ffi::c_int {
    (*node).eval = 0 as ecs_entity_t;
    (*node).eval_kind = 0 as ecs_entity_t;
    (*node).kind_symbol = -(1 as ::core::ffi::c_int) as int32_t;
    (*node).kind_sp = -(1 as ::core::ffi::c_int) as int32_t;
    (*node).type_index = 0 as ::core::ffi::c_int as int32_t;
    let mut entry: *mut ecs_script_type_entity_t = ::core::ptr::null_mut::<
        ecs_script_type_entity_t,
    >();
    let mut child_table: int32_t = 0;
    if !(*node).name.is_null() && (*node).name_expr.is_null() {
        entry = flecs_script_type_declare(
            t,
            (*node).name,
            node,
            &raw mut (*node).symbol,
            true_0 != 0,
        );
        child_table = (*entry).child_table;
    } else {
        if (*node).symbol == -(1 as int32_t) && (*t).for_depth == 0
            && !(*t).function_scope
        {
            (*node).symbol = flecs_script_type_slot_new(t, -(1 as int32_t));
        }
        child_table = flecs_script_type_table_new(t, (*t).table, node);
    }
    if !(*node).name_expr.is_null() {
        let mut type_0: ecs_entity_t = if flecs_script_type_entity_name_ref(t, node)
            as ::core::ffi::c_int != 0
        {
            FLECS_IDecs_entity_tID_
        } else {
            FLECS_IDecs_string_tID_
        };
        let mut result: ::core::ffi::c_int = flecs_script_type_check_expr(
            t,
            &raw mut (*node).name_expr,
            &raw mut type_0,
        );
        if result != 0 {
            return if result == 1 as ::core::ffi::c_int {
                0 as ::core::ffi::c_int
            } else {
                -(1 as ::core::ffi::c_int)
            };
        }
    }
    if !(*node).kind.is_null() {
        if *(*node).kind.offset(0 as ::core::ffi::c_int as isize) == 0 {
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"invalid empty entity kind\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if strcmp((*node).kind, b"prefab\0" as *const u8 as *const ::core::ffi::c_char)
            == 0
        {
            (*node).eval_kind = EcsPrefab;
        } else {
            let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
                kind: FlecsScriptSymbolNone,
                entity: 0,
                slot: 0,
                sp: 0,
            };
            if flecs_script_type_lookup(
                t,
                0 as ecs_entity_t,
                (*node).kind,
                FlecsScriptLookupAll as ::core::ffi::c_int as ecs_flags32_t,
                ::core::ptr::null_mut::<ecs_entity_t>(),
                &raw mut symbol,
            ) != 0
            {
                flecs_script_type_unresolved_ref(
                    t,
                    node as *mut ::core::ffi::c_void,
                    (*node).kind,
                    FlecsScriptUnresolvedEntity,
                );
            } else if symbol.kind as ::core::ffi::c_uint
                == FlecsScriptSymbolVariable as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut var: *mut ecs_script_var_t = ecs_script_vars_from_sp(
                    (*(*t).v).vars,
                    symbol.sp,
                );
                if var.is_null() || (*var).value.type_0 != FLECS_IDecs_entity_tID_ {
                    flecs_script_eval_error_(
                        (*t).v,
                        node as *const ecs_script_node_t,
                        b"variable '%s' must be of type entity\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*node).kind,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
                (*node).kind_sp = symbol.sp;
            } else if symbol.kind as ::core::ffi::c_uint
                == FlecsScriptSymbolEntitySlot as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                (*node).kind_symbol = symbol.slot;
                (*node).eval_kind = symbol.entity;
            } else {
                (*node).eval_kind = symbol.entity;
            }
        }
    }
    (*node).is_type = (*node).eval_kind != 0
        && ecs_has_id(
            (*(*t).v).world,
            (*node).eval_kind,
            FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ) as ::core::ffi::c_int != 0;
    if (*node).is_type {
        let mut script: *const EcsScript = ecs_get_id(
            (*(*t).v).world,
            (*node).eval_kind,
            FLECS_IDEcsScriptID_ as ecs_id_t,
        ) as *const EcsScript;
        if !script.is_null() && !(*script).template_.is_null() {
            (*node).is_type = false_0 != 0;
        }
    }
    if (*node).is_type as ::core::ffi::c_int != 0
        && (!allow_type || (*t).control_depth != 0
            || (*t).template_scope as ::core::ffi::c_int != 0
            || (*t).function_scope as ::core::ffi::c_int != 0)
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"type definitions are only allowed in entity scopes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*node).eval_kind == EcsPrefab && !(*node).tree_annot {
        flecs_script_apply_tree(node, true_0 != 0, false_0 != 0);
    }
    let mut state: flecs_script_entity_state_t = flecs_script_entity_state_t {
        node: node,
        eval: 0,
        eval_kind: (*node).eval_kind,
        prev_entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
        prev_template_entity: 0,
        prev_force: false,
        prev_is_with_scope: false,
        symbol: 0,
        for_slot: 0,
        created: false,
    };
    let mut old_entity: *mut flecs_script_entity_state_t = (*(*t).v).entity;
    let mut old_with: bool = (*(*t).v).is_with_scope;
    (*(*t).v).entity = &raw mut state;
    (*(*t).v).is_with_scope = false_0 != 0;
    let mut old_for_static: bool = (*t).for_static;
    let mut old_for_entity: bool = (*t).for_entity;
    let mut old_reopened: *mut ecs_script_entity_t = (*t).reopened;
    (*t).for_entity = (*t).for_static as ::core::ffi::c_int != 0 && !entry.is_null();
    (*t).for_static = (*t).for_entity;
    (*t).reopened = if !entry.is_null() && (*entry).node != node {
        (*entry).node
    } else {
        ::core::ptr::null_mut::<ecs_script_entity_t>()
    };
    if !(*node).is_type {
        ecs_vec_clear(&raw mut (*(*(*t).v).r).annot);
    }
    let mut prev_unresolved: int32_t = ecs_vec_count(
        &raw mut (*(*(*t).v).base.script).unresolved_refs,
    );
    let mut result_0: ::core::ffi::c_int = flecs_script_type_scope(
        t,
        (*node).scope,
        child_table,
        true_0 != 0,
        true_0 != 0,
    );
    (*(*t).v).entity = old_entity;
    (*(*t).v).is_with_scope = old_with;
    (*t).for_static = old_for_static;
    (*t).for_entity = old_for_entity;
    (*t).reopened = old_reopened;
    if result_0 != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if (*node).is_type {
        if ecs_vec_count(&raw mut (*(*(*t).v).base.script).unresolved_refs)
            > prev_unresolved
        {
            return 0 as ::core::ffi::c_int;
        }
        if flecs_script_type_ensure_node(t, node) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        if !entry.is_null() {
            entry = flecs_script_type_entity_from_node(t, node);
        }
        let mut old_parent: ecs_entity_t = (*(*t).v).parent;
        let mut parent: ecs_entity_t = if !entry.is_null() {
            flecs_script_type_parent(t, (*entry).parent_node, (*entry).parent)
        } else {
            old_parent
        };
        (*(*t).v).parent = parent;
        let mut out: ecs_entity_t = 0 as ecs_entity_t;
        result_0 = flecs_script_eval_entity(
            (*t).v,
            &raw mut (*(*(*t).v).base.script).pub_0,
            (*(*t).v).vars,
            node,
            &raw mut out,
        );
        (*(*t).v).parent = old_parent;
        if result_0 != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        if (*node).symbol != -(1 as int32_t) {
            flecs_script_symbol_set((*t).v, (*node).symbol, out);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_template(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_template_node_t,
) -> ::core::ffi::c_int {
    if (*t).template_scope {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"nested templates are not allowed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    flecs_script_type_declare(
        t,
        (*node).name,
        ::core::ptr::null_mut::<ecs_script_entity_t>(),
        &raw mut (*node).symbol,
        true_0 != 0,
    );
    if flecs_script_type_ensure_entities(t) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut old_parent: ecs_entity_t = (*(*t).v).parent;
    let mut parent: ecs_entity_t = 0;
    if flecs_script_type_ensure_owner(t, &raw mut parent) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*(*t).v).parent = parent;
    (*node).eval_base = 0 as ecs_entity_t;
    if !(*node).base.is_null() {
        if flecs_script_type_resolve_type(t, (*node).base, &raw mut (*node).eval_base)
            != 0
        {
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"unresolved base '%s' for template '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).base,
                (*node).name,
            );
            (*(*t).v).parent = old_parent;
            return -(1 as ::core::ffi::c_int);
        }
    }
    (*node).eval_parent = 0 as ecs_entity_t;
    if !(*node).parent.is_null()
        && flecs_script_type_resolve_type(
            t,
            (*node).parent,
            &raw mut (*node).eval_parent,
        ) != 0
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"unresolved parent template '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).parent,
        );
        (*(*t).v).parent = old_parent;
        return -(1 as ::core::ffi::c_int);
    }
    let mut result: ::core::ffi::c_int = flecs_script_eval_template((*t).v, node);
    (*(*t).v).parent = old_parent;
    return result;
}
unsafe extern "C" fn flecs_script_type_module(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_module_t,
) -> ::core::ffi::c_int {
    flecs_script_type_declare(
        t,
        (*node).name,
        ::core::ptr::null_mut::<ecs_script_entity_t>(),
        &raw mut (*node).symbol,
        false_0 != 0,
    );
    let mut old_parent: ecs_entity_t = (*(*t).v).parent;
    let mut old_scope: ecs_entity_t = ecs_set_scope((*(*t).v).world, 0 as ecs_entity_t);
    let mut old_script_tag: ecs_id_t = (*(*t).v).script_tag;
    (*(*t).v).parent = 0 as ecs_entity_t;
    (*(*t).v).script_tag = 0 as ecs_id_t;
    (*node).eval = flecs_script_create_entity((*t).v, (*node).name);
    (*(*t).v).script_tag = old_script_tag;
    ecs_set_scope((*(*t).v).world, old_scope);
    if (*node).eval == 0 {
        (*(*t).v).parent = old_parent;
        return -(1 as ::core::ffi::c_int);
    }
    ecs_add_id((*(*t).v).world, (*node).eval, EcsModule as ecs_id_t);
    (*(*t).v).module = (*node).eval;
    (*(*t).v).parent = (*node).eval;
    flecs_script_symbol_set((*t).v, (*node).symbol, (*node).eval);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_using(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_using_t,
) -> ::core::ffi::c_int {
    let mut a: *mut ecs_allocator_t = (*(*(*t).v).r).allocator;
    let mut name: *const ::core::ffi::c_char = (*node).name;
    let mut len: int32_t = strlen(name) as int32_t;
    let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if len > 2 as int32_t
        && strcmp(
            name.offset((len - 2 as int32_t) as isize) as *const ::core::ffi::c_char,
            b".*\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
    {
        path = flecs_strdup(a, name);
        *path.offset((len - 2 as int32_t) as isize) = '\0' as i32 as ::core::ffi::c_char;
        name = path;
    }
    let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: 0,
        sp: 0,
    };
    let mut result: ::core::ffi::c_int = flecs_script_type_lookup(
        t,
        0 as ecs_entity_t,
        name,
        FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t,
        ::core::ptr::null_mut::<ecs_entity_t>(),
        &raw mut symbol,
    );
    if !path.is_null() {
        flecs_bfree_w_dbg_info(
            if !path.is_null() {
                flecs_allocator_get(
                    a,
                    ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t
                        * (len as ecs_size_t + 1 as ecs_size_t),
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            path as *mut ::core::ffi::c_void,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if result != 0 || symbol.entity == 0 {
        if (*(&raw mut (*(*(*t).v).base.script).pub_0 as *mut ecs_script_impl_t))
            .skip_unknown
        {
            flecs_script_skip_unknown_warn(
                &raw mut (*(*(*t).v).base.script).pub_0,
                (*node).name,
                b"skipped using with unresolved identifier\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*node).node.skip = true_0 != 0;
            return 0 as ::core::ffi::c_int;
        }
        flecs_script_type_unresolved_ref(
            t,
            node as *mut ::core::ffi::c_void,
            (*node).name,
            FlecsScriptUnresolvedEntity,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*node).eval = symbol.entity;
    return flecs_script_eval_node(
        &raw mut (*(*t).v).base,
        node as *mut ecs_script_node_t,
    );
}
unsafe extern "C" fn flecs_script_type_async(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_async_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (*t).v;
    if (*t).async_scope {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"async blocks cannot be nested\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut parent: *mut ecs_script_scope_t = if (*v).base.depth >= 2 as int32_t {
        (*v).base.nodes[((*v).base.depth - 2 as int32_t) as usize]
            as *mut ecs_script_scope_t
    } else {
        ::core::ptr::null_mut::<ecs_script_scope_t>()
    };
    let mut in_root: bool = parent == (*(*v).base.script).root;
    let mut in_template: bool = !(*v).template.is_null() && !(*t).function_scope
        && (parent == (*(*(*v).template).node).scope
            || !(*v).entity.is_null() && parent == (*(*(*v).entity).node).scope);
    if !in_root && !in_template {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"async blocks are only allowed in the root scope of a script or in template entity scopes\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if in_template {
        (*v).vars = flecs_script_vars_push(
            (*v).vars,
            &raw mut (*(*v).r).stack,
            (*(*v).r).allocator,
        );
        let mut this_var: *mut ecs_script_var_t = ecs_script_vars_declare(
            (*v).vars,
            b"this\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*this_var).value.type_0 = FLECS_IDecs_entity_tID_;
    }
    let mut old_for_depth: int32_t = (*t).for_depth;
    (*t).for_depth = 0 as ::core::ffi::c_int as int32_t;
    (*t).async_scope = true_0 != 0;
    let mut result: ::core::ffi::c_int = flecs_script_type_control_scope(
        t,
        (*node).scope,
    );
    (*t).async_scope = false_0 != 0;
    (*t).for_depth = old_for_depth;
    if in_template {
        (*v).vars = ecs_script_vars_pop((*v).vars);
    }
    return result;
}
unsafe extern "C" fn flecs_script_type_while(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_while_t,
) -> ::core::ffi::c_int {
    if !(*t).async_scope {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"while is only allowed in async blocks\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut type_0: ecs_entity_t = 0 as ecs_entity_t;
    let mut expr_result: ::core::ffi::c_int = flecs_script_type_check_expr(
        t,
        &raw mut (*node).expr,
        &raw mut type_0,
    );
    if expr_result == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    if expr_result == 0 && type_0 != 0 {
        let mut type_ptr: *const EcsType = ecs_get_id(
            (*(*t).v).world,
            type_0,
            FLECS_IDEcsTypeID_ as ecs_id_t,
        ) as *const EcsType;
        if type_ptr.is_null()
            || (*type_ptr).kind as ::core::ffi::c_uint
                != EcsPrimitiveType as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*type_ptr).kind as ::core::ffi::c_uint
                    != EcsEnumType as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*type_ptr).kind as ::core::ffi::c_uint
                    != EcsBitmaskType as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            flecs_script_eval_error_(
                (*t).v,
                node as *const ecs_script_node_t,
                b"value of type %s cannot be used as while condition\0" as *const u8
                    as *const ::core::ffi::c_char,
                flecs_errstr(
                    ecs_get_path_w_sep(
                        (*(*t).v).world,
                        0 as ecs_entity_t,
                        type_0,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    (*t).for_depth += 1;
    let mut result: ::core::ffi::c_int = flecs_script_type_control_scope(
        t,
        (*node).scope,
    );
    (*t).for_depth -= 1;
    return result;
}
unsafe extern "C" fn flecs_script_type_is_number(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
) -> bool {
    let mut p: *const EcsPrimitive = ecs_get_id(
        world,
        type_0,
        FLECS_IDEcsPrimitiveID_ as ecs_id_t,
    ) as *const EcsPrimitive;
    return !p.is_null()
        && (*p).kind as ::core::ffi::c_uint
            != EcsString as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*p).kind as ::core::ffi::c_uint
            != EcsEntity as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*p).kind as ::core::ffi::c_uint
            != EcsId as ::core::ffi::c_int as ::core::ffi::c_uint;
}
unsafe extern "C" fn flecs_script_type_assign(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_assign_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (*t).v;
    if !(*t).async_scope {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"assignment is only allowed in async blocks\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut template: *mut ecs_script_template_t = (*v).template;
    let mut var: *mut ecs_script_var_t = ecs_script_vars_lookup((*v).vars, (*node).name);
    let mut qualified: bool = strncmp(
        (*node).name,
        b"parent.\0" as *const u8 as *const ::core::ffi::c_char,
        7 as ::core::ffi::c_int as size_t,
    ) == 0;
    let mut component: ecs_entity_t = 0 as ecs_entity_t;
    let mut m: *const ecs_member_t = ::core::ptr::null::<ecs_member_t>();
    (*node).parent = false_0 != 0;
    (*node).global = 0 as ecs_entity_t;
    if (var.is_null() || qualified as ::core::ffi::c_int != 0) && !template.is_null()
        && (*template).parent_type != 0
    {
        let mut name: *const ::core::ffi::c_char = if qualified as ::core::ffi::c_int
            != 0
        {
            (*node).name.offset(7 as ::core::ffi::c_int as isize)
        } else {
            (*node).name
        };
        if !strchr(name, '.' as i32).is_null() {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"assignment requires a mut variable name\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        m = flecs_script_template_parent_member(
            (*v).world,
            template,
            name,
            &raw mut component,
        );
        if !m.is_null() && component != (*template).parent_type {
            (*node).parent = true_0 != 0;
        } else {
            m = ::core::ptr::null::<ecs_member_t>();
        }
    }
    if !(*node).parent && !var.is_null() && !template.is_null() {
        let mut members: *mut ecs_script_template_member_t = ecs_vec_first(
            &raw mut (*template).members,
        ) as *mut ecs_script_template_member_t;
        let mut count: int32_t = ecs_vec_count(&raw mut (*template).members);
        let mut i: int32_t = 0 as int32_t;
        while i < count {
            if (*members.offset(i as isize)).sp == (*var).sp
                && (*members.offset(i as isize)).is_mut as ::core::ffi::c_int != 0
            {
                component = (*template).muts.type_0;
                let mut st: *const EcsStruct = ecs_get_id(
                    (*v).world,
                    component,
                    FLECS_IDEcsStructID_ as ecs_id_t,
                ) as *const EcsStruct;
                m = ecs_vec_get(
                    &raw const (*st).members,
                    ::core::mem::size_of::<ecs_member_t>() as ecs_size_t,
                    (*members.offset(i as isize)).index,
                ) as *mut ecs_member_t;
                break;
            } else {
                i += 1;
            }
        }
    }
    let mut global: ecs_value_t = ecs_value_t {
        type_0: 0 as ecs_entity_t,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if m.is_null() && var.is_null() {
        let mut desc: ecs_expr_eval_desc_t = flecs_script_expr_desc(
            v,
            0 as ecs_entity_t,
        );
        let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
            kind: FlecsScriptSymbolNone,
            entity: 0,
            slot: 0,
            sp: 0,
        };
        let mut global_component: ecs_id_t = 0 as ecs_id_t;
        if flecs_script_symbol_lookup(
            &raw mut (*(*v).base.script).pub_0,
            &raw mut desc,
            0 as ecs_entity_t,
            (*node).name,
            FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t,
            &raw mut symbol,
        ) == 0
            && symbol.kind as ::core::ffi::c_uint
                == FlecsScriptSymbolGlobalVariable as ::core::ffi::c_int
                    as ::core::ffi::c_uint
        {
            global = flecs_script_global_var_get(
                (*v).world,
                symbol.entity,
                &raw mut global_component,
            );
        }
        if global_component == FLECS_IDEcsScriptMutVarID_ {
            (*node).global = symbol.entity;
        }
    }
    if m.is_null() && (*node).global == 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"cannot assign to '%s': only mut variables of a template or exported mut variables can be assigned\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut var_type: ecs_entity_t = if (*node).global != 0 {
        global.type_0
    } else if (*node).parent as ::core::ffi::c_int != 0 {
        (*m).type_0
    } else {
        (*var).value.type_0
    };
    let mut sp: int32_t = if (*node).global != 0 {
        -(1 as int32_t)
    } else if (*node).parent as ::core::ffi::c_int != 0 {
        (*template).parent_sp
    } else {
        (*var).sp
    };
    let mut type_0: ecs_entity_t = var_type;
    let mut result: ::core::ffi::c_int = flecs_script_type_check_expr(
        t,
        &raw mut (*node).expr,
        &raw mut type_0,
    );
    if result != 0 {
        if result == 1 as ::core::ffi::c_int {
            (*node).node.skip = true_0 != 0;
            return 0 as ::core::ffi::c_int;
        }
        return -(1 as ::core::ffi::c_int);
    }
    if type_0 != var_type
        && (!flecs_script_type_is_number((*v).world, var_type)
            || !flecs_script_type_is_number((*v).world, type_0))
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"expression of type %s is incompatible with type %s of variable '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    (*v).world,
                    0 as ecs_entity_t,
                    type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
            flecs_errstr_1(
                ecs_get_path_w_sep(
                    (*v).world,
                    0 as ecs_entity_t,
                    var_type,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    type_0 = var_type;
    (*node).eval_type = type_0;
    (*node).sp = sp;
    (*node).component = if (*node).global != 0 {
        FLECS_IDEcsScriptMutVarID_
    } else {
        component
    };
    (*node).offset = if !m.is_null() { (*m).offset } else { 0 as int32_t };
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_type_node(
    mut t: *mut ecs_script_type_visitor_t,
    mut node: *mut ecs_script_node_t,
    mut allow_type: bool,
) -> ::core::ffi::c_int {
    if (*t).function_scope as ::core::ffi::c_int != 0
        && (*node).kind as ::core::ffi::c_uint
            != EcsAstConst as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_eval_error_(
            (*t).v,
            node as *const ecs_script_node_t,
            b"only const declarations are allowed in fn body\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*t).async_scope {
        match (*node).kind as ::core::ffi::c_uint {
            0 | 12 | 21 | 22 | 17 | 18 | 25 | 23 | 26 => {}
            _ => {
                flecs_script_eval_error_(
                    (*t).v,
                    node as *const ecs_script_node_t,
                    b"%s statement is not allowed in async block\0" as *const u8
                        as *const ::core::ffi::c_char,
                    flecs_script_node_kind_str(node),
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    match (*node).kind as ::core::ffi::c_uint {
        0 => return flecs_script_type_control_scope(t, node as *mut ecs_script_scope_t),
        1 => return flecs_script_type_tag(t, node as *mut ecs_script_tag_t),
        3 => {
            return flecs_script_type_id(
                t,
                node as *mut ::core::ffi::c_void,
                &raw mut (*(node as *mut ecs_script_tag_t)).id,
            );
        }
        2 => return flecs_script_type_component(t, node as *mut ecs_script_component_t),
        4 => {
            return flecs_script_type_with_component(
                t,
                node as *mut ecs_script_component_t,
            );
        }
        5 => return flecs_script_type_with(t, node as *mut ecs_script_with_t),
        6 => {
            if (*t).template_scope {
                flecs_script_eval_error_(
                    (*t).v,
                    node as *const ecs_script_node_t,
                    b"using in template is not allowed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            return flecs_script_type_using(t, node as *mut ecs_script_using_t);
        }
        7 => return flecs_script_type_module(t, node as *mut ecs_script_module_t),
        8 => return flecs_script_type_annot(t, node as *mut ecs_script_annot_t),
        9 => {
            return flecs_script_type_template(t, node as *mut ecs_script_template_node_t);
        }
        10 => {
            if !(*t).template_scope {
                flecs_script_eval_error_(
                    (*t).v,
                    node as *const ecs_script_node_t,
                    b"prop variables are only allowed in templates\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            return flecs_script_type_template_var(
                t,
                node as *mut ecs_script_var_node_t,
                false_0 != 0,
            );
        }
        11 => {
            if !(*t).template_scope {
                flecs_script_eval_error_(
                    (*t).v,
                    node as *const ecs_script_node_t,
                    b"mut variables are only allowed in templates\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            return flecs_script_type_template_var(
                t,
                node as *mut ecs_script_var_node_t,
                true_0 != 0,
            );
        }
        12 | 13 | 14 => {
            return flecs_script_type_const(t, node as *mut ecs_script_var_node_t);
        }
        15 => {
            return flecs_script_type_entity(
                t,
                node as *mut ecs_script_entity_t,
                allow_type,
            );
        }
        16 => {
            return flecs_script_type_pair_scope(t, node as *mut ecs_script_pair_scope_t);
        }
        17 => return flecs_script_type_if(t, node as *mut ecs_script_if_t),
        18 => return flecs_script_type_for(t, node as *mut ecs_script_for_t),
        19 => {
            if (*t).template_scope {
                flecs_script_eval_error_(
                    (*t).v,
                    node as *const ecs_script_node_t,
                    b"include is not allowed in template\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            return flecs_script_eval_include((*t).v, node as *mut ecs_script_include_t);
        }
        20 => {
            return flecs_script_type_function(t, node as *mut ecs_script_function_node_t);
        }
        21 => {
            return flecs_script_type_check_expr(
                t,
                &raw mut (*(node as *mut ecs_script_await_t)).expr,
                ::core::ptr::null_mut::<ecs_entity_t>(),
            );
        }
        22 => return flecs_script_type_try(t, node as *mut ecs_script_try_t),
        23 => {
            if (*t).for_depth == 0 {
                flecs_script_eval_error_(
                    (*t).v,
                    node as *const ecs_script_node_t,
                    b"continue is only allowed inside a loop\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            return 0 as ::core::ffi::c_int;
        }
        24 => return flecs_script_type_async(t, node as *mut ecs_script_async_t),
        25 => return flecs_script_type_while(t, node as *mut ecs_script_while_t),
        26 => return flecs_script_type_assign(t, node as *mut ecs_script_assign_t),
        _ => {}
    }
    ecs_abort_(
        7 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_type.c\0"
            as *const u8 as *const ::core::ffi::c_char,
        2592 as int32_t,
        b"corrupt AST node kind\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_type_scope(
    mut t: *mut ecs_script_type_visitor_t,
    mut scope: *mut ecs_script_scope_t,
    mut table: int32_t,
    mut push_vars: bool,
    mut allow_type: bool,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (*t).v;
    let mut old_table: int32_t = (*t).table;
    let mut old_depth: int32_t = (*v).base.depth;
    let mut old_skipped_vars: int32_t = ecs_vec_count(&raw mut (*t).skipped_vars);
    (*t).table = table;
    if push_vars {
        (*v).vars = flecs_script_vars_push(
            (*v).vars,
            &raw mut (*(*v).r).stack,
            (*(*v).r).allocator,
        );
    }
    ecs_vec_clear(&raw mut (*scope).components);
    ecs_vec_clear(&raw mut (*scope).set_components);
    if !((*v).base.depth < 64 as int32_t * 2 as int32_t + 4 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"v->base.depth < ECS_SCRIPT_VISIT_MAX_DEPTH\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2615 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*v).base.depth < 64 as int32_t * 2 as int32_t + 4 as int32_t {} else {
            __assert_fail(
                b"v->base.depth < (((64) * 2) + 4)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2615 as ::core::ffi::c_uint,
                b"int flecs_script_type_scope(ecs_script_type_visitor_t *, ecs_script_scope_t *, int32_t, _Bool, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let fresh0 = (*v).base.depth;
    (*v).base.depth = (*v).base.depth + 1;
    (*v).base.nodes[fresh0 as usize] = scope as *mut ecs_script_node_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
            &raw mut (*scope).stmts,
        ) as *mut *mut ecs_script_node_t;
        let mut node: *mut ecs_script_node_t = *stmts.offset(i as isize);
        (*v).base.prev = if i != 0 {
            *stmts.offset((i - 1 as int32_t) as isize)
        } else {
            ::core::ptr::null_mut::<ecs_script_node_t>()
        };
        (*v).base.next = if (i + 1 as int32_t) < count {
            *stmts.offset((i + 1 as int32_t) as isize)
        } else {
            ::core::ptr::null_mut::<ecs_script_node_t>()
        };
        if !((*v).base.depth < 64 as int32_t * 2 as int32_t + 4 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"v->base.depth < ECS_SCRIPT_VISIT_MAX_DEPTH\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2626 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*v).base.depth < 64 as int32_t * 2 as int32_t + 4 as int32_t {} else {
                __assert_fail(
                    b"v->base.depth < (((64) * 2) + 4)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/visit_type.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    2626 as ::core::ffi::c_uint,
                    b"int flecs_script_type_scope(ecs_script_type_visitor_t *, ecs_script_scope_t *, int32_t, _Bool, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh1 = (*v).base.depth;
        (*v).base.depth = (*v).base.depth + 1;
        (*v).base.nodes[fresh1 as usize] = node;
        (*node).skip = false_0 != 0;
        result = if flecs_script_type_node(t, node, allow_type)
            == -(1 as ::core::ffi::c_int)
        {
            -(1 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        };
        (*v).base.depth -= 1;
        if result != 0 {
            ecs_vec_clear(&raw mut (*scope).components);
            ecs_vec_clear(&raw mut (*scope).set_components);
            break;
        } else {
            if (*t).template_scope {
                let mut id: *mut ecs_script_id_t = ::core::ptr::null_mut::<
                    ecs_script_id_t,
                >();
                let mut w_expr: bool = false_0 != 0;
                if (*node).kind as ::core::ffi::c_uint
                    == EcsAstComponent as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let mut component: *mut ecs_script_component_t = node
                        as *mut ecs_script_component_t;
                    id = &raw mut (*component).id;
                    w_expr = !(*component).expr.is_null();
                } else if (*node).kind as ::core::ffi::c_uint
                    == EcsAstTag as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    id = &raw mut (*(node as *mut ecs_script_tag_t)).id;
                }
                if !id.is_null() && (*id).eval != 0 && (*id).interface == 0
                    && !(*id).dynamic
                {
                    *(ecs_vec_append(
                        &raw mut (*(*v).base.script).allocator,
                        &raw mut (*scope).components,
                        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
                    ) as *mut ecs_id_t)
                        .offset(0 as ::core::ffi::c_int as isize) = (*id).eval;
                    if w_expr {
                        *(ecs_vec_append(
                            &raw mut (*(*v).base.script).allocator,
                            &raw mut (*scope).set_components,
                            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
                        ) as *mut ecs_id_t)
                            .offset(0 as ::core::ffi::c_int as isize) = (*id).eval;
                    }
                }
            }
            i += 1;
        }
    }
    (*v).base.depth = old_depth;
    if push_vars {
        (*v).vars = ecs_script_vars_pop((*v).vars);
    }
    ecs_vec_set_count(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).skipped_vars,
        ::core::mem::size_of::<*const ::core::ffi::c_char>() as ecs_size_t,
        old_skipped_vars,
    );
    (*t).table = old_table;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_visit_type_entity_expr(
    mut script: *mut ecs_script_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut v: *mut ecs_script_eval_visitor_t,
    mut entity: *mut ecs_script_entity_t,
) -> ::core::ffi::c_int {
    if !v.is_null() && !(*v).type_visitor.is_null() {
        let mut t: *mut ecs_script_type_visitor_t = (*v).type_visitor
            as *mut ecs_script_type_visitor_t;
        let mut old_function_scope: bool = (*t).function_scope;
        (*t).function_scope = false_0 != 0;
        let mut result: ::core::ffi::c_int = flecs_script_type_entity(
            t,
            entity,
            false_0 != 0,
        );
        if old_function_scope {
            (*entity).symbol = -(1 as ::core::ffi::c_int) as int32_t;
        }
        (*t).function_scope = old_function_scope;
        return result;
    }
    let mut eval_desc: ecs_script_eval_desc_t = ecs_script_eval_desc_t {
        runtime: if !desc.is_null() {
            (*desc).runtime
        } else {
            ::core::ptr::null_mut::<ecs_script_runtime_t>()
        },
        skip_unknown: false,
        ir: false,
    };
    ecs_vec_clear(&raw mut (*(script as *mut ecs_script_impl_t)).unresolved_refs);
    ecs_vec_clear(
        &raw mut (*(script as *mut ecs_script_impl_t)).unresolved_component_refs,
    );
    let mut visitor: ecs_script_eval_visitor_t = ecs_script_eval_visitor_t {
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
    flecs_script_eval_visit_init(
        script as *mut ecs_script_impl_t,
        &raw mut visitor,
        &raw mut eval_desc,
    );
    if !desc.is_null() && !(*desc).vars.is_null() {
        flecs_script_eval_push_vars(&raw mut visitor, (*desc).vars);
    }
    let mut t_0: ecs_script_type_visitor_t = ecs_script_type_visitor_t {
        v: &raw mut visitor,
        tables: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        entities: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        skipped_vars: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        interface_vars: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        names: ecs_hashmap_t {
            hash: None,
            compare: None,
            key_size: 0,
            value_size: 0,
            value_offset: 0,
            bucket_size: 0,
            impl_0: ecs_map_t {
                buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
                bucket_count: 0,
                count_bucket_shift: [0; 4],
                allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
                change_count: 0,
                last_iterated: 0,
            },
        },
        table: 0 as int32_t,
        control_depth: 0,
        for_depth: 0,
        skip_count: 0,
        annot_start: 0,
        template_scope: false,
        function_scope: false,
        async_scope: false,
        reopened: ::core::ptr::null_mut::<ecs_script_entity_t>(),
        for_static: false,
        for_entity: false,
    };
    flecs_script_type_init(&raw mut t_0);
    visitor.type_visitor = &raw mut t_0 as *mut ::core::ffi::c_void;
    let mut result_0: ::core::ffi::c_int = flecs_script_type_entity(
        &raw mut t_0,
        entity,
        false_0 != 0,
    );
    if flecs_script_type_report_unresolved(&raw mut visitor) != 0 {
        result_0 = -(1 as ::core::ffi::c_int);
    }
    visitor.type_visitor = NULL;
    flecs_script_type_fini(&raw mut t_0);
    if !desc.is_null() && !(*desc).vars.is_null() {
        flecs_script_eval_pop_vars(&raw mut visitor);
    }
    flecs_script_eval_visit_fini(&raw mut visitor, &raw mut eval_desc);
    return result_0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_visit_type(
    mut v: *mut ecs_script_eval_visitor_t,
    mut scope: *mut ecs_script_scope_t,
) -> ::core::ffi::c_int {
    ecs_vec_clear(&raw mut (*(*v).base.script).unresolved_refs);
    ecs_vec_clear(&raw mut (*(*v).base.script).unresolved_component_refs);
    let mut outer_parent: ecs_entity_t = (*v).parent;
    let mut outer_module: ecs_entity_t = (*v).module;
    let mut outer_using: ecs_vec_t = (*(*v).r).using;
    let mut outer_annot: ecs_vec_t = (*(*v).r).annot;
    (*(*v).r).using = ecs_vec_copy(
        (*(*v).r).allocator as *mut ecs_allocator_t,
        &raw mut outer_using,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    (*(*v).r).annot = ecs_vec_copy(
        (*(*v).r).allocator as *mut ecs_allocator_t,
        &raw mut outer_annot,
        ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
    );
    let mut t: ecs_script_type_visitor_t = ecs_script_type_visitor_t {
        v: v,
        tables: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        entities: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        skipped_vars: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        interface_vars: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        names: ecs_hashmap_t {
            hash: None,
            compare: None,
            key_size: 0,
            value_size: 0,
            value_offset: 0,
            bucket_size: 0,
            impl_0: ecs_map_t {
                buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
                bucket_count: 0,
                count_bucket_shift: [0; 4],
                allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
                change_count: 0,
                last_iterated: 0,
            },
        },
        table: 0 as int32_t,
        control_depth: 0,
        for_depth: 0,
        skip_count: 0,
        annot_start: 0,
        template_scope: false,
        function_scope: false,
        async_scope: false,
        reopened: ::core::ptr::null_mut::<ecs_script_entity_t>(),
        for_static: false,
        for_entity: false,
    };
    flecs_script_type_init(&raw mut t);
    (*v).type_visitor = &raw mut t as *mut ::core::ffi::c_void;
    let mut result: ::core::ffi::c_int = flecs_script_type_scope(
        &raw mut t,
        scope,
        0 as int32_t,
        true_0 != 0,
        true_0 != 0,
    );
    (*v).type_visitor = NULL;
    if flecs_script_type_report_unresolved(v) != 0 {
        result = -(1 as ::core::ffi::c_int);
    }
    flecs_script_type_fini(&raw mut t);
    ecs_vec_fini(
        (*(*v).r).allocator as *mut ecs_allocator_t,
        &raw mut (*(*v).r).using,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        (*(*v).r).allocator as *mut ecs_allocator_t,
        &raw mut (*(*v).r).annot,
        ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
    );
    (*(*v).r).using = outer_using;
    (*(*v).r).annot = outer_annot;
    (*v).parent = outer_parent;
    (*v).module = outer_module;
    return result;
}

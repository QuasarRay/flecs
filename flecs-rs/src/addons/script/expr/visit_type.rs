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
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn abort() -> !;
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_remove_ordered(v: *mut ecs_vec_t, size: ecs_size_t, index: int32_t);
    fn ecs_vec_remove_last(vec: *mut ecs_vec_t);
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bcalloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    fn flecs_strdup(
        a: *mut ecs_allocator_t,
        str: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn flecs_strfree(a: *mut ecs_allocator_t, str: *mut ::core::ffi::c_char);
    static mut ecs_os_api: ecs_os_api_t;
    static EcsAny: ecs_entity_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_owns_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_lookup(
        world: *const ecs_world_t,
        path: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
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
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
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
    fn ecs_log_set_level(level: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static mut FLECS_IDEcsScriptID_: ecs_entity_t;
    static mut FLECS_IDEcsScriptFunctionID_: ecs_entity_t;
    static mut FLECS_IDEcsScriptMethodID_: ecs_entity_t;
    static mut EcsScriptVectorType: ecs_entity_t;
    static mut FLECS_IDecs_script_template_ref_tID_: ecs_entity_t;
    fn ecs_script_vars_lookup(
        vars: *const ecs_script_vars_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_var_t;
    fn ecs_script_vars_from_sp(
        vars: *const ecs_script_vars_t,
        sp: int32_t,
    ) -> *mut ecs_script_var_t;
    static FLECS_IDEcsTypeID_: ecs_entity_t;
    static FLECS_IDEcsPrimitiveID_: ecs_entity_t;
    static FLECS_IDEcsEnumID_: ecs_entity_t;
    static FLECS_IDEcsBitmaskID_: ecs_entity_t;
    static FLECS_IDEcsStructID_: ecs_entity_t;
    static FLECS_IDEcsArrayID_: ecs_entity_t;
    static FLECS_IDEcsVectorID_: ecs_entity_t;
    static FLECS_IDEcsMapID_: ecs_entity_t;
    static FLECS_IDEcsOpaqueID_: ecs_entity_t;
    static FLECS_IDecs_bool_tID_: ecs_entity_t;
    static FLECS_IDecs_char_tID_: ecs_entity_t;
    static FLECS_IDecs_u8_tID_: ecs_entity_t;
    static FLECS_IDecs_u16_tID_: ecs_entity_t;
    static FLECS_IDecs_u32_tID_: ecs_entity_t;
    static FLECS_IDecs_u64_tID_: ecs_entity_t;
    static FLECS_IDecs_uptr_tID_: ecs_entity_t;
    static FLECS_IDecs_i8_tID_: ecs_entity_t;
    static FLECS_IDecs_i16_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_i64_tID_: ecs_entity_t;
    static FLECS_IDecs_iptr_tID_: ecs_entity_t;
    static FLECS_IDecs_f32_tID_: ecs_entity_t;
    static FLECS_IDecs_f64_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    static FLECS_IDecs_id_tID_: ecs_entity_t;
    static FLECS_IDecs_value_tID_: ecs_entity_t;
    fn ecs_meta_cursor(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ecs_meta_cursor_t;
    fn ecs_meta_get_ptr(cursor: *mut ecs_meta_cursor_t) -> *mut ::core::ffi::c_void;
    fn ecs_meta_next(cursor: *mut ecs_meta_cursor_t) -> ::core::ffi::c_int;
    fn ecs_meta_dotmember(
        cursor: *mut ecs_meta_cursor_t,
        name: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ecs_meta_push(cursor: *mut ecs_meta_cursor_t) -> ::core::ffi::c_int;
    fn ecs_meta_pop(cursor: *mut ecs_meta_cursor_t) -> ::core::ffi::c_int;
    fn ecs_meta_is_collection(cursor: *const ecs_meta_cursor_t) -> bool;
    fn ecs_meta_is_map(cursor: *const ecs_meta_cursor_t) -> bool;
    fn ecs_meta_get_type(cursor: *const ecs_meta_cursor_t) -> ecs_entity_t;
    fn ecs_meta_get_member(
        cursor: *const ecs_meta_cursor_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_meta_set_string(
        cursor: *mut ecs_meta_cursor_t,
        value: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ecs_meta_set_entity(
        cursor: *mut ecs_meta_cursor_t,
        value: ecs_entity_t,
    ) -> ::core::ffi::c_int;
    fn ecs_meta_ptr_to_float(
        type_kind: ecs_primitive_kind_t,
        ptr: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_double;
    fn ecs_ptr_new_w_type_info(
        world: *mut ecs_world_t,
        ti: *const ecs_type_info_t,
    ) -> *mut ::core::ffi::c_void;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn flecs_type_info_claim(ti: *const ecs_type_info_t);
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_1(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_struct_is_derived_from(
        world: *const ecs_world_t,
        derived: ecs_entity_t,
        base: ecs_entity_t,
    ) -> bool;
    fn flecs_token_str(kind: ecs_token_kind_t) -> *const ::core::ffi::c_char;
    fn flecs_tokenizer_identifier(
        parser: *mut ecs_parser_t,
        pos: *const ::core::ffi::c_char,
        out: *mut ecs_token_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_script_skip_unknown_warn(
        script: *mut ecs_script_t,
        name: *const ::core::ffi::c_char,
        msg: *const ::core::ffi::c_char,
    );
    fn flecs_expr_value_from(
        script: *mut ecs_script_t,
        node: *mut ecs_expr_node_t,
        type_0: ecs_entity_t,
    ) -> *mut ecs_expr_value_node_t;
    fn flecs_expr_variable_from(
        script: *mut ecs_script_t,
        node: *mut ecs_expr_node_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_expr_variable_t;
    fn flecs_expr_member_from(
        script: *mut ecs_script_t,
        node: *mut ecs_expr_node_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_expr_member_t;
    fn flecs_expr_swizzle_from(
        script: *mut ecs_script_t,
        node: *mut ecs_expr_node_t,
        left: *mut ecs_expr_node_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_expr_swizzle_t;
    fn flecs_expr_explicit_cast_allowed(
        world: *mut ecs_world_t,
        from: ecs_entity_t,
        to: ecs_entity_t,
    ) -> bool;
    fn flecs_expr_cast(
        script: *mut ecs_script_t,
        node: *mut ecs_expr_node_t,
        type_0: ecs_entity_t,
    ) -> *mut ecs_expr_cast_t;
    fn flecs_expr_visit_error_(
        script: *const ecs_script_t,
        node: *const ::core::ffi::c_void,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_expr_visit_free(script: *mut ecs_script_t, node: *mut ecs_expr_node_t);
    fn flecs_script_parse_expr(
        parser: *mut ecs_parser_t,
        pos: *const ::core::ffi::c_char,
        left_oper: ecs_token_kind_t,
        out: *mut *mut ecs_expr_node_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_expr_format_parse(
        parser: *mut ecs_parser_t,
        pos: *const ::core::ffi::c_char,
        format: *mut ecs_expr_format_t,
        desc: *const ecs_expr_eval_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_string_escape(str: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_value_is_0(value: *const ecs_value_t) -> bool;
    fn flecs_expr_expand_swizzle_get(
        node: *mut ecs_expr_node_t,
    ) -> *mut ecs_expr_swizzle_t;
    fn flecs_script_symbol_lookup(
        script: *const ecs_script_t,
        desc: *const ecs_expr_eval_desc_t,
        from: ecs_entity_t,
        name: *const ::core::ffi::c_char,
        lookup_kind: ecs_flags32_t,
        symbol: *mut flecs_script_symbol_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_id_lookup(
        script: *const ecs_script_t,
        desc: *const ecs_expr_eval_desc_t,
        first_name: *const ::core::ffi::c_char,
        second_name: *const ::core::ffi::c_char,
        lookup_kind: ecs_flags32_t,
        first_out: *mut ecs_entity_t,
        id_out: *mut ecs_id_t,
        unresolved: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn flecs_script_visit_type_entity_expr(
        script: *mut ecs_script_t,
        desc: *const ecs_expr_eval_desc_t,
        v: *mut ecs_script_eval_visitor_t,
        entity: *mut ecs_script_entity_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_type_is_skipped_var(
        t: *mut ecs_script_type_visitor_t,
        name: *const ::core::ffi::c_char,
    ) -> bool;
    fn flecs_script_template_parent_member(
        world: *mut ecs_world_t,
        template: *const ecs_script_template_t,
        name: *const ::core::ffi::c_char,
        component: *mut ecs_entity_t,
    ) -> *const ecs_member_t;
    fn flecs_script_template_member_interface(
        template: *const ecs_script_template_t,
        sp: int32_t,
    ) -> ecs_entity_t;
    fn flecs_script_template_prop_interface(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        member: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn flecs_script_template_interface_error(
        world: *const ecs_world_t,
        value: ecs_entity_t,
        interface: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_script_pos_to_line_col(
        code: *const ::core::ffi::c_char,
        pos: *const ::core::ffi::c_char,
        line: *mut int32_t,
        column: *mut int32_t,
    );
    fn flecs_script_unresolved_ref_add(
        impl_0: *mut ecs_script_impl_t,
        pos: *const ::core::ffi::c_char,
        name: *const ::core::ffi::c_char,
        kind: flecs_script_unresolved_kind_t,
    );
    fn flecs_script_function_required_params(f: *const ecs_script_function_t) -> int32_t;
    fn flecs_script_global_var_get(
        world: *const ecs_world_t,
        var: ecs_entity_t,
        component: *mut ecs_id_t,
    ) -> ecs_value_t;
    fn flecs_script_array_type(
        world: *mut ecs_world_t,
        elem_type: ecs_entity_t,
        count: int32_t,
    ) -> ecs_entity_t;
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
pub type intptr_t = isize;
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
pub type ecs_oper_kind_t = ::core::ffi::c_uint;
pub const EcsNotFrom: ecs_oper_kind_t = 6;
pub const EcsOrFrom: ecs_oper_kind_t = 5;
pub const EcsAndFrom: ecs_oper_kind_t = 4;
pub const EcsOptional: ecs_oper_kind_t = 3;
pub const EcsNot: ecs_oper_kind_t = 2;
pub const EcsOr: ecs_oper_kind_t = 1;
pub const EcsAnd: ecs_oper_kind_t = 0;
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
pub type EcsScriptMethod = ecs_script_function_t;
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
pub type ecs_bool_t = bool;
pub type ecs_char_t = ::core::ffi::c_char;
pub type ecs_u8_t = uint8_t;
pub type ecs_u16_t = uint16_t;
pub type ecs_u32_t = uint32_t;
pub type ecs_u64_t = uint64_t;
pub type ecs_uptr_t = uintptr_t;
pub type ecs_i8_t = int8_t;
pub type ecs_i16_t = int16_t;
pub type ecs_i32_t = int32_t;
pub type ecs_i64_t = int64_t;
pub type ecs_iptr_t = intptr_t;
pub type ecs_f32_t = ::core::ffi::c_float;
pub type ecs_f64_t = ::core::ffi::c_double;
pub type ecs_string_t = *mut ::core::ffi::c_char;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsEnum {
    pub underlying_type: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsBitmask {
    pub dummy_: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsArray {
    pub type_0: ecs_entity_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsVector {
    pub type_0: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMap {
    pub key_type: ecs_entity_t,
    pub type_0: ecs_entity_t,
}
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
pub type C2RustUnnamed_7 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_7 = 8;
pub const _ISpunct: C2RustUnnamed_7 = 4;
pub const _IScntrl: C2RustUnnamed_7 = 2;
pub const _ISblank: C2RustUnnamed_7 = 1;
pub const _ISgraph: C2RustUnnamed_7 = 32768;
pub const _ISprint: C2RustUnnamed_7 = 16384;
pub const _ISspace: C2RustUnnamed_7 = 8192;
pub const _ISxdigit: C2RustUnnamed_7 = 4096;
pub const _ISdigit: C2RustUnnamed_7 = 2048;
pub const _ISalpha: C2RustUnnamed_7 = 1024;
pub const _ISlower: C2RustUnnamed_7 = 512;
pub const _ISupper: C2RustUnnamed_7 = 256;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_parser_t {
    pub name: *const ::core::ffi::c_char,
    pub code: *const ::core::ffi::c_char,
    pub pos: *const ::core::ffi::c_char,
    pub fixed_pos: *const ::core::ffi::c_char,
    pub stmt_pos: *const ::core::ffi::c_char,
    pub token_ends: [*const ::core::ffi::c_char; 8],
    pub token_ends_i: int32_t,
    pub expr_pos: *const ::core::ffi::c_char,
    pub expr_end: *const ::core::ffi::c_char,
    pub token_cur: *mut ::core::ffi::c_char,
    pub token_end: *mut ::core::ffi::c_char,
    pub token_keep: *mut ::core::ffi::c_char,
    pub significant_newline: bool,
    pub merge_variable_members: bool,
    pub async_scope: bool,
    pub scope_depth: int16_t,
    pub expr_depth: int16_t,
    pub elem_depth: int16_t,
    pub world: *mut ecs_world_t,
    pub script: *mut ecs_script_impl_t,
    pub scope: *mut ecs_script_scope_t,
    pub term: *mut ecs_term_t,
    pub extra_oper: ecs_oper_kind_t,
    pub extra_args: *mut ecs_term_ref_t,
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
pub struct ecs_token_t {
    pub value: *const ::core::ffi::c_char,
    pub kind: ecs_token_kind_t,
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
pub struct ecs_script_unresolved_component_ref_t {
    pub entity: ecs_entity_t,
    pub component: ecs_id_t,
    pub is_has: bool,
    pub line: int32_t,
    pub column: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_function_calldata_t {
    pub function: ecs_entity_t,
    pub is: C2RustUnnamed_8,
    pub vector_elem_count: int32_t,
    pub async_callback: ecs_async_function_callback_t,
    pub async_cancel: ecs_async_function_cancel_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
    pub callback: ecs_function_callback_t,
    pub vector_callback: ecs_vector_function_callback_t,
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
pub struct ecs_expr_fragment_t {
    pub text: *mut ::core::ffi::c_char,
    pub expr: *mut ecs_expr_node_t,
    pub format: ecs_expr_format_t,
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
pub struct ecs_expr_member_t {
    pub node: ecs_expr_node_t,
    pub left: *mut ecs_expr_node_t,
    pub member_name: *const ::core::ffi::c_char,
    pub offset: uintptr_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_new_t {
    pub node: ecs_expr_node_t,
    pub entity: *mut ecs_script_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_expr_type_info_t {
    pub kind: ecs_primitive_kind_t,
    pub size: ecs_size_t,
    pub expressiveness: int8_t,
    pub storage: int8_t,
    pub integer: bool,
    pub signed_integer: bool,
    pub floating_point: bool,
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
pub const INT8_MIN: ::core::ffi::c_int = -(128 as ::core::ffi::c_int);
pub const INT16_MIN: ::core::ffi::c_int = -(32767 as ::core::ffi::c_int)
    - 1 as ::core::ffi::c_int;
pub const INT32_MIN: ::core::ffi::c_int = -(2147483647 as ::core::ffi::c_int)
    - 1 as ::core::ffi::c_int;
pub const INT8_MAX: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const INT16_MAX: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
pub const INT32_MAX: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const UINT8_MAX: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const UINT16_MAX: ::core::ffi::c_int = 65535 as ::core::ffi::c_int;
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint16_t__: ::core::ffi::c_int = false_0;
pub const FLECS_EXPR_SWIZZLE_MAX: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
unsafe extern "C" fn flecs_expr_visit_type_priv(
    mut script: *mut ecs_script_t,
    mut node_ptr: *mut *mut ecs_expr_node_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    return flecs_expr_visit_type_ex(script, node_ptr, cur, desc, false_0 != 0);
}
unsafe extern "C" fn flecs_expr_visit_type_cursor(
    mut world: *const ecs_world_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut type_0: ecs_entity_t,
) {
    *cur = ecs_meta_cursor(world, type_0, NULL);
}
unsafe extern "C" fn flecs_expr_cast_to(
    mut script: *mut ecs_script_t,
    mut node_ptr: *mut *mut ecs_expr_node_t,
    mut type_0: ecs_entity_t,
) -> ::core::ffi::c_int {
    if (**node_ptr).type_0 == type_0 {
        return 0 as ::core::ffi::c_int;
    }
    let mut cast: *mut ecs_expr_cast_t = flecs_expr_cast(script, *node_ptr, type_0);
    if cast.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    *node_ptr = cast as *mut ecs_expr_node_t;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_unresolved_ref(
    mut script: *mut ecs_script_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut node: *mut ecs_expr_node_t,
    mut name: *const ::core::ffi::c_char,
    mut kind: flecs_script_unresolved_kind_t,
) -> bool {
    let mut v: *mut ecs_script_eval_visitor_t = (*desc).script_visitor
        as *mut ecs_script_eval_visitor_t;
    if v.is_null() || (*v).type_visitor.is_null() {
        return false_0 != 0;
    }
    flecs_script_unresolved_ref_add(
        script as *mut ecs_script_impl_t,
        (*node).pos,
        name,
        kind,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_expr_unresolved_component_ref(
    mut script: *mut ecs_script_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut node: *mut ecs_expr_node_t,
    mut left: *mut ecs_expr_node_t,
    mut component: ecs_id_t,
    mut is_has: bool,
) {
    let mut v: *mut ecs_script_eval_visitor_t = (*desc).script_visitor
        as *mut ecs_script_eval_visitor_t;
    if v.is_null() || (*v).type_visitor.is_null() {
        return;
    }
    if (*left).kind as ::core::ffi::c_uint
        == EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        left = (*(left as *mut ecs_expr_identifier_t)).expr;
    }
    if left.is_null()
        || (*left).kind as ::core::ffi::c_uint
            != EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*left).type_0 != FLECS_IDecs_entity_tID_
    {
        return;
    }
    let mut src: ecs_entity_t = (*(left as *mut ecs_expr_value_node_t)).storage.entity;
    if src != 0 && !ecs_has_id((*script).world, src, component) {
        let mut impl_0: *mut ecs_script_impl_t = script as *mut ecs_script_impl_t;
        let mut ref_0: *mut ecs_script_unresolved_component_ref_t = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).unresolved_component_refs,
            ::core::mem::size_of::<ecs_script_unresolved_component_ref_t>() as ecs_size_t,
        ) as *mut ecs_script_unresolved_component_ref_t;
        (*ref_0).entity = src;
        (*ref_0).component = component;
        (*ref_0).is_has = is_has;
        flecs_script_pos_to_line_col(
            (*impl_0).pub_0.code,
            (*node).pos,
            &raw mut (*ref_0).line,
            &raw mut (*ref_0).column,
        );
    }
}
unsafe extern "C" fn flecs_expr_skip_unknown_unresolved_ref(
    mut script: *mut ecs_script_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut node: *mut ecs_expr_node_t,
    mut name: *const ::core::ffi::c_char,
    mut kind: flecs_script_unresolved_kind_t,
) -> bool {
    if !(*(script as *mut ecs_script_impl_t)).skip_unknown {
        return false_0 != 0;
    }
    return flecs_expr_unresolved_ref(script, desc, node, name, kind);
}
unsafe extern "C" fn flecs_expr_is_skipped_var(
    mut script: *mut ecs_script_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    if !(*(script as *mut ecs_script_impl_t)).skip_unknown {
        return false_0 != 0;
    }
    let mut v: *mut ecs_script_eval_visitor_t = (*desc).script_visitor
        as *mut ecs_script_eval_visitor_t;
    if v.is_null() || (*v).type_visitor.is_null() {
        return false_0 != 0;
    }
    return flecs_script_type_is_skipped_var(
        (*v).type_visitor as *mut ecs_script_type_visitor_t,
        name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_type_info(
    mut type_0: ecs_entity_t,
) -> *const flecs_expr_type_info_t {
    if type_0 == FLECS_IDecs_bool_tID_ {
        static mut info: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsBool,
            size: ::core::mem::size_of::<ecs_bool_t>() as ecs_size_t,
            expressiveness: 1 as int8_t,
            storage: 1 as int8_t,
            integer: 0 as ::core::ffi::c_int != 0,
            signed_integer: 1 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info;
    }
    if type_0 == FLECS_IDecs_char_tID_ {
        static mut info_0: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsChar,
            size: ::core::mem::size_of::<ecs_char_t>() as ecs_size_t,
            expressiveness: 2 as int8_t,
            storage: 1 as int8_t,
            integer: 0 as ::core::ffi::c_int != 0,
            signed_integer: 1 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_0;
    }
    if type_0 == FLECS_IDecs_u8_tID_ {
        static mut info_1: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsU8,
            size: ::core::mem::size_of::<ecs_u8_t>() as ecs_size_t,
            expressiveness: 2 as int8_t,
            storage: 2 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_1;
    }
    if type_0 == FLECS_IDecs_u16_tID_ {
        static mut info_2: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsU16,
            size: ::core::mem::size_of::<ecs_u16_t>() as ecs_size_t,
            expressiveness: 3 as int8_t,
            storage: 3 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_2;
    }
    if type_0 == FLECS_IDecs_u32_tID_ {
        static mut info_3: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsU32,
            size: ::core::mem::size_of::<ecs_u32_t>() as ecs_size_t,
            expressiveness: 4 as int8_t,
            storage: 4 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_3;
    }
    if type_0 == FLECS_IDecs_uptr_tID_ {
        static mut info_4: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsUPtr,
            size: ::core::mem::size_of::<ecs_uptr_t>() as ecs_size_t,
            expressiveness: 5 as int8_t,
            storage: 6 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_4;
    }
    if type_0 == FLECS_IDecs_u64_tID_ {
        static mut info_5: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsU64,
            size: ::core::mem::size_of::<ecs_u64_t>() as ecs_size_t,
            expressiveness: 6 as int8_t,
            storage: 7 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_5;
    }
    if type_0 == FLECS_IDecs_i8_tID_ {
        static mut info_6: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsI8,
            size: ::core::mem::size_of::<ecs_i8_t>() as ecs_size_t,
            expressiveness: 7 as int8_t,
            storage: 1 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 1 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_6;
    }
    if type_0 == FLECS_IDecs_i16_tID_ {
        static mut info_7: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsI16,
            size: ::core::mem::size_of::<ecs_i16_t>() as ecs_size_t,
            expressiveness: 8 as int8_t,
            storage: 2 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 1 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_7;
    }
    if type_0 == FLECS_IDecs_i32_tID_ {
        static mut info_8: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsI32,
            size: ::core::mem::size_of::<ecs_i32_t>() as ecs_size_t,
            expressiveness: 9 as int8_t,
            storage: 3 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 1 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_8;
    }
    if type_0 == FLECS_IDecs_iptr_tID_ {
        static mut info_9: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsIPtr,
            size: ::core::mem::size_of::<ecs_iptr_t>() as ecs_size_t,
            expressiveness: 10 as int8_t,
            storage: 5 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 1 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_9;
    }
    if type_0 == FLECS_IDecs_i64_tID_ {
        static mut info_10: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsI64,
            size: ::core::mem::size_of::<ecs_i64_t>() as ecs_size_t,
            expressiveness: 11 as int8_t,
            storage: 6 as int8_t,
            integer: 1 as ::core::ffi::c_int != 0,
            signed_integer: 1 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_10;
    }
    if type_0 == FLECS_IDecs_f32_tID_ {
        static mut info_11: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsF32,
            size: ::core::mem::size_of::<ecs_f32_t>() as ecs_size_t,
            expressiveness: 12 as int8_t,
            storage: 3 as int8_t,
            integer: 0 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 1 as ::core::ffi::c_int != 0,
        };
        return &raw const info_11;
    }
    if type_0 == FLECS_IDecs_f64_tID_ {
        static mut info_12: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsF64,
            size: ::core::mem::size_of::<ecs_f64_t>() as ecs_size_t,
            expressiveness: 13 as int8_t,
            storage: 4 as int8_t,
            integer: 0 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 1 as ::core::ffi::c_int != 0,
        };
        return &raw const info_12;
    }
    if type_0 == FLECS_IDecs_string_tID_ {
        static mut info_13: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsString,
            size: ::core::mem::size_of::<ecs_string_t>() as ecs_size_t,
            expressiveness: -(1 as ::core::ffi::c_int) as int8_t,
            storage: -(1 as ::core::ffi::c_int) as int8_t,
            integer: 0 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_13;
    }
    if type_0 == FLECS_IDecs_entity_tID_ {
        static mut info_14: flecs_expr_type_info_t = flecs_expr_type_info_t {
            kind: EcsEntity,
            size: ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
            expressiveness: -(1 as ::core::ffi::c_int) as int8_t,
            storage: -(1 as ::core::ffi::c_int) as int8_t,
            integer: 0 as ::core::ffi::c_int != 0,
            signed_integer: 0 as ::core::ffi::c_int != 0,
            floating_point: 0 as ::core::ffi::c_int != 0,
        };
        return &raw const info_14;
    }
    static mut unknown: flecs_expr_type_info_t = flecs_expr_type_info_t {
        kind: 0 as ecs_primitive_kind_t,
        size: 0,
        expressiveness: -(1 as ::core::ffi::c_int) as int8_t,
        storage: -(1 as ::core::ffi::c_int) as int8_t,
        integer: false,
        signed_integer: false,
        floating_point: false,
    };
    return &raw const unknown;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_is_type_integer(mut type_0: ecs_entity_t) -> bool {
    return (*flecs_expr_type_info(type_0)).integer;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_is_type_number(mut type_0: ecs_entity_t) -> bool {
    let mut info: *const flecs_expr_type_info_t = flecs_expr_type_info(type_0);
    return (*info).integer as ::core::ffi::c_int != 0
        || (*info).floating_point as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_is_type_signed_integer(
    mut type_0: ecs_entity_t,
) -> bool {
    return (*flecs_expr_type_info(type_0)).signed_integer;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_is_type_unsigned_integer(
    mut type_0: ecs_entity_t,
) -> bool {
    let mut info: *const flecs_expr_type_info_t = flecs_expr_type_info(type_0);
    return (*info).integer as ::core::ffi::c_int != 0 && !(*info).signed_integer;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_is_type_float(mut type_0: ecs_entity_t) -> bool {
    return (*flecs_expr_type_info(type_0)).floating_point;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_is_type_string(mut type_0: ecs_entity_t) -> bool {
    return type_0 == FLECS_IDecs_string_tID_;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_storage_size(
    mut type_0: ecs_entity_t,
) -> ecs_size_t {
    return (*flecs_expr_type_info(type_0)).size;
}
unsafe extern "C" fn flecs_expr_implicit_cast_allowed(
    mut from: ecs_entity_t,
    mut to: ecs_entity_t,
) -> bool {
    let mut from_info: *const flecs_expr_type_info_t = flecs_expr_type_info(from);
    let mut to_info: *const flecs_expr_type_info_t = flecs_expr_type_info(to);
    if (*from_info).expressiveness as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)
        || (*to_info).expressiveness as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)
    {
        return false_0 != 0;
    }
    return (*to_info).expressiveness as ::core::ffi::c_int
        >= (*from_info).expressiveness as ::core::ffi::c_int
        && (*to_info).storage as ::core::ffi::c_int
            >= (*from_info).storage as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_cast_to_lvalue(
    mut lvalue: ecs_entity_t,
    mut operand: ecs_entity_t,
) -> ecs_entity_t {
    if flecs_expr_implicit_cast_allowed(operand, lvalue) {
        return lvalue;
    }
    return operand;
}
unsafe extern "C" fn flecs_expr_narrow_type(
    mut lvalue: ecs_entity_t,
    mut node: *mut ecs_expr_node_t,
) -> ecs_entity_t {
    if (*node).kind as ::core::ffi::c_uint
        != EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return (*node).type_0;
    }
    let mut info: *const flecs_expr_type_info_t = flecs_expr_type_info((*node).type_0);
    if !(*info).integer && !(*info).floating_point {
        return (*node).type_0;
    }
    if (*info).floating_point as ::core::ffi::c_int != 0
        || (*info).kind as ::core::ffi::c_uint
            == EcsIPtr as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*info).kind as ::core::ffi::c_uint
            == EcsUPtr as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return if lvalue == FLECS_IDecs_f32_tID_ { lvalue } else { (*node).type_0 };
    }
    let mut value: ::core::ffi::c_double = ecs_meta_ptr_to_float(
        (*info).kind,
        (*(node as *mut ecs_expr_value_node_t)).ptr,
    );
    if (*info).signed_integer {
        if value >= INT8_MIN as ::core::ffi::c_double
            && value <= INT8_MAX as ::core::ffi::c_double
        {
            return FLECS_IDecs_i8_tID_
        } else if value >= INT16_MIN as ::core::ffi::c_double
            && value <= INT16_MAX as ::core::ffi::c_double
        {
            return FLECS_IDecs_i16_tID_
        } else if value >= INT32_MIN as ::core::ffi::c_double
            && value <= INT32_MAX as ::core::ffi::c_double
        {
            return FLECS_IDecs_i32_tID_
        }
        return FLECS_IDecs_i64_tID_;
    }
    if value <= UINT8_MAX as ::core::ffi::c_double {
        return FLECS_IDecs_u8_tID_
    } else if value <= UINT16_MAX as ::core::ffi::c_double {
        return FLECS_IDecs_u16_tID_
    } else if value <= UINT32_MAX as ::core::ffi::c_double {
        return FLECS_IDecs_u32_tID_
    }
    return FLECS_IDecs_u64_tID_;
}
unsafe extern "C" fn flecs_expr_oper_is_arithmetic(mut op: ecs_token_kind_t) -> bool {
    match op as ::core::ffi::c_uint {
        43 | 45 | 42 | 47 | 37 | 136 | 137 | 38 | 124 => return true_0 != 0,
        _ => return false_0 != 0,
    };
}
unsafe extern "C" fn flecs_expr_oper_valid_for_type(
    mut world: *mut ecs_world_t,
    mut type_0: ecs_entity_t,
    mut op: ecs_token_kind_t,
) -> bool {
    match op as ::core::ffi::c_uint {
        43 | 45 | 42 | 47 | 37 => return flecs_expr_is_type_number(type_0),
        38 | 124 => {
            if !(ecs_get_id(world, type_0, FLECS_IDEcsBitmaskID_ as ecs_id_t)
                as *const EcsBitmask)
                .is_null()
            {
                return true_0 != 0;
            }
        }
        136 | 137 => {}
        128 | 129 | 132 | 133 | 62 | 130 | 60 | 131 => {
            return flecs_expr_is_type_number(type_0) as ::core::ffi::c_int != 0
                || type_0 == FLECS_IDecs_bool_tID_ || type_0 == FLECS_IDecs_char_tID_
                || type_0 == FLECS_IDecs_entity_tID_;
        }
        _ => {
            ecs_abort_(
                7 as int32_t,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                341 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
    }
    return flecs_expr_is_type_integer(type_0);
}
unsafe extern "C" fn flecs_script_get_vector_type_data(
    mut world: *mut ecs_world_t,
    mut type_0: ecs_entity_t,
    mut vector_type_out: *mut ecs_entity_t,
) -> int32_t {
    let mut stype: *const EcsStruct = ecs_get_id(
        world,
        type_0,
        FLECS_IDEcsStructID_ as ecs_id_t,
    ) as *const EcsStruct;
    if stype.is_null() {
        return 0 as int32_t;
    }
    let mut vector_type: ecs_entity_t = 0 as ecs_entity_t;
    let mut members: *mut ecs_member_t = ecs_vec_first(&raw const (*stype).members)
        as *mut ecs_member_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*stype).members);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut member: *mut ecs_member_t = members.offset(i as isize)
            as *mut ecs_member_t;
        if i == 0 {
            if !ecs_owns_id(
                world,
                (*member).type_0,
                FLECS_IDEcsPrimitiveID_ as ecs_id_t,
            ) {
                return 0 as int32_t;
            }
            vector_type = (*member).type_0;
        } else if (*member).type_0 != vector_type {
            return 0 as int32_t
        }
        i += 1;
    }
    *vector_type_out = vector_type;
    return count;
}
unsafe extern "C" fn flecs_expr_type_for_operator(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_node_t,
    mut node_type: ecs_entity_t,
    mut left: *mut ecs_expr_node_t,
    mut right: *mut ecs_expr_node_t,
    mut operator: ecs_token_kind_t,
    mut operand_type: *mut ecs_entity_t,
    mut result_type: *mut ecs_entity_t,
    mut vector_elem_count: *mut int32_t,
) -> ::core::ffi::c_int {
    let mut ltype: ecs_entity_t = 0;
    let mut rtype: ecs_entity_t = 0;
    let mut left_type: ecs_entity_t = 0;
    let mut ltype_ptr: *const EcsPrimitive = ::core::ptr::null::<EcsPrimitive>();
    let mut rtype_ptr: *const EcsPrimitive = ::core::ptr::null::<EcsPrimitive>();
    let mut current_block: u64;
    let mut world: *mut ecs_world_t = (*script).world;
    if operator as ::core::ffi::c_uint
        == EcsTokDiv as ::core::ffi::c_int as ::core::ffi::c_uint
        || operator as ::core::ffi::c_uint
            == EcsTokMod as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*right).kind as ::core::ffi::c_uint
            == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
            && flecs_expr_is_type_number((*right).type_0) as ::core::ffi::c_int != 0
        {
            let mut val: *mut ecs_expr_value_node_t = right
                as *mut ecs_expr_value_node_t;
            let mut v: ecs_value_t = ecs_value_t {
                type_0: (*val).node.type_0,
                ptr: (*val).ptr,
            };
            if flecs_value_is_0(&raw mut v) {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"invalid division by zero\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    match operator as ::core::ffi::c_uint {
        47 => {
            if (*left).type_0 != FLECS_IDecs_f32_tID_
                && (*left).type_0 != FLECS_IDecs_f64_tID_
            {
                *operand_type = FLECS_IDecs_f64_tID_;
                *result_type = FLECS_IDecs_f64_tID_;
            } else {
                *operand_type = (*left).type_0;
                *result_type = (*left).type_0;
            }
            return 0 as ::core::ffi::c_int;
        }
        37 => {
            *operand_type = FLECS_IDecs_i64_tID_;
            *result_type = FLECS_IDecs_i64_tID_;
            return 0 as ::core::ffi::c_int;
        }
        132 | 133 => {
            *operand_type = FLECS_IDecs_bool_tID_;
            *result_type = FLECS_IDecs_bool_tID_;
            return 0 as ::core::ffi::c_int;
        }
        128 | 129 | 62 | 130 | 60 | 131 => {
            *result_type = FLECS_IDecs_bool_tID_;
        }
        136 | 137 | 38 | 124 | 43 | 45 | 42 => {}
        _ => {
            ecs_abort_(
                7 as int32_t,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                450 as int32_t,
                b"invalid operator\0" as *const u8 as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
    }
    if (*left).type_0 == FLECS_IDecs_entity_tID_
        || (*right).type_0 == FLECS_IDecs_entity_tID_
    {
        *operand_type = FLECS_IDecs_entity_tID_;
    } else if (*left).type_0 == FLECS_IDecs_id_tID_
        || (*right).type_0 == FLECS_IDecs_id_tID_
    {
        *operand_type = FLECS_IDecs_id_tID_;
    } else {
        left_type = (*left).type_0;
        ltype_ptr = ecs_get_id(world, left_type, FLECS_IDEcsPrimitiveID_ as ecs_id_t)
            as *const EcsPrimitive;
        rtype_ptr = ecs_get_id(
            world,
            (*right).type_0,
            FLECS_IDEcsPrimitiveID_ as ecs_id_t,
        ) as *const EcsPrimitive;
        if ltype_ptr.is_null() || rtype_ptr.is_null() {
            if ecs_has_id(world, left_type, FLECS_IDEcsBitmaskID_ as ecs_id_t)
                as ::core::ffi::c_int != 0
                || ecs_has_id(world, (*right).type_0, FLECS_IDEcsBitmaskID_ as ecs_id_t)
                    as ::core::ffi::c_int != 0
            {
                *operand_type = FLECS_IDecs_u32_tID_;
                current_block = 4560144192006824602;
            } else {
                let mut enum_type: *const EcsEnum = ecs_get_id(
                    world,
                    left_type,
                    FLECS_IDEcsEnumID_ as ecs_id_t,
                ) as *const EcsEnum;
                if enum_type.is_null() {
                    enum_type = ecs_get_id(
                        world,
                        (*right).type_0,
                        FLECS_IDEcsEnumID_ as ecs_id_t,
                    ) as *const EcsEnum;
                }
                if !enum_type.is_null() {
                    *operand_type = (*enum_type).underlying_type;
                    current_block = 4560144192006824602;
                } else {
                    if ltype_ptr.is_null() {
                        let mut vector_type: ecs_entity_t = 0 as ecs_entity_t;
                        let mut elem_count: int32_t = flecs_script_get_vector_type_data(
                            world,
                            left_type,
                            &raw mut vector_type,
                        );
                        if elem_count != 0 {
                            if rtype_ptr.is_null() && left_type != (*right).type_0 {
                                flecs_expr_visit_error_(
                                    script,
                                    node as *const ::core::ffi::c_void,
                                    b"invalid types for binary expression (%s, %s)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    flecs_errstr(
                                        ecs_get_path_w_sep(
                                            world,
                                            0 as ecs_entity_t,
                                            (*left).type_0,
                                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ),
                                    ),
                                    flecs_errstr_1(
                                        ecs_get_path_w_sep(
                                            world,
                                            0 as ecs_entity_t,
                                            (*right).type_0,
                                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ),
                                    ),
                                );
                                current_block = 13753220102370411337;
                            } else if *result_type == FLECS_IDecs_bool_tID_ {
                                flecs_expr_visit_error_(
                                    script,
                                    node as *const ::core::ffi::c_void,
                                    b"comparison operator is not supported for vector types (%s, %s)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    flecs_errstr(
                                        ecs_get_path_w_sep(
                                            world,
                                            0 as ecs_entity_t,
                                            (*left).type_0,
                                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ),
                                    ),
                                    flecs_errstr_1(
                                        ecs_get_path_w_sep(
                                            world,
                                            0 as ecs_entity_t,
                                            (*right).type_0,
                                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ),
                                    ),
                                );
                                current_block = 13753220102370411337;
                            } else if vector_elem_count.is_null() {
                                flecs_expr_visit_error_(
                                    script,
                                    node as *const ::core::ffi::c_void,
                                    b"binary vector operation is not allowed here (%s, %s)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    flecs_errstr(
                                        ecs_get_path_w_sep(
                                            world,
                                            0 as ecs_entity_t,
                                            (*left).type_0,
                                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ),
                                    ),
                                    flecs_errstr_1(
                                        ecs_get_path_w_sep(
                                            world,
                                            0 as ecs_entity_t,
                                            (*right).type_0,
                                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ),
                                    ),
                                );
                                current_block = 13753220102370411337;
                            } else {
                                *result_type = left_type;
                                *operand_type = vector_type;
                                *vector_elem_count = elem_count;
                                current_block = 4560144192006824602;
                            }
                        } else {
                            current_block = 2290177392965769716;
                        }
                    } else {
                        current_block = 2290177392965769716;
                    }
                    match current_block {
                        4560144192006824602 => {}
                        13753220102370411337 => {}
                        _ => {
                            flecs_expr_visit_error_(
                                script,
                                node as *const ::core::ffi::c_void,
                                b"invalid types for binary expression (%s, %s)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                flecs_errstr(
                                    ecs_get_path_w_sep(
                                        world,
                                        0 as ecs_entity_t,
                                        (*left).type_0,
                                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    ),
                                ),
                                flecs_errstr_1(
                                    ecs_get_path_w_sep(
                                        world,
                                        0 as ecs_entity_t,
                                        (*right).type_0,
                                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    ),
                                ),
                            );
                            current_block = 13753220102370411337;
                        }
                    }
                }
            }
        } else if left_type == (*right).type_0 {
            if (operator as ::core::ffi::c_uint
                == EcsTokEq as ::core::ffi::c_int as ::core::ffi::c_uint
                || operator as ::core::ffi::c_uint
                    == EcsTokNeq as ::core::ffi::c_int as ::core::ffi::c_uint)
                && flecs_expr_is_type_float(left_type) as ::core::ffi::c_int != 0
                && (*left).kind as ::core::ffi::c_uint
                    == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*right).kind as ::core::ffi::c_uint
                    == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"floating point value is invalid in equality comparison\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                current_block = 13753220102370411337;
            } else {
                *operand_type = (*left).type_0;
                current_block = 4560144192006824602;
            }
        } else {
            ltype = flecs_expr_narrow_type(node_type, left);
            rtype = flecs_expr_narrow_type(node_type, right);
            ltype = flecs_expr_cast_to_lvalue(node_type, ltype);
            rtype = flecs_expr_cast_to_lvalue(node_type, rtype);
            if ltype == rtype {
                *operand_type = ltype;
                current_block = 4560144192006824602;
            } else {
                if operator as ::core::ffi::c_uint
                    == EcsTokEq as ::core::ffi::c_int as ::core::ffi::c_uint
                    || operator as ::core::ffi::c_uint
                        == EcsTokNeq as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if ltype == FLECS_IDecs_bool_tID_ || rtype == FLECS_IDecs_bool_tID_ {
                        *operand_type = FLECS_IDecs_bool_tID_;
                        current_block = 4560144192006824602;
                    } else {
                        let mut ltype_is_flt: bool = flecs_expr_is_type_float(ltype);
                        let mut rtype_is_flt: bool = flecs_expr_is_type_float(rtype);
                        if ltype_is_flt as ::core::ffi::c_int != 0
                            || rtype_is_flt as ::core::ffi::c_int != 0
                        {
                            if (*left).kind as ::core::ffi::c_uint
                                == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
                                && (*right).kind as ::core::ffi::c_uint
                                    == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                flecs_expr_visit_error_(
                                    script,
                                    node as *const ::core::ffi::c_void,
                                    b"floating point value is invalid in equality comparison\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                current_block = 13753220102370411337;
                            } else if ltype_is_flt as ::core::ffi::c_int != 0
                                && (*right).kind as ::core::ffi::c_uint
                                    == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                *operand_type = ltype;
                                current_block = 4560144192006824602;
                            } else if rtype_is_flt as ::core::ffi::c_int != 0
                                && (*left).kind as ::core::ffi::c_uint
                                    == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                *operand_type = rtype;
                                current_block = 4560144192006824602;
                            } else {
                                current_block = 5873035170358615968;
                            }
                        } else {
                            current_block = 5873035170358615968;
                        }
                    }
                } else {
                    current_block = 5873035170358615968;
                }
                match current_block {
                    4560144192006824602 => {}
                    13753220102370411337 => {}
                    _ => {
                        if (*flecs_expr_type_info(ltype)).expressiveness
                            as ::core::ffi::c_int
                            >= (*flecs_expr_type_info(rtype)).expressiveness
                                as ::core::ffi::c_int
                        {
                            if flecs_expr_implicit_cast_allowed(rtype, ltype) {
                                *operand_type = ltype;
                                current_block = 4560144192006824602;
                            } else {
                                current_block = 2754258178208450300;
                            }
                        } else if flecs_expr_implicit_cast_allowed(ltype, rtype) {
                            *operand_type = rtype;
                            current_block = 4560144192006824602;
                        } else {
                            current_block = 2754258178208450300;
                        }
                        match current_block {
                            4560144192006824602 => {}
                            _ => {
                                if flecs_expr_is_type_number(ltype) as ::core::ffi::c_int
                                    != 0
                                    && flecs_expr_is_type_number(rtype) as ::core::ffi::c_int
                                        != 0
                                {
                                    if flecs_expr_is_type_float(ltype) as ::core::ffi::c_int
                                        != 0
                                        || flecs_expr_is_type_float(rtype) as ::core::ffi::c_int
                                            != 0
                                    {
                                        *operand_type = FLECS_IDecs_f64_tID_;
                                        current_block = 4560144192006824602;
                                    } else if flecs_expr_is_type_signed_integer(ltype)
                                        as ::core::ffi::c_int != 0
                                        || flecs_expr_is_type_signed_integer(rtype)
                                            as ::core::ffi::c_int != 0
                                    {
                                        *operand_type = FLECS_IDecs_i64_tID_;
                                        current_block = 4560144192006824602;
                                    } else {
                                        current_block = 8062065914618164218;
                                    }
                                } else {
                                    current_block = 8062065914618164218;
                                }
                                match current_block {
                                    4560144192006824602 => {}
                                    _ => {
                                        flecs_expr_visit_error_(
                                            script,
                                            node as *const ::core::ffi::c_void,
                                            b"incompatible types in expression (%s vs %s)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            flecs_errstr(ecs_id_str(world, ltype as ecs_id_t)),
                                            flecs_errstr_1(ecs_id_str(world, rtype as ecs_id_t)),
                                        );
                                        current_block = 13753220102370411337;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        match current_block {
            4560144192006824602 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
    }
    if operator as ::core::ffi::c_uint
        == EcsTokSub as ::core::ffi::c_int as ::core::ffi::c_uint
        && *operand_type == FLECS_IDecs_u64_tID_
    {
        *operand_type = FLECS_IDecs_i64_tID_;
    }
    if *operand_type == FLECS_IDecs_bool_tID_
        && flecs_expr_oper_is_arithmetic(operator) as ::core::ffi::c_int != 0
        && (vector_elem_count.is_null() || *vector_elem_count == 0)
    {
        *operand_type = FLECS_IDecs_i32_tID_;
    }
    if *result_type == 0 {
        *result_type = *operand_type;
    }
    if !(ecs_get_id((*script).world, *result_type, FLECS_IDEcsBitmaskID_ as ecs_id_t)
        as *const EcsBitmask)
        .is_null()
    {
        *operand_type = FLECS_IDecs_u64_tID_;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_interpolated_string_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_interpolated_string_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut fragments: *mut ecs_expr_fragment_t = ::core::ptr::null_mut::<
        ecs_expr_fragment_t,
    >();
    let mut i: int32_t = 0;
    let mut count: int32_t = 0;
    let mut current_block: u64;
    let mut a: *mut ecs_allocator_t = &raw mut (*(script as *mut ecs_script_impl_t))
        .allocator;
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut frag: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ch: ::core::ffi::c_char = 0;
    ptr = (*node).value;
    's_8: loop {
        ch = *ptr.offset(0 as ::core::ffi::c_int as isize);
        if !(ch != 0) {
            current_block = 5873035170358615968;
            break;
        }
        if ch as ::core::ffi::c_int == '\\' as i32 {
            ptr = ptr.offset(1);
            if *ptr.offset(0 as ::core::ffi::c_int as isize) != 0 {
                ptr = ptr.offset(1);
            }
        } else if ch as ::core::ffi::c_int == '$' as i32
            && (*(*__ctype_b_loc())
                .offset(
                    *ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                        as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
                || *ptr.offset(1 as ::core::ffi::c_int as isize) == 0)
        {
            ptr = ptr.offset(1);
        } else if ch as ::core::ffi::c_int == '$' as i32
            || ch as ::core::ffi::c_int == '{' as i32
        {
            if frag.is_null() {
                frag = (*node).value;
            }
            let mut frag_end: *mut ::core::ffi::c_char = ptr;
            let mut fragment: *mut ecs_expr_fragment_t = ecs_vec_append(
                a as *mut ecs_allocator_t,
                &raw mut (*node).fragments,
                ::core::mem::size_of::<ecs_expr_fragment_t>() as ecs_size_t,
            ) as *mut ecs_expr_fragment_t;
            *fragment = ecs_expr_fragment_t {
                text: if frag != ptr {
                    frag
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_char>()
                },
                expr: ::core::ptr::null_mut::<ecs_expr_node_t>(),
                format: ecs_expr_format_t {
                    pos: ::core::ptr::null::<::core::ffi::c_char>(),
                    width: ::core::ptr::null_mut::<ecs_expr_node_t>(),
                    precision: ::core::ptr::null_mut::<ecs_expr_node_t>(),
                    fill: 0,
                    alignment: 0,
                    notation: 0,
                    sign: false,
                    leading_zero: false,
                    is_present: false,
                },
            };
            let mut result: *mut *mut ecs_expr_node_t = &raw mut (*fragment).expr;
            let mut format: *mut ecs_expr_format_t = &raw mut (*fragment).format;
            if ch as ::core::ffi::c_int == '$' as i32 {
                ptr = ptr.offset(1);
                let mut var_name: *mut ::core::ffi::c_char = ptr;
                ptr = flecs_tokenizer_identifier(
                    ::core::ptr::null_mut::<ecs_parser_t>(),
                    ptr,
                    ::core::ptr::null_mut::<ecs_token_t>(),
                ) as uintptr_t as *mut ::core::ffi::c_char;
                if ptr.is_null() {
                    current_block = 18048349682474808858;
                    break;
                }
                let mut var_name_pos: ecs_size_t = flecs_ito_(
                    ::core::mem::size_of::<int32_t>() as size_t,
                    flecs_signed_int32_t__ != 0,
                    (var_name.offset_from((*node).value) as ::core::ffi::c_long)
                        < 0 as ::core::ffi::c_long,
                    var_name.offset_from((*node).value) as ::core::ffi::c_long
                        as uint64_t,
                    b"illegal conversion from value (var_name - node->value) to type int32_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as ecs_size_t;
                var_name = (*node).buffer.offset(var_name_pos as isize)
                    as *mut ::core::ffi::c_char;
                let mut var_name_end: ecs_size_t = flecs_ito_(
                    ::core::mem::size_of::<int32_t>() as size_t,
                    flecs_signed_int32_t__ != 0,
                    (ptr.offset_from((*node).value) as ::core::ffi::c_long)
                        < 0 as ::core::ffi::c_long,
                    ptr.offset_from((*node).value) as ::core::ffi::c_long as uint64_t,
                    b"illegal conversion from value (ptr - node->value) to type int32_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as ecs_size_t;
                *(*node).buffer.offset(var_name_end as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                let mut var: *mut ecs_expr_variable_t = flecs_expr_variable_from(
                    script,
                    node as *mut ecs_expr_node_t,
                    var_name,
                );
                if var.is_null() {
                    current_block = 18048349682474808858;
                    break;
                }
                *result = var as *mut ecs_expr_node_t;
            } else {
                let mut impl_0: *mut ecs_script_impl_t = script
                    as *mut ecs_script_impl_t;
                let mut parser: ecs_parser_t = ecs_parser_t {
                    name: (*script).name,
                    code: (*script).code,
                    pos: (*node).node.pos,
                    fixed_pos: (*node).node.pos,
                    stmt_pos: ::core::ptr::null::<::core::ffi::c_char>(),
                    token_ends: [::core::ptr::null::<::core::ffi::c_char>(); 8],
                    token_ends_i: 0,
                    expr_pos: ::core::ptr::null::<::core::ffi::c_char>(),
                    expr_end: ::core::ptr::null::<::core::ffi::c_char>(),
                    token_cur: (*impl_0).token_remaining,
                    token_end: (*impl_0)
                        .token_buffer
                        .offset((*impl_0).token_buffer_size as isize)
                        as *mut ::core::ffi::c_char,
                    token_keep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    significant_newline: false_0 != 0,
                    merge_variable_members: false,
                    async_scope: false,
                    scope_depth: 0,
                    expr_depth: 0,
                    elem_depth: 0,
                    world: ::core::ptr::null_mut::<ecs_world_t>(),
                    script: impl_0,
                    scope: (*impl_0).root,
                    term: ::core::ptr::null_mut::<ecs_term_t>(),
                    extra_oper: EcsAnd,
                    extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
                };
                ptr = flecs_script_parse_expr(
                    &raw mut parser,
                    ptr.offset(1 as ::core::ffi::c_int as isize),
                    EcsTokEnd,
                    result,
                ) as uintptr_t as *mut ::core::ffi::c_char;
                if ptr.is_null() {
                    current_block = 18048349682474808858;
                    break;
                }
                (*impl_0).token_remaining = parser.token_cur;
                if *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == ':' as i32
                {
                    ptr = flecs_expr_format_parse(
                        &raw mut parser,
                        ptr.offset(1 as ::core::ffi::c_int as isize),
                        format,
                        desc,
                    ) as uintptr_t as *mut ::core::ffi::c_char;
                    if ptr.is_null() {
                        current_block = 18048349682474808858;
                        break;
                    }
                }
                if *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != '}' as i32
                {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"expected '}' at end of interpolated expression\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 18048349682474808858;
                    break;
                } else {
                    ptr = ptr.offset(1);
                }
            }
            if (*result).is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"*result != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    764 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !(*result).is_null() {} else {
                    __assert_fail(
                        b"*result != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        764 as ::core::ffi::c_uint,
                        b"int flecs_expr_interpolated_string_visit_type(ecs_script_t *, ecs_expr_interpolated_string_t *, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut priv_desc: ecs_expr_eval_desc_t = *desc;
            priv_desc.type_0 = if (*format).is_present as ::core::ffi::c_int != 0 {
                0 as ecs_entity_t
            } else {
                FLECS_IDecs_string_tID_
            };
            priv_desc.allow_unresolved_identifiers = true_0 != 0;
            let mut value_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
                world: ::core::ptr::null::<ecs_world_t>(),
                scope: [ecs_meta_scope_t {
                    type_0: 0,
                    ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                    ops_count: 0,
                    ops_cur: 0,
                    prev_depth: 0,
                    ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    opaque: ::core::ptr::null::<EcsOpaque>(),
                    members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                    is_collection: false,
                    is_map: false,
                    is_value: false,
                    is_empty_scope: false,
                    is_moved_scope: false,
                    elem: 0,
                    elem_count: 0,
                }; 32],
                depth: 0,
                valid: false,
                is_primitive_scope: false,
                lookup_action: None,
                lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            let mut result_cur: *mut ecs_meta_cursor_t = if (*format).is_present
                as ::core::ffi::c_int != 0
            {
                &raw mut value_cur
            } else {
                cur
            };
            if flecs_expr_visit_type_priv(script, result, result_cur, &raw mut priv_desc)
                != 0
            {
                current_block = 18048349682474808858;
                break;
            }
            if (*format).is_present {
                let mut value_type: ecs_entity_t = (**result).type_0;
                let mut is_float: bool = flecs_expr_is_type_float(value_type);
                let mut is_integer: bool = flecs_expr_is_type_signed_integer(value_type)
                    as ::core::ffi::c_int != 0
                    || flecs_expr_is_type_unsigned_integer(value_type)
                        as ::core::ffi::c_int != 0;
                let mut is_string: bool = flecs_expr_is_type_string(value_type);
                let mut format_error: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                if !is_float && !is_integer && !is_string {
                    format_error = b"format specifiers require a number or string value\0"
                        as *const u8 as *const ::core::ffi::c_char;
                } else if !is_float && !(*format).precision.is_null() {
                    format_error = b"precision is only supported for f32 and f64 values\0"
                        as *const u8 as *const ::core::ffi::c_char;
                } else if !is_float && (*format).notation as ::core::ffi::c_int != 0 {
                    format_error = b"scientific notation is only supported for f32 and f64 values\0"
                        as *const u8 as *const ::core::ffi::c_char;
                } else if is_string as ::core::ffi::c_int != 0
                    && (*format).sign as ::core::ffi::c_int != 0
                {
                    format_error = b"sign is not supported for string values\0"
                        as *const u8 as *const ::core::ffi::c_char;
                }
                if !format_error.is_null() {
                    flecs_expr_visit_error_(
                        script,
                        *result as *const ::core::ffi::c_void,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        format_error,
                    );
                    current_block = 18048349682474808858;
                    break;
                } else {
                    let mut format_values: [*mut *mut ecs_expr_node_t; 2] = [
                        &raw mut (*format).width,
                        &raw mut (*format).precision,
                    ];
                    let mut f: int32_t = 0;
                    f = 0 as ::core::ffi::c_int as int32_t;
                    while f < 2 as int32_t {
                        let mut format_value: *mut *mut ecs_expr_node_t = format_values[f
                            as usize];
                        if !(*format_value.offset(0 as ::core::ffi::c_int as isize))
                            .is_null()
                        {
                            let mut format_desc: ecs_expr_eval_desc_t = *desc;
                            format_desc.type_0 = 0 as ecs_entity_t;
                            let mut format_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
                                world: ::core::ptr::null::<ecs_world_t>(),
                                scope: [ecs_meta_scope_t {
                                    type_0: 0,
                                    ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                                    ops_count: 0,
                                    ops_cur: 0,
                                    prev_depth: 0,
                                    ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                    opaque: ::core::ptr::null::<EcsOpaque>(),
                                    members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                                    is_collection: false,
                                    is_map: false,
                                    is_value: false,
                                    is_empty_scope: false,
                                    is_moved_scope: false,
                                    elem: 0,
                                    elem_count: 0,
                                }; 32],
                                depth: 0,
                                valid: false,
                                is_primitive_scope: false,
                                lookup_action: None,
                                lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                            };
                            if flecs_expr_visit_type_priv(
                                script,
                                format_value,
                                &raw mut format_cur,
                                &raw mut format_desc,
                            ) != 0
                            {
                                current_block = 18048349682474808858;
                                break 's_8;
                            }
                            if !flecs_expr_is_type_integer(
                                (**format_value.offset(0 as ::core::ffi::c_int as isize))
                                    .type_0,
                            ) {
                                flecs_expr_visit_error_(
                                    script,
                                    *format_value.offset(0 as ::core::ffi::c_int as isize)
                                        as *const ::core::ffi::c_void,
                                    b"format width and precision must be integers\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                current_block = 18048349682474808858;
                                break 's_8;
                            } else if flecs_expr_cast_to(
                                script,
                                format_value,
                                FLECS_IDecs_i32_tID_,
                            ) != 0
                            {
                                current_block = 18048349682474808858;
                                break 's_8;
                            }
                        }
                        f += 1;
                    }
                }
            } else if flecs_expr_cast_to(script, result, FLECS_IDecs_string_tID_) != 0 {
                current_block = 18048349682474808858;
                break;
            }
            *frag_end.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                as ::core::ffi::c_char;
            frag = ptr;
            if *ptr.offset(0 as ::core::ffi::c_int as isize) == 0 {
                current_block = 5873035170358615968;
                break;
            }
        } else {
            ptr = ptr.offset(1);
        }
    }
    match current_block {
        5873035170358615968 => {
            if frag.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"frag != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    855 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if !frag.is_null() {} else {
                    __assert_fail(
                        b"frag != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        855 as ::core::ffi::c_uint,
                        b"int flecs_expr_interpolated_string_visit_type(ecs_script_t *, ecs_expr_interpolated_string_t *, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if frag != ptr {
                *(ecs_vec_append(
                    a as *mut ecs_allocator_t,
                    &raw mut (*node).fragments,
                    ::core::mem::size_of::<ecs_expr_fragment_t>() as ecs_size_t,
                ) as *mut ecs_expr_fragment_t)
                    .offset(0 as ::core::ffi::c_int as isize) = ecs_expr_fragment_t {
                    text: frag,
                    expr: ::core::ptr::null_mut::<ecs_expr_node_t>(),
                    format: ecs_expr_format_t {
                        pos: ::core::ptr::null::<::core::ffi::c_char>(),
                        width: ::core::ptr::null_mut::<ecs_expr_node_t>(),
                        precision: ::core::ptr::null_mut::<ecs_expr_node_t>(),
                        fill: 0,
                        alignment: 0,
                        notation: 0,
                        sign: false,
                        leading_zero: false,
                        is_present: false,
                    },
                };
            }
            fragments = ecs_vec_first(&raw mut (*node).fragments)
                as *mut ecs_expr_fragment_t;
            i = 0;
            count = ecs_vec_count(&raw mut (*node).fragments);
            i = 0 as ::core::ffi::c_int as int32_t;
            loop {
                if !(i < count) {
                    current_block = 5722677567366458307;
                    break;
                }
                if !(*fragments.offset(i as isize)).text.is_null()
                    && flecs_string_escape((*fragments.offset(i as isize)).text)
                        .is_null()
                {
                    current_block = 18048349682474808858;
                    break;
                }
                i += 1;
            }
            match current_block {
                18048349682474808858 => {}
                _ => return 0 as ::core::ffi::c_int,
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_initializer_collection_check(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_initializer_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut init_type: ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut type_0: ecs_entity_t = 0;
    let mut current_block: u64;
    let mut world: *mut ecs_world_t = (*script).world;
    if !cur.is_null() {
        let mut is_collection: bool = ecs_meta_is_collection(cur) as ::core::ffi::c_int
            != 0 || ecs_meta_is_map(cur) as ::core::ffi::c_int != 0;
        if is_collection as ::core::ffi::c_int
            != (*node).is_collection as ::core::ffi::c_int
        {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                if (*node).is_collection as ::core::ffi::c_int != 0 {
                    b"invalid collection literal for non-collection type '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"invalid object literal for collection type '%s'\0" as *const u8
                        as *const ::core::ffi::c_char
                },
                flecs_errstr(
                    ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        init_type,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
            );
            current_block = 3119895257313013450;
        } else {
            current_block = 17778012151635330486;
        }
    } else {
        current_block = 17778012151635330486;
    }
    match current_block {
        17778012151635330486 => {
            type_0 = (*node).node.type_0;
            if type_0 != 0 {
                let mut op: *const EcsOpaque = ecs_get_id(
                    world,
                    type_0,
                    FLECS_IDEcsOpaqueID_ as ecs_id_t,
                ) as *const EcsOpaque;
                if !op.is_null() {
                    type_0 = (*op).as_type;
                }
                let mut ptr: *const EcsType = ecs_get_id(
                    world,
                    type_0,
                    FLECS_IDEcsTypeID_ as ecs_id_t,
                ) as *const EcsType;
                if !ptr.is_null() {
                    let mut kind: ecs_type_kind_t = (*ptr).kind;
                    if (*node).is_collection as ::core::ffi::c_int != 0 && cur.is_null()
                        && kind as ::core::ffi::c_uint
                            != EcsArrayType as ::core::ffi::c_int as ::core::ffi::c_uint
                        && kind as ::core::ffi::c_uint
                            != EcsVectorType as ::core::ffi::c_int as ::core::ffi::c_uint
                        && kind as ::core::ffi::c_uint
                            != EcsMapType as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        flecs_expr_visit_error_(
                            script,
                            node as *const ::core::ffi::c_void,
                            b"invalid collection literal for type '%s'\0" as *const u8
                                as *const ::core::ffi::c_char,
                            flecs_errstr(
                                ecs_get_path_w_sep(
                                    world,
                                    0 as ecs_entity_t,
                                    (*node).node.type_0,
                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                ),
                            ),
                        );
                        current_block = 3119895257313013450;
                    } else if !(*node).is_collection
                        && kind as ::core::ffi::c_uint
                            != EcsStructType as ::core::ffi::c_int as ::core::ffi::c_uint
                        && kind as ::core::ffi::c_uint
                            != EcsValueType as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        flecs_expr_visit_error_(
                            script,
                            node as *const ::core::ffi::c_void,
                            b"invalid object literal for type '%s'\0" as *const u8
                                as *const ::core::ffi::c_char,
                            flecs_errstr(
                                ecs_get_path_w_sep(
                                    world,
                                    0 as ecs_entity_t,
                                    (*node).node.type_0,
                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                ),
                            ),
                        );
                        current_block = 3119895257313013450;
                    } else {
                        current_block = 8236137900636309791;
                    }
                } else {
                    current_block = 8236137900636309791;
                }
            } else {
                current_block = 8236137900636309791;
            }
            match current_block {
                3119895257313013450 => {}
                _ => return 0 as ::core::ffi::c_int,
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_initializer_is_dynamic(
    mut world: *mut ecs_world_t,
    mut type_0: ecs_entity_t,
) -> bool {
    let mut t: *const EcsType = ecs_get_id(world, type_0, FLECS_IDEcsTypeID_ as ecs_id_t)
        as *const EcsType;
    if !t.is_null() {
        return (*t).kind as ::core::ffi::c_uint
            == EcsOpaqueType as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*t).kind as ::core::ffi::c_uint
                == EcsVectorType as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*t).kind as ::core::ffi::c_uint
                == EcsMapType as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*t).kind as ::core::ffi::c_uint
                == EcsValueType as ::core::ffi::c_int as ::core::ffi::c_uint;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_expr_empty_initializer_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_initializer_t,
    mut cur: *mut ecs_meta_cursor_t,
) -> ::core::ffi::c_int {
    (*node).node.type_0 = ecs_meta_get_type(cur);
    if (*node).node.type_0 == 0 {
        flecs_expr_visit_error_(
            script,
            node as *const ::core::ffi::c_void,
            b"unknown type for initializer\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        (*node).is_dynamic = (*node).is_dynamic as ::core::ffi::c_int != 0
            || flecs_expr_initializer_is_dynamic((*script).world, (*node).node.type_0)
                as ::core::ffi::c_int != 0;
        if !(ecs_meta_push(cur) != 0) {
            if !(flecs_expr_initializer_collection_check(
                script,
                node,
                cur,
                (*node).node.type_0,
            ) != 0)
            {
                if !(ecs_meta_pop(cur) != 0) {
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_member_swizzle_expand_hint(
    mut cur: *mut ecs_meta_cursor_t,
    mut name: *const ::core::ffi::c_char,
    mut dst: *mut uint16_t,
) -> bool {
    let mut i: int32_t = 0;
    let mut count: int32_t = strlen(name) as int32_t;
    if count < 2 as int32_t || count > FLECS_EXPR_SWIZZLE_MAX as int32_t {
        return false_0 != 0;
    }
    let mut scope: *mut ecs_meta_scope_t = (&raw mut (*cur).scope
        as *mut ecs_meta_scope_t)
        .offset((*cur).depth as isize) as *mut ecs_meta_scope_t;
    if (*scope).is_collection as ::core::ffi::c_int != 0
        || (*scope).is_map as ::core::ffi::c_int != 0
        || (*scope).is_value as ::core::ffi::c_int != 0 || !(*scope).opaque.is_null()
        || (*scope).ops.is_null()
    {
        return false_0 != 0;
    }
    let mut ops_cur: int32_t = (*scope).ops_cur as int32_t;
    if ops_cur + count > (*scope).ops_count as int32_t {
        return false_0 != 0;
    }
    let mut first: *mut ecs_meta_op_t = (*scope).ops.offset(ops_cur as isize)
        as *mut ecs_meta_op_t;
    if (*first).kind as ::core::ffi::c_uint
        <= EcsOpPrimitive as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut op: *mut ecs_meta_op_t = (*scope).ops.offset((ops_cur + i) as isize)
            as *mut ecs_meta_op_t;
        if (*op).kind as ::core::ffi::c_uint
            <= EcsOpPrimitive as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*op).type_0 != (*first).type_0
        {
            return false_0 != 0;
        }
        let mut offset: ecs_size_t = (*op).offset - (*first).offset;
        if offset < 0 as ecs_size_t || offset > UINT16_MAX as ecs_size_t {
            return false_0 != 0;
        }
        *dst.offset(i as isize) = flecs_ito_(
            ::core::mem::size_of::<uint16_t>() as size_t,
            flecs_signed_uint16_t__ != 0,
            offset < 0 as ecs_size_t,
            offset as uint64_t,
            b"illegal conversion from value (offset) to type uint16_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as uint16_t;
        i += 1;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_expr_unify_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_node_t,
    mut elem: *mut ecs_expr_node_t,
    mut allow_cast: bool,
    mut elem_kind: *const ::core::ffi::c_char,
    mut index: int32_t,
    mut container: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if (*node).type_0 == 0 {
        (*node).type_0 = (*elem).type_0;
        return 0 as ::core::ffi::c_int;
    }
    if (*elem).type_0 == (*node).type_0 {
        return 0 as ::core::ffi::c_int;
    }
    if flecs_expr_is_type_number((*node).type_0) {
        let mut result_type: ecs_entity_t = 0 as ecs_entity_t;
        let mut operand_type: ecs_entity_t = 0 as ecs_entity_t;
        if flecs_expr_type_for_operator(
            script,
            node,
            0 as ecs_entity_t,
            node,
            elem,
            EcsTokAdd,
            &raw mut operand_type,
            &raw mut result_type,
            ::core::ptr::null_mut::<int32_t>(),
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        (*node).type_0 = result_type;
        return 0 as ::core::ffi::c_int;
    }
    if allow_cast as ::core::ffi::c_int != 0
        && flecs_expr_explicit_cast_allowed(
            (*script).world,
            (*elem).type_0,
            (*node).type_0,
        ) as ::core::ffi::c_int != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    flecs_expr_visit_error_(
        script,
        node as *const ::core::ffi::c_void,
        b"invalid type for %s %d in %s (got %s, expected %s)\0" as *const u8
            as *const ::core::ffi::c_char,
        elem_kind,
        index + 1 as int32_t,
        container,
        flecs_errstr(
            ecs_get_path_w_sep(
                (*script).world,
                0 as ecs_entity_t,
                (*elem).type_0,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ),
        ),
        flecs_errstr_1(
            ecs_get_path_w_sep(
                (*script).world,
                0 as ecs_entity_t,
                (*node).type_0,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ),
        ),
    );
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_anonymous_collection_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_initializer_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut elem_type: ecs_entity_t = 0;
    let mut vector_type: ecs_entity_t = 0;
    let mut current_block: u64;
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*node).elements,
    ) as *mut ecs_expr_initializer_element_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).elements);
    if !(count > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"count > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1080 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if count > 0 as int32_t {} else {
            __assert_fail(
                b"count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1080 as ::core::ffi::c_uint,
                b"int flecs_expr_anonymous_collection_visit_type(ecs_script_t *, ecs_expr_initializer_t *, const ecs_expr_eval_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*node).node.type_0 = 0 as ecs_entity_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(i < count) {
            current_block = 17407779659766490442;
            break;
        }
        let mut elem: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
            as *mut ecs_expr_initializer_element_t;
        if !(*elem).key.is_null() {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"missing type for map literal\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            current_block = 12686974027978068817;
            break;
        } else if (*elem).value.is_null() {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"missing value for initializer element\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            current_block = 12686974027978068817;
            break;
        } else {
            let mut elem_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
                world: ::core::ptr::null::<ecs_world_t>(),
                scope: [ecs_meta_scope_t {
                    type_0: 0,
                    ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                    ops_count: 0,
                    ops_cur: 0,
                    prev_depth: 0,
                    ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    opaque: ::core::ptr::null::<EcsOpaque>(),
                    members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                    is_collection: false,
                    is_map: false,
                    is_value: false,
                    is_empty_scope: false,
                    is_moved_scope: false,
                    elem: 0,
                    elem_count: 0,
                }; 32],
                depth: 0,
                valid: false,
                is_primitive_scope: false,
                lookup_action: None,
                lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            memset(
                &raw mut elem_cur as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t as size_t,
            );
            if flecs_expr_visit_type_priv(
                script,
                &raw mut (*elem).value,
                &raw mut elem_cur,
                desc,
            ) != 0
            {
                current_block = 12686974027978068817;
                break;
            }
            if flecs_expr_unify_type(
                script,
                &raw mut (*node).node,
                (*elem).value,
                false_0 != 0,
                b"element\0" as *const u8 as *const ::core::ffi::c_char,
                i,
                b"collection literal\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0
            {
                current_block = 12686974027978068817;
                break;
            }
            i += 1;
        }
    }
    match current_block {
        17407779659766490442 => {
            elem_type = (*node).node.type_0;
            (*node).node.type_0 = 0 as ecs_entity_t;
            if elem_type == 0 {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"cannot infer element type for collection literal\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                i = 0 as ::core::ffi::c_int as int32_t;
                loop {
                    if !(i < count) {
                        current_block = 14576567515993809846;
                        break;
                    }
                    if flecs_expr_cast_to(
                        script,
                        &raw mut (*elems.offset(i as isize)).value,
                        elem_type,
                    ) != 0
                    {
                        current_block = 12686974027978068817;
                        break;
                    }
                    i += 1;
                }
                match current_block {
                    12686974027978068817 => {}
                    _ => {
                        vector_type = flecs_script_vector_type(
                            (*script).world,
                            elem_type,
                        );
                        if vector_type == 0 {
                            flecs_expr_visit_error_(
                                script,
                                node as *const ::core::ffi::c_void,
                                b"failed to create vector type for collection literal\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        } else {
                            (*node).node.type_0 = vector_type;
                            (*node).is_dynamic = true_0 != 0;
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_inline_elem_count(
    mut cur: *const ecs_meta_cursor_t,
) -> int32_t {
    let mut elem_cur: ecs_meta_cursor_t = *cur;
    let mut count: int32_t = 0 as int32_t;
    let mut prev_log: ::core::ffi::c_int = ecs_log_set_level(-(4 as ::core::ffi::c_int));
    if ecs_meta_push(&raw mut elem_cur) == 0
        && ecs_meta_is_collection(&raw mut elem_cur) as ::core::ffi::c_int != 0
    {
        count = elem_cur
            .scope[(elem_cur.depth as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                as usize]
            .elem_count;
    }
    ecs_log_set_level(prev_log);
    return count;
}
unsafe extern "C" fn flecs_expr_is_inline_array(
    mut world: *mut ecs_world_t,
    mut cur: *const ecs_meta_cursor_t,
    mut value_type: ecs_entity_t,
    mut elem_type: ecs_entity_t,
) -> bool {
    let mut arr: *const EcsArray = ecs_get_id(
        world,
        value_type,
        FLECS_IDEcsArrayID_ as ecs_id_t,
    ) as *const EcsArray;
    return !arr.is_null() && (*arr).type_0 == elem_type
        && flecs_expr_inline_elem_count(cur) == (*arr).count;
}
unsafe extern "C" fn flecs_expr_initializer_visit_type(
    mut script: *mut ecs_script_t,
    mut node_ptr: *mut *mut ecs_expr_node_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut type_0: ecs_entity_t = 0;
    let mut is_dynamic: bool = false;
    let mut is_map: bool = false;
    let mut key_type: ecs_entity_t = 0;
    let mut elems: *mut ecs_expr_initializer_element_t = ::core::ptr::null_mut::<
        ecs_expr_initializer_element_t,
    >();
    let mut i: int32_t = 0;
    let mut count: int32_t = 0;
    let mut prev_removed: bool = false;
    let mut current_block: u64;
    let mut node: *mut ecs_expr_initializer_t = *node_ptr
        .offset(0 as ::core::ffi::c_int as isize) as *mut ecs_expr_initializer_t;
    if cur.is_null() || !(*cur).valid {
        if (*node).is_collection {
            return flecs_expr_anonymous_collection_visit_type(script, node, desc);
        }
        flecs_expr_visit_error_(
            script,
            node as *const ::core::ffi::c_void,
            b"missing type for initializer\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        type_0 = ecs_meta_get_type(cur);
        if !(type_0 != 0 as ecs_entity_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1187 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if type_0 != 0 as ecs_entity_t {} else {
                __assert_fail(
                    b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1187 as ::core::ffi::c_uint,
                    b"int flecs_expr_initializer_visit_type(ecs_script_t *, ecs_expr_node_t **, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        is_dynamic = (*node).is_dynamic as ::core::ffi::c_int != 0
            || flecs_expr_initializer_is_dynamic((*script).world, type_0)
                as ::core::ffi::c_int != 0;
        (*node).is_dynamic = is_dynamic;
        if !(ecs_meta_push(cur) != 0) {
            if !(flecs_expr_initializer_collection_check(script, node, cur, type_0) != 0)
            {
                is_map = ecs_meta_is_map(cur);
                key_type = 0 as ecs_entity_t;
                if is_map {
                    let mut map_type: *const EcsMap = ecs_get_id(
                        (*script).world,
                        type_0,
                        FLECS_IDEcsMapID_ as ecs_id_t,
                    ) as *const EcsMap;
                    if map_type.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"map_type != NULL\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            1206 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_0: {
                        if !map_type.is_null() {} else {
                            __assert_fail(
                                b"map_type != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                1206 as ::core::ffi::c_uint,
                                b"int flecs_expr_initializer_visit_type(ecs_script_t *, ecs_expr_node_t **, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    key_type = (*map_type).key_type;
                }
                elems = ecs_vec_first(&raw mut (*node).elements)
                    as *mut ecs_expr_initializer_element_t;
                i = 0;
                count = ecs_vec_count(&raw mut (*node).elements);
                prev_removed = false_0 != 0;
                i = 0 as ::core::ffi::c_int as int32_t;
                's_105: loop {
                    if !(i < count) {
                        current_block = 6471821049853688503;
                        break;
                    }
                    if i != 0 && !prev_removed {
                        if ecs_meta_next(cur) != 0 {
                            current_block = 8095044651276874319;
                            break;
                        }
                    }
                    prev_removed = false_0 != 0;
                    let mut elem: *mut ecs_expr_initializer_element_t = elems
                        .offset(i as isize) as *mut ecs_expr_initializer_element_t;
                    if (*elem).value.is_null() {
                        flecs_expr_visit_error_(
                            script,
                            node as *const ::core::ffi::c_void,
                            b"missing value for initializer element\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 8095044651276874319;
                        break;
                    } else {
                        if !(*elem).key.is_null() {
                            if !is_map {
                                flecs_expr_visit_error_(
                                    script,
                                    node as *const ::core::ffi::c_void,
                                    b"invalid key for non-map type '%s'\0" as *const u8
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
                                current_block = 8095044651276874319;
                                break;
                            } else {
                                let mut key_cur: ecs_meta_cursor_t = ecs_meta_cursor(
                                    (*script).world,
                                    key_type,
                                    NULL,
                                );
                                if flecs_expr_visit_type_priv(
                                    script,
                                    &raw mut (*elem).key,
                                    &raw mut key_cur,
                                    desc,
                                ) != 0
                                {
                                    current_block = 8095044651276874319;
                                    break;
                                }
                                if flecs_expr_cast_to(
                                    script,
                                    &raw mut (*elem).key,
                                    key_type,
                                ) != 0
                                {
                                    current_block = 8095044651276874319;
                                    break;
                                }
                            }
                        } else if is_map {
                            flecs_expr_visit_error_(
                                script,
                                node as *const ::core::ffi::c_void,
                                b"missing key for map initializer element\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            current_block = 8095044651276874319;
                            break;
                        }
                        if !(*elem).member.is_null() {
                            let mut skip_unknown: bool = (*(script
                                as *mut ecs_script_impl_t))
                                .skip_unknown;
                            let mut member_cur: ecs_meta_cursor_t = *cur;
                            let mut prev_log: ::core::ffi::c_int = if skip_unknown
                                as ::core::ffi::c_int != 0
                            {
                                ecs_log_set_level(-(4 as ::core::ffi::c_int))
                            } else {
                                0 as ::core::ffi::c_int
                            };
                            let mut dotmember_result: ::core::ffi::c_int = ecs_meta_dotmember(
                                cur,
                                (*elem).member,
                            );
                            if skip_unknown {
                                ecs_log_set_level(prev_log);
                            }
                            if dotmember_result != 0 {
                                if !skip_unknown {
                                    flecs_expr_visit_error_(
                                        script,
                                        node as *const ::core::ffi::c_void,
                                        b"cannot resolve member\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    current_block = 8095044651276874319;
                                    break;
                                } else {
                                    *cur = member_cur;
                                    flecs_script_skip_unknown_warn(
                                        script,
                                        (*elem).member,
                                        b"skipped value for unresolved member\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    flecs_expr_visit_free(script, (*elem).key);
                                    flecs_expr_visit_free(script, (*elem).value);
                                    ecs_vec_remove_ordered(
                                        &raw mut (*node).elements,
                                        ::core::mem::size_of::<ecs_expr_initializer_element_t>()
                                            as ecs_size_t,
                                        i,
                                    );
                                    elems = ecs_vec_first(&raw mut (*node).elements)
                                        as *mut ecs_expr_initializer_element_t;
                                    count -= 1;
                                    i -= 1;
                                    prev_removed = true_0 != 0;
                                }
                                current_block = 5601891728916014340;
                            } else {
                                current_block = 5141539773904409130;
                            }
                        } else {
                            current_block = 5141539773904409130;
                        }
                        match current_block {
                            5141539773904409130 => {
                                if (*(*elem).value).kind as ::core::ffi::c_uint
                                    == EcsExprVariable as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                                {
                                    let mut var: *mut ecs_expr_variable_t = (*elem).value
                                        as *mut ecs_expr_variable_t;
                                    if !(*var).name.is_null()
                                        && *(*var).name.offset(0 as ::core::ffi::c_int as isize)
                                            == 0
                                    {
                                        (*var).name = ecs_meta_get_member(cur);
                                        if (*var).name.is_null() {
                                            flecs_expr_visit_error_(
                                                script,
                                                node as *const ::core::ffi::c_void,
                                                b"cannot deduce variable name: not a member\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            current_block = 8095044651276874319;
                                            break;
                                        }
                                    }
                                }
                                let mut swizzle_expand_allowed: bool = !is_dynamic;
                                if is_dynamic as ::core::ffi::c_int != 0
                                    && (*(*elem).value).kind as ::core::ffi::c_uint
                                        == EcsExprInitializer as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                {
                                    (*((*elem).value as *mut ecs_expr_initializer_t))
                                        .is_dynamic = true_0 != 0;
                                }
                                let mut elem_type: ecs_entity_t = ecs_meta_get_type(cur);
                                let mut elem_cur: ecs_meta_cursor_t = *cur;
                                if elem_type == FLECS_IDecs_value_tID_
                                    && (*(*elem).value).kind as ::core::ffi::c_uint
                                        != EcsExprInitializer as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                    && (*(*elem).value).kind as ::core::ffi::c_uint
                                        != EcsExprEmptyInitializer as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                {
                                    memset(
                                        &raw mut elem_cur as *mut ::core::ffi::c_void,
                                        0 as ::core::ffi::c_int,
                                        ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t
                                            as size_t,
                                    );
                                }
                                if flecs_expr_visit_type_ex(
                                    script,
                                    &raw mut (*elem).value,
                                    &raw mut elem_cur,
                                    desc,
                                    swizzle_expand_allowed,
                                ) != 0
                                {
                                    current_block = 8095044651276874319;
                                    break;
                                }
                                if elem_type == FLECS_IDecs_script_template_ref_tID_
                                    && (*(*elem).value).type_0
                                        == FLECS_IDecs_script_template_ref_tID_
                                {
                                    let mut var_0: *const ecs_expr_variable_t = flecs_expr_template_ref_var(
                                        (*elem).value,
                                    );
                                    let mut v: *mut ecs_script_eval_visitor_t = (if !desc
                                        .is_null()
                                    {
                                        (*desc).script_visitor
                                    } else {
                                        NULL
                                    }) as *mut ecs_script_eval_visitor_t;
                                    let mut value_interface: ecs_entity_t = if !var_0.is_null()
                                        && !v.is_null()
                                    {
                                        flecs_script_template_member_interface(
                                            (*v).template,
                                            (*var_0).sp,
                                        )
                                    } else {
                                        0 as ecs_entity_t
                                    };
                                    let mut member_interface: ecs_entity_t = flecs_script_template_prop_interface(
                                        (*script).world,
                                        (*cur).scope[(*cur).depth as usize].type_0,
                                        ecs_meta_get_member(cur),
                                    );
                                    let mut expected: *const ::core::ffi::c_char = if value_interface
                                        != 0 && member_interface != 0
                                    {
                                        flecs_script_template_interface_error(
                                            (*script).world,
                                            value_interface,
                                            member_interface,
                                        )
                                    } else {
                                        ::core::ptr::null::<::core::ffi::c_char>()
                                    };
                                    if !expected.is_null() {
                                        flecs_expr_visit_error_(
                                            script,
                                            (*elem).value as *const ::core::ffi::c_void,
                                            b"'%s' passed to template prop '%s' is not %s\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            (*var_0).name,
                                            ecs_meta_get_member(cur),
                                            expected,
                                        );
                                        current_block = 8095044651276874319;
                                        break;
                                    }
                                }
                                let mut value_type: ecs_entity_t = (*(*elem).value).type_0;
                                if value_type != elem_type
                                    && !flecs_expr_is_inline_array(
                                        (*script).world,
                                        cur,
                                        value_type,
                                        elem_type,
                                    )
                                {
                                    let mut single_value: bool = count == 1 as int32_t
                                        && !(*node).is_collection && (*elem).member.is_null()
                                        && (*elem).key.is_null();
                                    if single_value as ::core::ffi::c_int != 0
                                        && (value_type == type_0
                                            || flecs_struct_is_derived_from(
                                                (*script).world,
                                                value_type,
                                                type_0,
                                            ) as ::core::ffi::c_int != 0)
                                    {
                                        let mut value: *mut ecs_expr_node_t = (*elem).value;
                                        if flecs_expr_cast_to(script, &raw mut value, type_0) != 0 {
                                            current_block = 8095044651276874319;
                                            break;
                                        }
                                        (*elem).value = ::core::ptr::null_mut::<ecs_expr_node_t>();
                                        if ecs_meta_pop(cur) != 0 {
                                            current_block = 8095044651276874319;
                                            break;
                                        }
                                        flecs_expr_visit_free(script, node as *mut ecs_expr_node_t);
                                        *node_ptr = value;
                                        return 0 as ::core::ffi::c_int;
                                    } else if single_value as ::core::ffi::c_int != 0
                                        && ecs_has_id(
                                            (*script).world,
                                            value_type,
                                            FLECS_IDEcsStructID_ as ecs_id_t,
                                        ) as ::core::ffi::c_int != 0
                                        && !flecs_expr_explicit_cast_allowed(
                                            (*script).world,
                                            value_type,
                                            elem_type,
                                        )
                                    {
                                        flecs_expr_visit_error_(
                                            script,
                                            (*elem).value as *const ::core::ffi::c_void,
                                            b"cannot assign value of type %s to %s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_errstr(
                                                ecs_get_path_w_sep(
                                                    (*script).world,
                                                    0 as ecs_entity_t,
                                                    value_type,
                                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                ),
                                            ),
                                            flecs_errstr_1(
                                                ecs_get_path_w_sep(
                                                    (*script).world,
                                                    0 as ecs_entity_t,
                                                    type_0,
                                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                ),
                                            ),
                                        );
                                        current_block = 8095044651276874319;
                                        break;
                                    } else if flecs_expr_cast_to(
                                        script,
                                        &raw mut (*elem).value,
                                        elem_type,
                                    ) != 0
                                    {
                                        current_block = 8095044651276874319;
                                        break;
                                    }
                                }
                                if !is_dynamic {
                                    (*elem).offset = ecs_meta_get_ptr(cur) as uintptr_t;
                                }
                                let mut swizzle: *mut ecs_expr_swizzle_t = flecs_expr_expand_swizzle_get(
                                    (*elem).value,
                                );
                                if !swizzle.is_null() {
                                    let mut s: int32_t = 0;
                                    s = 1 as ::core::ffi::c_int as int32_t;
                                    while s < (*swizzle).count {
                                        if ecs_meta_next(cur) != 0 {
                                            current_block = 8095044651276874319;
                                            break 's_105;
                                        }
                                        s += 1;
                                    }
                                }
                            }
                            _ => {}
                        }
                        i += 1;
                    }
                }
                match current_block {
                    8095044651276874319 => {}
                    _ => {
                        (*node).node.type_0 = type_0;
                        if !(ecs_meta_pop(cur) != 0) {
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_unary_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_unary_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut type_0: ecs_entity_t = 0;
    let mut current_block: u64;
    if !(flecs_expr_visit_type_priv(script, &raw mut (*node).expr, cur, desc) != 0) {
        type_0 = FLECS_IDecs_bool_tID_;
        if (*node).operator as ::core::ffi::c_uint
            == EcsTokSub as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            type_0 = (*(*node).expr).type_0;
            if !flecs_expr_is_type_number(type_0) && type_0 != FLECS_IDecs_bool_tID_ {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"invalid operator - for type '%s'\0" as *const u8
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
                current_block = 1042694724396560881;
            } else {
                if type_0 == FLECS_IDecs_bool_tID_
                    || flecs_expr_is_type_unsigned_integer(type_0) as ::core::ffi::c_int
                        != 0
                {
                    type_0 = FLECS_IDecs_i64_tID_;
                }
                current_block = 10886091980245723256;
            }
        } else {
            current_block = 10886091980245723256;
        }
        match current_block {
            1042694724396560881 => {}
            _ => {
                (*node).node.type_0 = type_0;
                if !(flecs_expr_cast_to(script, &raw mut (*node).expr, type_0) != 0) {
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_binary_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_binary_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut check_type: ecs_entity_t = 0;
    let mut current_block: u64;
    let mut operand_type: ecs_entity_t = 0 as ecs_entity_t;
    let mut result_type: ecs_entity_t = 0 as ecs_entity_t;
    let mut vector_elem_count: int32_t = 0 as int32_t;
    let mut a: *mut ecs_allocator_t = &raw mut (*(script as *mut ecs_script_impl_t))
        .allocator;
    let mut operand_cur: *mut ecs_meta_cursor_t = flecs_balloc_w_dbg_info(
        flecs_allocator_get(
            a,
            ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t * 2 as ecs_size_t,
        ),
        b"ecs_meta_cursor_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_meta_cursor_t;
    *operand_cur = *cur;
    if (*operand_cur).valid {
        (*node).node.type_0 = ecs_meta_get_type(operand_cur);
        if (*node).node.type_0 == FLECS_IDecs_bool_tID_ {
            memset(
                operand_cur as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t as size_t,
            );
        }
    }
    *operand_cur.offset(1 as ::core::ffi::c_int as isize) = *operand_cur
        .offset(0 as ::core::ffi::c_int as isize);
    if !(flecs_expr_visit_type_priv(script, &raw mut (*node).left, operand_cur, desc)
        != 0)
    {
        if (*node).right.is_null() {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"invalid binary expression\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            if (*(*node).right).kind as ::core::ffi::c_uint
                == EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
                && !(ecs_get_id(
                    (*script).world,
                    (*(*node).left).type_0,
                    FLECS_IDEcsEnumID_ as ecs_id_t,
                ) as *const EcsEnum)
                    .is_null()
            {
                flecs_expr_visit_type_cursor(
                    (*script).world,
                    operand_cur.offset(1 as ::core::ffi::c_int as isize)
                        as *mut ecs_meta_cursor_t,
                    (*(*node).left).type_0,
                );
            }
            if !(flecs_expr_visit_type_priv(
                script,
                &raw mut (*node).right,
                operand_cur.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ecs_meta_cursor_t,
                desc,
            ) != 0)
            {
                if !(flecs_expr_type_for_operator(
                    script,
                    node as *mut ecs_expr_node_t,
                    (*node).node.type_0,
                    (*node).left,
                    (*node).right,
                    (*node).operator,
                    &raw mut operand_type,
                    &raw mut result_type,
                    &raw mut vector_elem_count,
                ) != 0)
                {
                    check_type = operand_type;
                    if vector_elem_count == 0
                        && (*node).operator as ::core::ffi::c_uint
                            != EcsTokGt as ::core::ffi::c_int as ::core::ffi::c_uint
                        && (*node).operator as ::core::ffi::c_uint
                            != EcsTokGtEq as ::core::ffi::c_int as ::core::ffi::c_uint
                        && (*node).operator as ::core::ffi::c_uint
                            != EcsTokLt as ::core::ffi::c_int as ::core::ffi::c_uint
                        && (*node).operator as ::core::ffi::c_uint
                            != EcsTokLtEq as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        check_type = result_type;
                    }
                    if !flecs_expr_oper_valid_for_type(
                        (*script).world,
                        check_type,
                        (*node).operator,
                    ) {
                        flecs_expr_visit_error_(
                            script,
                            node as *const ::core::ffi::c_void,
                            b"invalid operator %s for type '%s'\0" as *const u8
                                as *const ::core::ffi::c_char,
                            flecs_token_str((*node).operator),
                            flecs_errstr(
                                ecs_get_path_w_sep(
                                    (*script).world,
                                    0 as ecs_entity_t,
                                    check_type,
                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                ),
                            ),
                        );
                    } else {
                        if vector_elem_count == 0 {
                            if flecs_expr_cast_to(
                                script,
                                &raw mut (*node).left,
                                operand_type,
                            ) != 0
                            {
                                current_block = 2817278941362676943;
                            } else {
                                (*node).vector_type = 0 as ecs_entity_t;
                                (*node).vector_count = 0 as ::core::ffi::c_int as int32_t;
                                current_block = 14763689060501151050;
                            }
                        } else {
                            (*node).vector_type = operand_type;
                            (*node).vector_count = vector_elem_count;
                            current_block = 14763689060501151050;
                        }
                        match current_block {
                            2817278941362676943 => {}
                            _ => {
                                if !((vector_elem_count == 0
                                    || (*(*node).right).type_0 != (*(*node).left).type_0)
                                    && flecs_expr_cast_to(
                                        script,
                                        &raw mut (*node).right,
                                        operand_type,
                                    ) != 0)
                                {
                                    (*node).node.type_0 = result_type;
                                    flecs_bfree_w_dbg_info(
                                        if !operand_cur.is_null() {
                                            flecs_allocator_get(
                                                a,
                                                ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t
                                                    * 2 as ecs_size_t,
                                            )
                                        } else {
                                            ::core::ptr::null_mut::<ecs_block_allocator_t>()
                                        },
                                        operand_cur as *mut ::core::ffi::c_void,
                                        b"ecs_meta_cursor_t\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    return 0 as ::core::ffi::c_int;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    flecs_bfree_w_dbg_info(
        if !operand_cur.is_null() {
            flecs_allocator_get(
                a,
                ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t
                    * 2 as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        operand_cur as *mut ::core::ffi::c_void,
        b"ecs_meta_cursor_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_constant_identifier_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_identifier_t,
) -> ::core::ffi::c_int {
    let mut result: *mut ecs_expr_value_node_t = flecs_expr_value_from(
        script,
        node as *mut ecs_expr_node_t,
        (*node).node.type_0,
    );
    let mut expr_cur: ecs_meta_cursor_t = ecs_meta_cursor(
        (*script).world,
        (*node).node.type_0,
        &raw mut (*result).storage.u64_0 as *mut ::core::ffi::c_void,
    );
    if ecs_meta_set_string(&raw mut expr_cur, (*node).value) != 0 {
        flecs_expr_visit_free(script, result as *mut ecs_expr_node_t);
        return -(1 as ::core::ffi::c_int);
    } else {
        (*result).ptr = &raw mut (*result).storage.u64_0 as *mut ::core::ffi::c_void;
        (*node).expr = result as *mut ecs_expr_node_t;
        return 0 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn flecs_expr_is_entity_type(
    mut world: *mut ecs_world_t,
    mut type_0: ecs_entity_t,
    mut is_opaque: *mut bool,
) -> bool {
    *is_opaque = false_0 != 0;
    if type_0 == FLECS_IDecs_entity_tID_ || type_0 == FLECS_IDecs_id_tID_ {
        return true_0 != 0;
    }
    let mut p: *const EcsPrimitive = ecs_get_id(
        world,
        type_0,
        FLECS_IDEcsPrimitiveID_ as ecs_id_t,
    ) as *const EcsPrimitive;
    if !p.is_null() {
        return (*p).kind as ::core::ffi::c_uint
            == EcsEntity as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*p).kind as ::core::ffi::c_uint
                == EcsId as ::core::ffi::c_int as ::core::ffi::c_uint;
    }
    let mut o: *const EcsOpaque = ecs_get_id(
        world,
        type_0,
        FLECS_IDEcsOpaqueID_ as ecs_id_t,
    ) as *const EcsOpaque;
    if !o.is_null() {
        *is_opaque = true_0 != 0;
        let mut dummy: bool = false;
        return flecs_expr_is_entity_type(world, (*o).as_type, &raw mut dummy);
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_expr_identifier_variable_member_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_identifier_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut swizzle_expand_allowed: bool,
) -> ::core::ffi::c_int {
    let mut member_sep: *mut ::core::ffi::c_char = strchr((*node).value, '.' as i32);
    while !member_sep.is_null() {
        if member_sep != (*node).value as *mut ::core::ffi::c_char
            && *member_sep.offset(-(1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int == '\\' as i32
        {
            member_sep = strchr(
                member_sep.offset(1 as ::core::ffi::c_int as isize),
                '.' as i32,
            );
        } else {
            *member_sep.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                as ::core::ffi::c_char;
            let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
                kind: FlecsScriptSymbolNone,
                entity: 0,
                slot: 0,
                sp: 0,
            };
            if flecs_script_symbol_lookup(
                script,
                desc,
                0 as ecs_entity_t,
                (*node).value,
                FlecsScriptLookupAll as ::core::ffi::c_int as ecs_flags32_t,
                &raw mut symbol,
            ) == 0
            {
                if symbol.kind as ::core::ffi::c_uint
                    == FlecsScriptSymbolVariable as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    break;
                }
                if symbol.kind as ::core::ffi::c_uint
                    == FlecsScriptSymbolGlobalVariable as ::core::ffi::c_int
                        as ::core::ffi::c_uint && symbol.entity != 0
                    && !flecs_script_global_var_get(
                            (*script).world,
                            symbol.entity,
                            ::core::ptr::null_mut::<ecs_id_t>(),
                        )
                        .ptr
                        .is_null()
                {
                    break;
                }
            }
            *member_sep.offset(0 as ::core::ffi::c_int as isize) = '.' as i32
                as ::core::ffi::c_char;
            member_sep = strchr(
                member_sep.offset(1 as ::core::ffi::c_int as isize),
                '.' as i32,
            );
        }
    }
    if member_sep.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    let mut var_name: *mut ::core::ffi::c_char = flecs_strdup(
        &raw mut (*(script as *mut ecs_script_impl_t)).allocator,
        (*node).value,
    );
    *member_sep.offset(0 as ::core::ffi::c_int as isize) = '.' as i32
        as ::core::ffi::c_char;
    let mut var_node: *mut ecs_expr_variable_t = flecs_expr_variable_from(
        script,
        node as *mut ecs_expr_node_t,
        var_name,
    );
    (*var_node).owns_name = true_0 != 0;
    let mut member_node: *mut ecs_expr_member_t = flecs_expr_member_from(
        script,
        var_node as *mut ecs_expr_node_t,
        member_sep.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
    );
    (*node).expr = member_node as *mut ecs_expr_node_t;
    if flecs_expr_visit_type_ex(
        script,
        &raw mut (*node).expr,
        cur,
        desc,
        swizzle_expand_allowed,
    ) != 0
    {
        flecs_expr_visit_free(script, (*node).expr);
        (*node).expr = ::core::ptr::null_mut::<ecs_expr_node_t>();
        return -(1 as ::core::ffi::c_int);
    } else {
        (*node).node.type_0 = (*(*node).expr).type_0;
        return 0 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn flecs_expr_parent_member_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_identifier_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (*desc).script_visitor
        as *mut ecs_script_eval_visitor_t;
    let mut template: *mut ecs_script_template_t = if !v.is_null() {
        (*v).template
    } else {
        ::core::ptr::null_mut::<ecs_script_template_t>()
    };
    if template.is_null() || (*template).parent_type == 0 {
        return 1 as ::core::ffi::c_int;
    }
    let mut name: *const ::core::ffi::c_char = (*node).value;
    let mut qualified: bool = strncmp(
        name,
        b"parent.\0" as *const u8 as *const ::core::ffi::c_char,
        7 as ::core::ffi::c_int as size_t,
    ) == 0;
    if qualified {
        name = name.offset(7 as ::core::ffi::c_int as isize);
    } else {
        let mut dot: *const ::core::ffi::c_char = strchr(name, '.' as i32);
        if !dot.is_null() {
            let mut root: *mut ::core::ffi::c_char = flecs_strdup(
                &raw mut (*(script as *mut ecs_script_impl_t)).allocator,
                name,
            );
            *root.offset(dot.offset_from(name) as ::core::ffi::c_long as isize) = '\0'
                as i32 as ::core::ffi::c_char;
            let mut masked: bool = !ecs_script_vars_lookup((*desc).vars, root).is_null();
            *root.offset(dot.offset_from(name) as ::core::ffi::c_long as isize) = '.'
                as i32 as ::core::ffi::c_char;
            flecs_strfree(
                &raw mut (*(script as *mut ecs_script_impl_t)).allocator,
                root,
            );
            if masked {
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    let mut component: ecs_entity_t = 0 as ecs_entity_t;
    if flecs_script_template_parent_member(
            (*script).world,
            template,
            name,
            &raw mut component,
        )
        .is_null()
    {
        return 1 as ::core::ffi::c_int;
    }
    let mut parent: *mut ecs_expr_variable_t = flecs_expr_variable_from(
        script,
        &raw mut (*node).node,
        b"#parent\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*parent).sp = (*template).parent_sp;
    (*parent).node.type_0 = FLECS_IDecs_entity_tID_;
    (*parent).node.type_info = ecs_get_type_info(
        (*script).world,
        (*parent).node.type_0 as ecs_id_t,
    );
    let mut ref_0: *mut ecs_expr_element_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*(script as *mut ecs_script_impl_t)).allocator,
            ::core::mem::size_of::<ecs_expr_element_t>() as ecs_size_t,
        ),
        b"ecs_expr_element_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_expr_element_t;
    (*ref_0).node.kind = EcsExprComponent;
    (*ref_0).node.alloc_size = ::core::mem::size_of::<ecs_expr_element_t>()
        as ecs_size_t;
    (*ref_0).node.pos = (*node).node.pos;
    (*ref_0).node.end = (*node).node.end;
    (*ref_0).node.type_0 = component;
    (*ref_0).left = &raw mut (*parent).node;
    let mut index: *mut ecs_expr_value_node_t = flecs_expr_value_from(
        script,
        &raw mut (*node).node,
        FLECS_IDecs_entity_tID_,
    );
    (*index).storage.entity = component;
    (*ref_0).index = &raw mut (*index).node;
    (*node).expr = &raw mut (*(flecs_expr_member_from
        as unsafe extern "C" fn(
            *mut ecs_script_t,
            *mut ecs_expr_node_t,
            *const ::core::ffi::c_char,
        ) -> *mut ecs_expr_member_t)(script, &raw mut (*ref_0).node, name))
        .node;
    if flecs_expr_visit_type_priv(script, &raw mut (*node).expr, cur, desc) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*node).node.type_0 = (*(*node).expr).type_0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_identifier_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_identifier_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut swizzle_expand_allowed: bool,
) -> ::core::ffi::c_int {
    let mut var_member_result: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut world: *mut ecs_world_t = (*script).world;
    if !(*node).expr.is_null() {
        flecs_expr_visit_free(script, (*node).expr);
        (*node).expr = ::core::ptr::null_mut::<ecs_expr_node_t>();
    }
    (*node).symbol = -(1 as ::core::ffi::c_int) as int32_t;
    let mut type_0: ecs_entity_t = (*node).node.type_0;
    if (*cur).valid {
        type_0 = ecs_meta_get_type(cur);
    }
    let mut type_ptr: *const EcsType = ::core::ptr::null::<EcsType>();
    if type_0 != 0 {
        type_ptr = ecs_get_id(world, type_0, FLECS_IDEcsTypeID_ as ecs_id_t)
            as *const EcsType;
        if type_ptr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"type_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1763 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !type_ptr.is_null() {} else {
                __assert_fail(
                    b"type_ptr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1763 as ::core::ffi::c_uint,
                    b"int flecs_expr_identifier_visit_type(ecs_script_t *, ecs_expr_identifier_t *, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    if !type_ptr.is_null()
        && ((*type_ptr).kind as ::core::ffi::c_uint
            == EcsEnumType as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*type_ptr).kind as ::core::ffi::c_uint
                == EcsBitmaskType as ::core::ffi::c_int as ::core::ffi::c_uint)
        && ecs_lookup_child(world, type_0, (*node).value) != 0 as ecs_entity_t
    {
        (*node).node.type_0 = type_0;
        return flecs_expr_constant_identifier_visit_type(script, node);
    }
    let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: 0,
        sp: 0,
    };
    let mut lookup_result: ::core::ffi::c_int = flecs_script_symbol_lookup(
        script,
        desc,
        0 as ecs_entity_t,
        (*node).value,
        FlecsScriptLookupAll as ::core::ffi::c_int as ecs_flags32_t,
        &raw mut symbol,
    );
    if lookup_result == 0
        && symbol.kind as ::core::ffi::c_uint
            == FlecsScriptSymbolVariable as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut var: *mut ecs_script_var_t = ecs_script_vars_from_sp(
            (*desc).vars,
            symbol.sp,
        );
        let mut var_node: *mut ecs_expr_variable_t = flecs_expr_variable_from(
            script,
            node as *mut ecs_expr_node_t,
            (*node).value,
        );
        (*var_node).sp = symbol.sp;
        (*node).expr = var_node as *mut ecs_expr_node_t;
        (*node).node.type_0 = (*var).value.type_0;
        return flecs_expr_visit_type_priv(script, &raw mut (*node).expr, cur, desc);
    }
    let mut parent_result: ::core::ffi::c_int = flecs_expr_parent_member_visit_type(
        script,
        node,
        cur,
        desc,
    );
    if parent_result != 1 as ::core::ffi::c_int {
        return parent_result;
    }
    if lookup_result == 0
        || strcmp((*node).value, b"#0\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        let mut e: ecs_entity_t = symbol.entity;
        if e == EcsAny {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"cannot use anonymous entity as value\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            let mut is_slot: bool = symbol.kind as ::core::ffi::c_uint
                == FlecsScriptSymbolEntitySlot as ::core::ffi::c_int
                    as ::core::ffi::c_uint;
            let mut global: ecs_value_t = ecs_value_t {
                type_0: 0 as ecs_entity_t,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            if e != 0 && !is_slot {
                global = flecs_script_global_var_get(
                    world,
                    e,
                    ::core::ptr::null_mut::<ecs_id_t>(),
                );
            }
            if !global.ptr.is_null() {
                let mut var_node_0: *mut ecs_expr_variable_t = flecs_expr_variable_from(
                    script,
                    node as *mut ecs_expr_node_t,
                    (*node).value,
                );
                (*node).expr = var_node_0 as *mut ecs_expr_node_t;
                (*node).node.type_0 = global.type_0;
                return flecs_expr_visit_type_priv(
                    script,
                    &raw mut (*node).expr,
                    cur,
                    desc,
                );
            }
            let mut is_opaque: bool = false_0 != 0;
            if type_0 == 0 || type_0 == FLECS_IDecs_value_tID_ {
                type_0 = FLECS_IDecs_entity_tID_;
                current_block = 4090602189656566074;
            } else if !flecs_expr_is_entity_type(world, type_0, &raw mut is_opaque) {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"cannot cast identifier '%s' to %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*node).value,
                    flecs_errstr(
                        ecs_get_path_w_sep(
                            world,
                            0 as ecs_entity_t,
                            type_0,
                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        ),
                    ),
                );
                current_block = 15284878376578659639;
            } else {
                current_block = 4090602189656566074;
            }
            match current_block {
                15284878376578659639 => {}
                _ => {
                    (*node).node.type_0 = type_0;
                    if is_slot {
                        (*node).symbol = symbol.slot;
                        return 0 as ::core::ffi::c_int;
                    }
                    let mut result: *mut ecs_expr_value_node_t = flecs_expr_value_from(
                        script,
                        node as *mut ecs_expr_node_t,
                        type_0,
                    );
                    if !is_opaque {
                        (*result).storage.entity = e;
                        (*result).ptr = &raw mut (*result).storage.entity
                            as *mut ::core::ffi::c_void;
                        current_block = 6476622998065200121;
                    } else {
                        (*result).ptr = ecs_ptr_new_w_type_info(
                            world,
                            (*result).node.type_info,
                        );
                        flecs_type_info_claim((*result).node.type_info);
                        let mut expr_cur: ecs_meta_cursor_t = ecs_meta_cursor(
                            world,
                            type_0,
                            (*result).ptr,
                        );
                        if ecs_meta_set_entity(&raw mut expr_cur, e) != 0 {
                            flecs_expr_visit_free(
                                script,
                                result as *mut ecs_expr_node_t,
                            );
                            current_block = 15284878376578659639;
                        } else {
                            current_block = 6476622998065200121;
                        }
                    }
                    match current_block {
                        15284878376578659639 => {}
                        _ => {
                            (*node).expr = result as *mut ecs_expr_node_t;
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
    } else {
        var_member_result = flecs_expr_identifier_variable_member_visit_type(
            script,
            node,
            cur,
            desc,
            swizzle_expand_allowed,
        );
        if var_member_result != 1 as ::core::ffi::c_int {
            return var_member_result;
        }
        if !(*desc).allow_unresolved_identifiers
            || flecs_expr_is_skipped_var(script, desc, (*node).value)
                as ::core::ffi::c_int != 0
        {
            if !flecs_expr_unresolved_ref(
                script,
                desc,
                node as *mut ecs_expr_node_t,
                (*node).value,
                FlecsScriptUnresolvedEntity,
            ) {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"unresolved identifier '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*node).value,
                );
            }
        } else {
            (*node).node.type_0 = FLECS_IDecs_entity_tID_;
            return 0 as ::core::ffi::c_int;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_global_variable_resolve(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_variable_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut global: ecs_entity_t = 0;
    let mut component: ecs_id_t = 0;
    let mut value: ecs_value_t = ecs_value_t {
        type_0: 0,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut world: *mut ecs_world_t = (*script).world;
    let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: 0,
        sp: 0,
    };
    if flecs_script_symbol_lookup(
        script,
        desc,
        0 as ecs_entity_t,
        (*node).name,
        FlecsScriptLookupAll as ::core::ffi::c_int as ecs_flags32_t,
        &raw mut symbol,
    ) != 0
        || symbol.kind as ::core::ffi::c_uint
            != FlecsScriptSymbolGlobalVariable as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        if !flecs_expr_unresolved_ref(
            script,
            desc,
            node as *mut ecs_expr_node_t,
            (*node).name,
            FlecsScriptUnresolvedVariable,
        ) {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"unresolved variable '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                (*node).name,
            );
        }
    } else {
        global = symbol.entity;
        component = 0 as ecs_id_t;
        value = flecs_script_global_var_get(world, global, &raw mut component);
        if value.ptr.is_null() {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"entity '%s' is not a variable\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).name,
            );
        } else {
            (*node).node.kind = EcsExprGlobalVariable;
            (*node).node.type_0 = value.type_0;
            (*node).global = global;
            (*node).global_component = component;
            return 0 as ::core::ffi::c_int;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_variable_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_variable_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
        kind: FlecsScriptSymbolNone,
        entity: 0,
        slot: 0,
        sp: 0,
    };
    if flecs_script_symbol_lookup(
        script,
        desc,
        0 as ecs_entity_t,
        (*node).name,
        FlecsScriptLookupVariable as ::core::ffi::c_int as ecs_flags32_t,
        &raw mut symbol,
    ) == 0
    {
        let mut var: *mut ecs_script_var_t = ecs_script_vars_from_sp(
            (*desc).vars,
            symbol.sp,
        );
        (*node).sp = symbol.sp;
        (*node).node.type_0 = (*var).value.type_0;
        if (*node).node.type_0 == 0 {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"variable '%s' is not initialized\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).name,
            );
            current_block = 1559276419891916495;
        } else {
            current_block = 7351195479953500246;
        }
    } else if flecs_expr_global_variable_resolve(script, node, desc) != 0 {
        current_block = 1559276419891916495;
    } else {
        current_block = 7351195479953500246;
    }
    match current_block {
        1559276419891916495 => return -(1 as ::core::ffi::c_int),
        _ => return 0 as ::core::ffi::c_int,
    };
}
unsafe extern "C" fn flecs_expr_arguments_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_initializer_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut func_data: *const ecs_script_function_t,
    mut vector_type_out: *mut ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut params: *mut ecs_script_parameter_t = ecs_vec_first(
        &raw const (*func_data).params,
    ) as *mut ecs_script_parameter_t;
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*node).elements,
    ) as *mut ecs_expr_initializer_element_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).elements);
    let mut vector_type: ecs_entity_t = 0 as ecs_entity_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(i < count) {
            current_block = 11932355480408055363;
            break;
        }
        let mut elem: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
            as *mut ecs_expr_initializer_element_t;
        if (*elem).value.is_null() {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"missing value for function argument\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            current_block = 11144852488415783504;
            break;
        } else {
            let mut argtype: ecs_entity_t = (*params.offset(i as isize)).type_0;
            if argtype != EcsScriptVectorType {
                let mut cur: ecs_meta_cursor_t = ecs_meta_cursor(
                    (*script).world,
                    argtype,
                    NULL,
                );
                if flecs_expr_visit_type_priv(
                    script,
                    &raw mut (*elem).value,
                    &raw mut cur,
                    desc,
                ) != 0
                {
                    current_block = 11144852488415783504;
                    break;
                }
            } else {
                let mut cur_0: ecs_meta_cursor_t = ecs_meta_cursor_t {
                    world: ::core::ptr::null::<ecs_world_t>(),
                    scope: [ecs_meta_scope_t {
                        type_0: 0,
                        ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                        ops_count: 0,
                        ops_cur: 0,
                        prev_depth: 0,
                        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        opaque: ::core::ptr::null::<EcsOpaque>(),
                        members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                        is_collection: false,
                        is_map: false,
                        is_value: false,
                        is_empty_scope: false,
                        is_moved_scope: false,
                        elem: 0,
                        elem_count: 0,
                    }; 32],
                    depth: 0,
                    valid: false,
                    is_primitive_scope: false,
                    lookup_action: None,
                    lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                };
                memset(
                    &raw mut cur_0 as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t as size_t,
                );
                if flecs_expr_visit_type_priv(
                    script,
                    &raw mut (*elem).value,
                    &raw mut cur_0,
                    desc,
                ) != 0
                {
                    current_block = 11144852488415783504;
                    break;
                }
                if vector_type == 0 {
                    vector_type = (*(*elem).value).type_0;
                }
                argtype = vector_type;
                let mut p: *const EcsPrimitive = ecs_get_id(
                    (*script).world,
                    argtype,
                    FLECS_IDEcsPrimitiveID_ as ecs_id_t,
                ) as *const EcsPrimitive;
                if !p.is_null() {
                    if (*func_data).vector_callbacks[(*p).kind as usize].is_none() {
                        if (*func_data)
                            .vector_callbacks[EcsF64 as ::core::ffi::c_int as usize]
                            .is_some()
                        {
                            argtype = FLECS_IDecs_f64_tID_;
                            vector_type = argtype;
                        } else if (*func_data)
                            .vector_callbacks[EcsI64 as ::core::ffi::c_int as usize]
                            .is_some()
                        {
                            argtype = FLECS_IDecs_i64_tID_;
                            vector_type = argtype;
                        } else if (*func_data)
                            .vector_callbacks[EcsU64 as ::core::ffi::c_int as usize]
                            .is_some()
                        {
                            argtype = FLECS_IDecs_u64_tID_;
                            vector_type = argtype;
                        }
                    }
                }
            }
            if flecs_expr_cast_to(script, &raw mut (*elem).value, argtype) != 0 {
                current_block = 11144852488415783504;
                break;
            }
            i += 1;
        }
    }
    match current_block {
        11144852488415783504 => return -(1 as ::core::ffi::c_int),
        _ => {
            *vector_type_out = vector_type;
            return 0 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn flecs_expr_populate_vector_calldata(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_function_t,
    mut func_data: *const ecs_script_function_t,
    mut vector_type: ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = (*script).world;
    let mut type_0: *const EcsType = ecs_get_id(
        world,
        vector_type,
        FLECS_IDEcsTypeID_ as ecs_id_t,
    ) as *const EcsType;
    if type_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"type != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2044 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !type_0.is_null() {} else {
            __assert_fail(
                b"type != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2044 as ::core::ffi::c_uint,
                b"int flecs_expr_populate_vector_calldata(ecs_script_t *, ecs_expr_function_t *, const struct ecs_script_function_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut elem_type: ecs_entity_t = vector_type;
    let mut count: int32_t = 1 as int32_t;
    match (*type_0).kind as ::core::ffi::c_uint {
        0 => {}
        3 => {
            count = flecs_script_get_vector_type_data(
                world,
                vector_type,
                &raw mut elem_type,
            );
            if count == 0 {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"type '%s' cannot be passed to vector argument of function '%s': all its members must be of the same primitive type\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    flecs_errstr(
                        ecs_get_path_w_sep(
                            world,
                            0 as ecs_entity_t,
                            vector_type,
                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        ),
                    ),
                    (*node).function_name,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        4 => {
            let mut array: *const EcsArray = ecs_get_id(
                world,
                vector_type,
                FLECS_IDEcsArrayID_ as ecs_id_t,
            ) as *const EcsArray;
            elem_type = (*array).type_0;
            count = (*array).count;
        }
        5 => {
            elem_type = (*(ecs_get_id(
                world,
                vector_type,
                FLECS_IDEcsVectorID_ as ecs_id_t,
            ) as *const EcsVector))
                .type_0;
            count = -(1 as ::core::ffi::c_int) as int32_t;
        }
        _ => {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"type '%s' cannot be passed to vector argument of function '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                flecs_errstr(
                    ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        vector_type,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
                (*node).function_name,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut ptype: *const EcsPrimitive = ecs_get_id(
        world,
        elem_type,
        FLECS_IDEcsPrimitiveID_ as ecs_id_t,
    ) as *const EcsPrimitive;
    if ptype.is_null() {
        flecs_expr_visit_error_(
            script,
            node as *const ::core::ffi::c_void,
            b"type '%s' cannot be passed to vector argument of function '%s': (member) type '%s' is not a primitive type\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    vector_type,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
            (*node).function_name,
            flecs_errstr_1(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    elem_type,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut cb: ecs_vector_function_callback_t = (*func_data)
        .vector_callbacks[(*ptype).kind as usize];
    if cb.is_none() {
        flecs_expr_visit_error_(
            script,
            node as *const ::core::ffi::c_void,
            b"function '%s' does not implement matching vector operation for type '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*node).function_name,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    elem_type,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*node).calldata.is.vector_callback = cb;
    (*node).calldata.vector_elem_count = count;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_template_ref_var(
    mut left: *const ecs_expr_node_t,
) -> *const ecs_expr_variable_t {
    if left.is_null() || (*left).type_0 != FLECS_IDecs_script_template_ref_tID_ {
        return ::core::ptr::null::<ecs_expr_variable_t>();
    }
    if (*left).kind as ::core::ffi::c_uint
        == EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        left = (*(left as *const ecs_expr_identifier_t)).expr;
    }
    if !left.is_null()
        && (*left).kind as ::core::ffi::c_uint
            == EcsExprVariable as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return left as *const ecs_expr_variable_t;
    }
    return ::core::ptr::null::<ecs_expr_variable_t>();
}
unsafe extern "C" fn flecs_expr_template_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_function_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut target: ecs_entity_t = 0;
    let mut is_ref: bool = false;
    let mut ti: *const ecs_type_info_t = ::core::ptr::null::<ecs_type_info_t>();
    let mut args: *mut ecs_expr_initializer_t = ::core::ptr::null_mut::<
        ecs_expr_initializer_t,
    >();
    let mut i: int32_t = 0;
    let mut count: int32_t = 0;
    let mut st: *const EcsStruct = ::core::ptr::null::<EcsStruct>();
    let mut member_count: int32_t = 0;
    let mut members: *const ecs_member_t = ::core::ptr::null::<ecs_member_t>();
    let mut positional: int32_t = 0;
    let mut elems: *mut ecs_expr_initializer_element_t = ::core::ptr::null_mut::<
        ecs_expr_initializer_element_t,
    >();
    let mut args_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
        world: ::core::ptr::null::<ecs_world_t>(),
        scope: [ecs_meta_scope_t {
            type_0: 0,
            ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
            ops_count: 0,
            ops_cur: 0,
            prev_depth: 0,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            opaque: ::core::ptr::null::<EcsOpaque>(),
            members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
            is_collection: false,
            is_map: false,
            is_value: false,
            is_empty_scope: false,
            is_moved_scope: false,
            elem: 0,
            elem_count: 0,
        }; 32],
        depth: 0,
        valid: false,
        is_primitive_scope: false,
        lookup_action: None,
        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut current_block: u64;
    let mut world: *mut ecs_world_t = (*script).world;
    let mut tmpl: ecs_entity_t = 0 as ecs_entity_t;
    let mut var: *const ecs_expr_variable_t = flecs_expr_template_ref_var((*node).left);
    if !var.is_null() {
        let mut v: *mut ecs_script_eval_visitor_t = (if !desc.is_null() {
            (*desc).script_visitor
        } else {
            NULL
        }) as *mut ecs_script_eval_visitor_t;
        tmpl = flecs_script_template_member_interface(
            if !v.is_null() {
                (*v).template
            } else {
                ::core::ptr::null_mut::<ecs_script_template_t>()
            },
            (*var).sp,
        );
        current_block = 3640593987805443782;
    } else {
        let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
            kind: FlecsScriptSymbolNone,
            entity: 0,
            slot: 0,
            sp: 0,
        };
        if flecs_script_symbol_lookup(
            script,
            desc,
            0 as ecs_entity_t,
            (*node).function_name,
            FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t,
            &raw mut symbol,
        ) != 0 || symbol.entity == 0
        {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"unresolved template identifier '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).function_name,
            );
            current_block = 9051467186237515839;
        } else {
            tmpl = symbol.entity;
            let mut tmpl_script: *const EcsScript = ecs_get_id(
                world,
                tmpl,
                FLECS_IDEcsScriptID_ as ecs_id_t,
            ) as *const EcsScript;
            if tmpl_script.is_null() || (*tmpl_script).template_.is_null() {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"'%s' is not a template\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*node).function_name,
                );
                current_block = 9051467186237515839;
            } else {
                current_block = 3640593987805443782;
            }
        }
    }
    match current_block {
        3640593987805443782 => {
            target = if (*cur).valid as ::core::ffi::c_int != 0 {
                ecs_meta_get_type(cur)
            } else {
                0 as ecs_entity_t
            };
            is_ref = !var.is_null() || target == FLECS_IDecs_script_template_ref_tID_;
            ti = if tmpl != 0 {
                ecs_get_type_info(world, tmpl as ecs_id_t)
            } else {
                ::core::ptr::null::<ecs_type_info_t>()
            };
            (*node).node.kind = EcsExprTemplate;
            (*node).calldata.function = tmpl;
            (*node).node.type_0 = if is_ref as ::core::ffi::c_int != 0 {
                FLECS_IDecs_script_template_ref_tID_
            } else {
                tmpl
            };
            args = (*node).args;
            if args.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"args != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    2166 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !args.is_null() {} else {
                    __assert_fail(
                        b"args != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2166 as ::core::ffi::c_uint,
                        b"int flecs_expr_template_visit_type(ecs_script_t *, ecs_expr_function_t *, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*args).is_partial = true_0 != 0;
            i = 0;
            count = ecs_vec_count(&raw mut (*args).elements);
            if count == 0 {
                if !is_ref && ti.is_null() {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"template '%s' has no props, cannot use as value\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*node).function_name,
                    );
                } else {
                    (*args).node.type_0 = tmpl;
                    (*args).node.type_info = ti;
                    return 0 as ::core::ffi::c_int;
                }
            } else if tmpl == 0 {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"cannot pass arguments to template prop '%s' without interface\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*node).function_name,
                );
            } else {
                st = ecs_get_id(world, tmpl, FLECS_IDEcsStructID_ as ecs_id_t)
                    as *const EcsStruct;
                member_count = if !st.is_null() {
                    ecs_vec_count(&raw const (*st).members)
                } else {
                    0 as int32_t
                };
                members = (if !st.is_null() {
                    ecs_vec_first(&raw const (*st).members)
                } else {
                    NULL
                }) as *const ecs_member_t;
                positional = 0 as int32_t;
                elems = ecs_vec_first(&raw mut (*args).elements)
                    as *mut ecs_expr_initializer_element_t;
                i = 0 as ::core::ffi::c_int as int32_t;
                loop {
                    if !(i < count) {
                        current_block = 14136749492126903395;
                        break;
                    }
                    let mut elem: *mut ecs_expr_initializer_element_t = elems
                        .offset(i as isize) as *mut ecs_expr_initializer_element_t;
                    if !(!(*elem).member.is_null() || !(*elem).key.is_null()) {
                        if positional >= member_count {
                            flecs_expr_visit_error_(
                                script,
                                node as *const ::core::ffi::c_void,
                                b"too many arguments for template '%s'\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*node).function_name,
                            );
                            current_block = 9051467186237515839;
                            break;
                        } else {
                            let fresh0 = positional;
                            positional = positional + 1;
                            (*elem).member = (*members.offset(fresh0 as isize)).name;
                        }
                    }
                    i += 1;
                }
                match current_block {
                    9051467186237515839 => {}
                    _ => {
                        args_cur = ecs_meta_cursor(world, tmpl, NULL);
                        if !(flecs_expr_visit_type_priv(
                            script,
                            &raw mut (*node).args as *mut *mut ecs_expr_node_t,
                            &raw mut args_cur,
                            desc,
                        ) != 0)
                        {
                            if !((*(*node).args).node.type_0 == tmpl) {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"node->args->node.type == tmpl\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    2216 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_0: {
                                if (*(*node).args).node.type_0 == tmpl {} else {
                                    __assert_fail(
                                        b"node->args->node.type == tmpl\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        2216 as ::core::ffi::c_uint,
                                        b"int flecs_expr_template_visit_type(ecs_script_t *, ecs_expr_function_t *, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_function_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_function_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = ::core::ptr::null_mut::<ecs_world_t>();
    let mut func_data: *const ecs_script_function_t = ::core::ptr::null::<
        ecs_script_function_t,
    >();
    let mut func: ecs_entity_t = 0;
    let mut count: int32_t = 0;
    let mut required: int32_t = 0;
    let mut vector_type: ecs_entity_t = 0;
    let mut current_block: u64;
    let mut is_method: bool = false_0 != 0;
    let mut is_split: bool = false_0 != 0;
    let mut last_elem: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut func_identifier: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut replaced_member: *mut ecs_expr_member_t = ::core::ptr::null_mut::<
        ecs_expr_member_t,
    >();
    if (*(*node).left).kind as ::core::ffi::c_uint
        == EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut ident: *mut ecs_expr_identifier_t = (*node).left
            as *mut ecs_expr_identifier_t;
        func_identifier = (*ident).value;
        last_elem = strrchr(func_identifier, '.' as i32);
        if !last_elem.is_null()
            && last_elem != (*ident).value as *mut ::core::ffi::c_char
            && *last_elem.offset(-(1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int != '\\' as i32
        {
            (*node).function_name = last_elem.offset(1 as ::core::ffi::c_int as isize);
            *last_elem.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                as ::core::ffi::c_char;
            is_method = true_0 != 0;
            is_split = true_0 != 0;
        } else {
            (*node).function_name = (*ident).value;
        }
    } else if (*(*node).left).kind as ::core::ffi::c_uint
        == EcsExprMember as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut member: *mut ecs_expr_member_t = (*node).left as *mut ecs_expr_member_t;
        last_elem = strrchr((*member).member_name, '.' as i32);
        if last_elem.is_null() {
            (*node).left = (*member).left;
            (*node).function_name = (*member).member_name;
            replaced_member = member;
        } else {
            (*node).function_name = last_elem.offset(1 as ::core::ffi::c_int as isize);
            *last_elem.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                as ::core::ffi::c_char;
            is_split = true_0 != 0;
        }
        is_method = true_0 != 0;
    }
    let mut target_cur: ecs_meta_cursor_t = *cur;
    memset(
        cur as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t as size_t,
    );
    if !(flecs_expr_visit_type_priv(script, &raw mut (*node).left, cur, desc) != 0) {
        if !is_method && !flecs_expr_template_ref_var((*node).left).is_null() {
            return flecs_expr_template_visit_type(
                script,
                node,
                &raw mut target_cur,
                desc,
            );
        }
        world = (*script).world;
        func_data = ::core::ptr::null::<ecs_script_function_t>();
        func = 0 as ecs_entity_t;
        if is_method {
            let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
                kind: FlecsScriptSymbolNone,
                entity: 0,
                slot: 0,
                sp: 0,
            };
            if flecs_script_symbol_lookup(
                script,
                desc,
                (*(*node).left).type_0,
                (*node).function_name,
                (FlecsScriptLookupEntity as ::core::ffi::c_int
                    | FlecsScriptLookupDynamic as ::core::ffi::c_int) as ecs_flags32_t,
                &raw mut symbol,
            ) == 0
            {
                func = symbol.entity;
            }
            if func == 0 {
                let mut type_0: *const EcsType = ecs_get_id(
                    world,
                    (*(*node).left).type_0,
                    FLECS_IDEcsTypeID_ as ecs_id_t,
                ) as *const EcsType;
                if !type_0.is_null()
                    && ((*type_0).kind as ::core::ffi::c_uint
                        == EcsArrayType as ::core::ffi::c_int as ::core::ffi::c_uint
                        || (*type_0).kind as ::core::ffi::c_uint
                            == EcsVectorType as ::core::ffi::c_int as ::core::ffi::c_uint
                        || (*type_0).kind as ::core::ffi::c_uint
                            == EcsMapType as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    let mut collection: ecs_entity_t = ecs_lookup(
                        world,
                        b"flecs.script.collection\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    func = ecs_lookup_child(world, collection, (*node).function_name);
                }
            }
            if func == 0 {
                if !func_identifier.is_null() {
                    is_method = false_0 != 0;
                    is_split = false_0 != 0;
                    *last_elem.offset(0 as ::core::ffi::c_int as isize) = '.' as i32
                        as ::core::ffi::c_char;
                    (*node).function_name = func_identifier;
                    current_block = 15318582453476611647;
                } else if flecs_expr_skip_unknown_unresolved_ref(
                    script,
                    desc,
                    node as *mut ecs_expr_node_t,
                    (*node).function_name,
                    FlecsScriptUnresolvedEntity,
                ) {
                    current_block = 4703214562094997640;
                } else {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"unresolved method identifier '%s' for type '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*node).function_name,
                        flecs_errstr(
                            ecs_get_path_w_sep(
                                world,
                                0 as ecs_entity_t,
                                (*(*node).left).type_0,
                                b".\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            ),
                        ),
                    );
                    current_block = 4703214562094997640;
                }
            } else {
                func_data = ecs_get_id(
                    world,
                    func,
                    FLECS_IDEcsScriptMethodID_ as ecs_id_t,
                ) as *const EcsScriptMethod as *const ecs_script_function_t;
                (*node).node.kind = EcsExprMethod;
                current_block = 15318582453476611647;
            }
        } else {
            current_block = 15318582453476611647;
        }
        match current_block {
            4703214562094997640 => {}
            _ => {
                if !is_method {
                    let mut symbol_0: flecs_script_symbol_t = flecs_script_symbol_t {
                        kind: FlecsScriptSymbolNone,
                        entity: 0,
                        slot: 0,
                        sp: 0,
                    };
                    if flecs_script_symbol_lookup(
                        script,
                        desc,
                        0 as ecs_entity_t,
                        (*node).function_name,
                        FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t,
                        &raw mut symbol_0,
                    ) != 0 || symbol_0.entity == 0
                    {
                        if !flecs_expr_skip_unknown_unresolved_ref(
                            script,
                            desc,
                            node as *mut ecs_expr_node_t,
                            (*node).function_name,
                            FlecsScriptUnresolvedEntity,
                        ) {
                            flecs_expr_visit_error_(
                                script,
                                node as *const ::core::ffi::c_void,
                                b"unresolved function identifier '%s'\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*node).function_name,
                            );
                        }
                        current_block = 4703214562094997640;
                    } else {
                        func = symbol_0.entity;
                        let mut tmpl_script: *const EcsScript = ecs_get_id(
                            world,
                            func,
                            FLECS_IDEcsScriptID_ as ecs_id_t,
                        ) as *const EcsScript;
                        if !tmpl_script.is_null() && !(*tmpl_script).template_.is_null()
                        {
                            return flecs_expr_template_visit_type(
                                script,
                                node,
                                &raw mut target_cur,
                                desc,
                            );
                        }
                        func_data = ecs_get_id(
                            world,
                            func,
                            FLECS_IDEcsScriptFunctionID_ as ecs_id_t,
                        ) as *const EcsScriptFunction as *const ecs_script_function_t;
                        current_block = 1724319918354933278;
                    }
                } else {
                    current_block = 1724319918354933278;
                }
                match current_block {
                    4703214562094997640 => {}
                    _ => {
                        if func_data.is_null() {
                            flecs_expr_visit_error_(
                                script,
                                node as *const ::core::ffi::c_void,
                                b"entity '%s' is not a valid method\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                flecs_errstr(
                                    ecs_get_path_w_sep(
                                        world,
                                        0 as ecs_entity_t,
                                        func,
                                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    ),
                                ),
                            );
                        } else {
                            (*node).node.type_0 = (*func_data).return_type;
                            (*node).calldata.function = func;
                            (*node).calldata.is.callback = (*func_data).callback;
                            (*node).calldata.async_callback = (*func_data)
                                .async_callback;
                            (*node).calldata.async_cancel = (*func_data).async_cancel;
                            (*node).calldata.ctx = (*func_data).ctx;
                            (*node).calldata.vector_elem_count = 0 as ::core::ffi::c_int
                                as int32_t;
                            if (*func_data).return_type == 0 {
                                flecs_expr_visit_error_(
                                    script,
                                    node as *const ::core::ffi::c_void,
                                    b"function '%s' does not return a value\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    flecs_errstr(
                                        ecs_get_path_w_sep(
                                            world,
                                            0 as ecs_entity_t,
                                            func,
                                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ),
                                    ),
                                );
                            } else {
                                count = ecs_vec_count(&raw mut (*(*node).args).elements);
                                required = flecs_script_function_required_params(func_data);
                                if count > ecs_vec_count(&raw const (*func_data).params)
                                    || count < required
                                {
                                    if required == ecs_vec_count(&raw const (*func_data).params)
                                    {
                                        flecs_expr_visit_error_(
                                            script,
                                            node as *const ::core::ffi::c_void,
                                            b"expected %d arguments, got %d\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            required,
                                            count,
                                        );
                                    } else {
                                        flecs_expr_visit_error_(
                                            script,
                                            node as *const ::core::ffi::c_void,
                                            b"expected %d to %d arguments, got %d\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            required,
                                            ecs_vec_count(&raw const (*func_data).params),
                                            count,
                                        );
                                    }
                                } else {
                                    vector_type = 0 as ecs_entity_t;
                                    if !(flecs_expr_arguments_visit_type(
                                        script,
                                        (*node).args,
                                        desc,
                                        func_data,
                                        &raw mut vector_type,
                                    ) != 0)
                                    {
                                        if vector_type != 0 {
                                            if (*node).node.type_0 == EcsScriptVectorType {
                                                (*node).node.type_0 = vector_type;
                                            }
                                            if flecs_expr_populate_vector_calldata(
                                                script,
                                                node,
                                                func_data,
                                                vector_type,
                                            ) != 0
                                            {
                                                current_block = 4703214562094997640;
                                            } else {
                                                current_block = 10007731352114176167;
                                            }
                                        } else {
                                            if !((*node).node.type_0 != EcsScriptVectorType) {
                                                ecs_assert_log_(
                                                    7 as int32_t,
                                                    b"node->node.type != EcsScriptVectorType\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    2422 as int32_t,
                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                );
                                                ecs_os_api.abort_.expect("non-null function pointer")();
                                            }
                                            '_c2rust_label: {
                                                if (*node).node.type_0 != EcsScriptVectorType {} else {
                                                    __assert_fail(
                                                        b"node->node.type != EcsScriptVectorType\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        2422 as ::core::ffi::c_uint,
                                                        b"int flecs_expr_function_visit_type(ecs_script_t *, ecs_expr_function_t *, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                    );
                                                }
                                            };
                                            current_block = 10007731352114176167;
                                        }
                                        match current_block {
                                            4703214562094997640 => {}
                                            _ => {
                                                if !replaced_member.is_null() {
                                                    (*replaced_member).left = ::core::ptr::null_mut::<
                                                        ecs_expr_node_t,
                                                    >();
                                                    flecs_expr_visit_free(
                                                        script,
                                                        replaced_member as *mut ecs_expr_node_t,
                                                    );
                                                }
                                                return 0 as ::core::ffi::c_int;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if is_split {
        *last_elem.offset(0 as ::core::ffi::c_int as isize) = '.' as i32
            as ::core::ffi::c_char;
    }
    if !replaced_member.is_null() {
        (*node).left = replaced_member as *mut ecs_expr_node_t;
        (*node).function_name = ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (*node).node.kind as ::core::ffi::c_uint
        == EcsExprMethod as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*node).node.kind = EcsExprFunction;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_member_try_swizzle(
    mut script: *mut ecs_script_t,
    mut node_ptr: *mut *mut ecs_expr_node_t,
    mut left_type: ecs_entity_t,
    mut target_type: ecs_entity_t,
    mut expand_dst: *const uint16_t,
) -> ::core::ffi::c_int {
    let mut node: *mut ecs_expr_member_t = *node_ptr as *mut ecs_expr_member_t;
    let mut world: *mut ecs_world_t = (*script).world;
    let mut elem_type: ecs_entity_t = 0 as ecs_entity_t;
    let mut i: int32_t = 0;
    let mut member_count: int32_t = flecs_script_get_vector_type_data(
        world,
        left_type,
        &raw mut elem_type,
    );
    if member_count == 0 {
        return 1 as ::core::ffi::c_int;
    }
    let mut stype: *const EcsStruct = ecs_get_id(
        world,
        left_type,
        FLECS_IDEcsStructID_ as ecs_id_t,
    ) as *const EcsStruct;
    let mut members: *mut ecs_member_t = ecs_vec_first(&raw const (*stype).members)
        as *mut ecs_member_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < member_count {
        if *(*members.offset(i as isize)).name.offset(0 as ::core::ffi::c_int as isize)
            == 0
            || *(*members.offset(i as isize))
                .name
                .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
        {
            return 1 as ::core::ffi::c_int;
        }
        i += 1;
    }
    let mut name: *const ::core::ffi::c_char = (*node).member_name;
    let mut swizzle_count: int32_t = strlen(name) as int32_t;
    if swizzle_count == 0 || swizzle_count > FLECS_EXPR_SWIZZLE_MAX as int32_t {
        return 1 as ::core::ffi::c_int;
    }
    let mut offsets: [uint16_t; 16] = [0; 16];
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < swizzle_count {
        let mut m: int32_t = 0;
        m = 0 as ::core::ffi::c_int as int32_t;
        while m < member_count {
            if *(*members.offset(m as isize))
                .name
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == *name.offset(i as isize) as ::core::ffi::c_int
            {
                break;
            }
            m += 1;
        }
        if m == member_count {
            return 1 as ::core::ffi::c_int;
        }
        offsets[i as usize] = flecs_ito_(
            ::core::mem::size_of::<uint16_t>() as size_t,
            flecs_signed_uint16_t__ != 0,
            (*members.offset(m as isize)).offset < 0 as int32_t,
            (*members.offset(m as isize)).offset as uint64_t,
            b"illegal conversion from value (members[m].offset) to type uint16_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as uint16_t;
        i += 1;
    }
    let mut result_type: ecs_entity_t = 0 as ecs_entity_t;
    let mut expand: bool = false_0 != 0;
    if target_type != 0 {
        let mut target_elem_type: ecs_entity_t = 0 as ecs_entity_t;
        let mut target_count: int32_t = flecs_script_get_vector_type_data(
            world,
            target_type,
            &raw mut target_elem_type,
        );
        if target_count == swizzle_count && target_elem_type == elem_type {
            result_type = target_type;
        } else if !expand_dst.is_null() && elem_type == target_type {
            result_type = target_type;
            expand = true_0 != 0;
        } else {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"swizzle '%s' of type '%s' is incompatible with type '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                name,
                flecs_errstr(
                    ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        left_type,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
                flecs_errstr_1(
                    ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        target_type,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
            );
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        if swizzle_count != member_count {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"cannot determine type for swizzle '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        result_type = left_type;
    }
    let mut eti: *const ecs_type_info_t = ecs_get_type_info(
        world,
        elem_type as ecs_id_t,
    );
    if eti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"eti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2525 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !eti.is_null() {} else {
            __assert_fail(
                b"eti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2525 as ::core::ffi::c_uint,
                b"int flecs_expr_member_try_swizzle(ecs_script_t *, ecs_expr_node_t **, ecs_entity_t, ecs_entity_t, const uint16_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut swizzle: *mut ecs_expr_swizzle_t = flecs_expr_swizzle_from(
        script,
        node as *mut ecs_expr_node_t,
        (*node).left,
        name,
    );
    (*swizzle).count = swizzle_count;
    (*swizzle).elem_size = (*eti).size;
    memcpy(
        &raw mut (*swizzle).src as *mut uint16_t as *mut ::core::ffi::c_void,
        &raw mut offsets as *mut uint16_t as *const ::core::ffi::c_void,
        (::core::mem::size_of::<uint16_t>() as ecs_size_t as size_t)
            .wrapping_mul(swizzle_count as size_t),
    );
    (*swizzle).node.type_0 = result_type;
    if expand {
        memcpy(
            &raw mut (*swizzle).dst as *mut uint16_t as *mut ::core::ffi::c_void,
            expand_dst as *const ::core::ffi::c_void,
            (::core::mem::size_of::<uint16_t>() as ecs_size_t as size_t)
                .wrapping_mul(swizzle_count as size_t),
        );
        (*swizzle).expand = true_0 != 0;
    }
    (*node).left = ::core::ptr::null_mut::<ecs_expr_node_t>();
    flecs_expr_visit_free(script, node as *mut ecs_expr_node_t);
    *node_ptr = swizzle as *mut ecs_expr_node_t;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_member_visit_type(
    mut script: *mut ecs_script_t,
    mut node_ptr: *mut *mut ecs_expr_node_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut swizzle_expand_allowed: bool,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = ::core::ptr::null_mut::<ecs_world_t>();
    let mut left_type: ecs_entity_t = 0;
    let mut type_0: *const EcsType = ::core::ptr::null::<EcsType>();
    let mut prev_log: ::core::ffi::c_int = 0;
    let mut member_type: *const EcsType = ::core::ptr::null::<EcsType>();
    let mut current_block: u64;
    let mut node: *mut ecs_expr_member_t = *node_ptr as *mut ecs_expr_member_t;
    let mut target_type: ecs_entity_t = 0 as ecs_entity_t;
    if !cur.is_null() && (*cur).valid as ::core::ffi::c_int != 0 {
        target_type = ecs_meta_get_type(cur);
    }
    let mut expand_dst: [uint16_t; 16] = [0; 16];
    let mut can_expand: bool = false_0 != 0;
    if swizzle_expand_allowed as ::core::ffi::c_int != 0 && !cur.is_null()
        && (*cur).valid as ::core::ffi::c_int != 0
    {
        can_expand = flecs_expr_member_swizzle_expand_hint(
            cur,
            (*node).member_name,
            &raw mut expand_dst as *mut uint16_t,
        );
    }
    if !(flecs_expr_visit_type_priv(script, &raw mut (*node).left, cur, desc) != 0) {
        world = (*script).world;
        left_type = (*(*node).left).type_0;
        if left_type == FLECS_IDecs_script_template_ref_tID_ {
            let mut var: *const ecs_expr_variable_t = flecs_expr_template_ref_var(
                (*node).left,
            );
            let mut v: *mut ecs_script_eval_visitor_t = (if !desc.is_null() {
                (*desc).script_visitor
            } else {
                NULL
            }) as *mut ecs_script_eval_visitor_t;
            let mut interface: ecs_entity_t = if !var.is_null() {
                flecs_script_template_member_interface(
                    if !v.is_null() {
                        (*v).template
                    } else {
                        ::core::ptr::null_mut::<ecs_script_template_t>()
                    },
                    (*var).sp,
                )
            } else {
                0 as ecs_entity_t
            };
            if interface == 0
                || !ecs_has_id(world, interface, FLECS_IDEcsStructID_ as ecs_id_t)
            {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"cannot resolve member '%s' on template prop without interface\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*node).member_name,
                );
                current_block = 2544258318378128748;
            } else if flecs_expr_cast_to(script, &raw mut (*node).left, interface) != 0 {
                current_block = 2544258318378128748;
            } else {
                left_type = interface;
                *cur = ecs_meta_cursor(world, interface, NULL);
                current_block = 17407779659766490442;
            }
        } else {
            current_block = 17407779659766490442;
        }
        match current_block {
            2544258318378128748 => {}
            _ => {
                type_0 = ecs_get_id(world, left_type, FLECS_IDEcsTypeID_ as ecs_id_t)
                    as *const EcsType;
                if type_0.is_null() {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"cannot resolve member on value of type '%s' (missing reflection data)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        flecs_errstr(
                            ecs_get_path_w_sep(
                                world,
                                0 as ecs_entity_t,
                                left_type,
                                b".\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            ),
                        ),
                    );
                } else if (*type_0).kind as ::core::ffi::c_uint
                    != EcsStructType as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"cannot resolve member on non-struct type '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        flecs_errstr(
                            ecs_get_path_w_sep(
                                world,
                                0 as ecs_entity_t,
                                left_type,
                                b".\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            ),
                        ),
                    );
                } else if !(ecs_meta_push(cur) != 0) {
                    prev_log = ecs_log_set_level(-(4 as ::core::ffi::c_int));
                    if ecs_meta_dotmember(cur, (*node).member_name) != 0 {
                        ecs_log_set_level(prev_log);
                        let mut swizzle: ::core::ffi::c_int = flecs_expr_member_try_swizzle(
                            script,
                            node_ptr,
                            left_type,
                            target_type,
                            if can_expand as ::core::ffi::c_int != 0 {
                                &raw mut expand_dst as *mut uint16_t
                            } else {
                                ::core::ptr::null_mut::<uint16_t>()
                            },
                        );
                        if swizzle <= 0 as ::core::ffi::c_int {
                            return swizzle;
                        }
                        if !flecs_expr_skip_unknown_unresolved_ref(
                            script,
                            desc,
                            node as *mut ecs_expr_node_t,
                            (*node).member_name,
                            FlecsScriptUnresolvedEntity,
                        ) {
                            flecs_expr_visit_error_(
                                script,
                                node as *const ::core::ffi::c_void,
                                b"unresolved member '%s' for type '%s'\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*node).member_name,
                                flecs_errstr(
                                    ecs_get_path_w_sep(
                                        world,
                                        0 as ecs_entity_t,
                                        left_type,
                                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    ),
                                ),
                            );
                        }
                    } else {
                        ecs_log_set_level(prev_log);
                        (*node).node.type_0 = ecs_meta_get_type(cur);
                        (*node).offset = ecs_meta_get_ptr(cur) as uintptr_t;
                        member_type = ecs_get_id(
                            world,
                            (*node).node.type_0,
                            FLECS_IDEcsTypeID_ as ecs_id_t,
                        ) as *const EcsType;
                        if member_type.is_null()
                            || (*member_type).kind as ::core::ffi::c_uint
                                != EcsArrayType as ::core::ffi::c_int as ::core::ffi::c_uint
                                && (*member_type).kind as ::core::ffi::c_uint
                                    != EcsVectorType as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                                && (*member_type).kind as ::core::ffi::c_uint
                                    != EcsMapType as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            let mut elem_count: int32_t = flecs_expr_inline_elem_count(
                                cur,
                            );
                            if elem_count > 0 as int32_t {
                                let mut array_type: ecs_entity_t = flecs_script_array_type(
                                    world,
                                    (*node).node.type_0,
                                    elem_count,
                                );
                                if array_type == 0 {
                                    current_block = 2544258318378128748;
                                } else {
                                    (*node).node.type_0 = array_type;
                                    current_block = 2604890879466389055;
                                }
                            } else {
                                current_block = 2604890879466389055;
                            }
                        } else {
                            current_block = 2604890879466389055;
                        }
                        match current_block {
                            2544258318378128748 => {}
                            _ => return 0 as ::core::ffi::c_int,
                        }
                    }
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_element_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_element_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut is_map: bool = false;
    let mut index_type: ecs_entity_t = 0;
    let mut index_cur_0: ecs_meta_cursor_t = ecs_meta_cursor_t {
        world: ::core::ptr::null::<ecs_world_t>(),
        scope: [ecs_meta_scope_t {
            type_0: 0,
            ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
            ops_count: 0,
            ops_cur: 0,
            prev_depth: 0,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            opaque: ::core::ptr::null::<EcsOpaque>(),
            members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
            is_collection: false,
            is_map: false,
            is_value: false,
            is_empty_scope: false,
            is_moved_scope: false,
            elem: 0,
            elem_count: 0,
        }; 32],
        depth: 0,
        valid: false,
        is_primitive_scope: false,
        lookup_action: None,
        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut current_block: u64;
    let mut world: *mut ecs_world_t = (*script).world;
    if (*(*node).index).kind as ::core::ffi::c_uint
        == EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut tmp_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
            world: ::core::ptr::null::<ecs_world_t>(),
            scope: [ecs_meta_scope_t {
                type_0: 0,
                ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                ops_count: 0,
                ops_cur: 0,
                prev_depth: 0,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                opaque: ::core::ptr::null::<EcsOpaque>(),
                members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                is_collection: false,
                is_map: false,
                is_value: false,
                is_empty_scope: false,
                is_moved_scope: false,
                elem: 0,
                elem_count: 0,
            }; 32],
            depth: 0,
            valid: false,
            is_primitive_scope: false,
            lookup_action: None,
            lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        };
        if flecs_expr_visit_type_priv(
            script,
            &raw mut (*node).left,
            &raw mut tmp_cur,
            desc,
        ) != 0
        {
            current_block = 17258507582891130229;
        } else {
            let mut left_type: ecs_entity_t = (*(*node).left).type_0;
            if !ecs_has_id(world, left_type, FLECS_IDEcsTypeID_ as ecs_id_t) {
                flecs_expr_visit_error_(
                    script,
                    node as *const ::core::ffi::c_void,
                    b"cannot use [] on value of type '%s' (missing reflection data)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    flecs_errstr(
                        ecs_get_path_w_sep(
                            world,
                            0 as ecs_entity_t,
                            left_type,
                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        ),
                    ),
                );
                current_block = 17258507582891130229;
            } else {
                let mut ptype: *const EcsPrimitive = ecs_get_id(
                    world,
                    left_type,
                    FLECS_IDEcsPrimitiveID_ as ecs_id_t,
                ) as *const EcsPrimitive;
                if !ptype.is_null()
                    && (*ptype).kind as ::core::ffi::c_uint
                        == EcsEntity as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let mut index_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
                        world: ::core::ptr::null::<ecs_world_t>(),
                        scope: [ecs_meta_scope_t {
                            type_0: 0,
                            ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                            ops_count: 0,
                            ops_cur: 0,
                            prev_depth: 0,
                            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                            opaque: ::core::ptr::null::<EcsOpaque>(),
                            members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                            is_collection: false,
                            is_map: false,
                            is_value: false,
                            is_empty_scope: false,
                            is_moved_scope: false,
                            elem: 0,
                            elem_count: 0,
                        }; 32],
                        depth: 0,
                        valid: false,
                        is_primitive_scope: false,
                        lookup_action: None,
                        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    };
                    if flecs_expr_visit_type_priv(
                        script,
                        &raw mut (*node).index,
                        &raw mut index_cur,
                        desc,
                    ) != 0
                    {
                        current_block = 17258507582891130229;
                    } else {
                        let mut ident: *mut ecs_expr_identifier_t = (*node).index
                            as *mut ecs_expr_identifier_t;
                        let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
                            kind: FlecsScriptSymbolNone,
                            entity: 0,
                            slot: 0,
                            sp: 0,
                        };
                        if flecs_script_symbol_lookup(
                            script,
                            desc,
                            0 as ecs_entity_t,
                            (*ident).value,
                            FlecsScriptLookupEntity as ::core::ffi::c_int
                                as ecs_flags32_t,
                            &raw mut symbol,
                        ) != 0 || symbol.entity == 0
                        {
                            if !flecs_expr_skip_unknown_unresolved_ref(
                                script,
                                desc,
                                node as *mut ecs_expr_node_t,
                                (*ident).value,
                                FlecsScriptUnresolvedEntity,
                            ) {
                                flecs_expr_visit_error_(
                                    script,
                                    node as *const ::core::ffi::c_void,
                                    b"unresolved component identifier '%s'\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*ident).value,
                                );
                            }
                        } else {
                            (*node).node.type_0 = symbol.entity;
                            if ecs_get_type_info(world, (*node).node.type_0 as ecs_id_t)
                                .is_null()
                            {
                                if !flecs_expr_skip_unknown_unresolved_ref(
                                    script,
                                    desc,
                                    node as *mut ecs_expr_node_t,
                                    (*ident).value,
                                    FlecsScriptUnresolvedEntity,
                                ) {
                                    flecs_expr_visit_error_(
                                        script,
                                        node as *const ::core::ffi::c_void,
                                        b"cannot use [] with component '%s' (missing reflection data)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        flecs_errstr(
                                            ecs_get_path_w_sep(
                                                world,
                                                0 as ecs_entity_t,
                                                (*node).node.type_0,
                                                b".\0" as *const u8 as *const ::core::ffi::c_char,
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                            ),
                                        ),
                                    );
                                }
                            } else {
                                (*node).node.kind = EcsExprComponent;
                                flecs_expr_unresolved_component_ref(
                                    script,
                                    desc,
                                    &raw mut (*node).node,
                                    (*node).left,
                                    (*node).node.type_0 as ecs_id_t,
                                    false_0 != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                        }
                        current_block = 17258507582891130229;
                    }
                } else {
                    current_block = 7175849428784450219;
                }
            }
        }
    } else {
        current_block = 7175849428784450219;
    }
    match current_block {
        7175849428784450219 => {
            if !(flecs_expr_visit_type_priv(script, &raw mut (*node).left, cur, desc)
                != 0)
            {
                if !(*cur).valid {
                    current_block = 11117197218844356780;
                } else if ecs_meta_push(cur) != 0 {
                    current_block = 11117197218844356780;
                } else {
                    is_map = ecs_meta_is_map(cur);
                    if !is_map && !ecs_meta_is_collection(cur) {
                        current_block = 11117197218844356780;
                    } else {
                        index_type = FLECS_IDecs_i64_tID_;
                        index_cur_0 = ecs_meta_cursor_t {
                            world: ::core::ptr::null::<ecs_world_t>(),
                            scope: [ecs_meta_scope_t {
                                type_0: 0,
                                ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                                ops_count: 0,
                                ops_cur: 0,
                                prev_depth: 0,
                                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                opaque: ::core::ptr::null::<EcsOpaque>(),
                                members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                                is_collection: false,
                                is_map: false,
                                is_value: false,
                                is_empty_scope: false,
                                is_moved_scope: false,
                                elem: 0,
                                elem_count: 0,
                            }; 32],
                            depth: 0,
                            valid: false,
                            is_primitive_scope: false,
                            lookup_action: None,
                            lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        };
                        if is_map {
                            let mut map_type: *const EcsMap = ecs_get_id(
                                world,
                                (*(*node).left).type_0,
                                FLECS_IDEcsMapID_ as ecs_id_t,
                            ) as *const EcsMap;
                            if map_type.is_null() {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"map_type != NULL\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    2770 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label: {
                                if !map_type.is_null() {} else {
                                    __assert_fail(
                                        b"map_type != ((void*)0)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        2770 as ::core::ffi::c_uint,
                                        b"int flecs_expr_element_visit_type(ecs_script_t *, ecs_expr_element_t *, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            index_type = (*map_type).key_type;
                            index_cur_0 = ecs_meta_cursor(world, index_type, NULL);
                        }
                        if flecs_expr_visit_type_priv(
                            script,
                            &raw mut (*node).index,
                            &raw mut index_cur_0,
                            desc,
                        ) != 0
                            || flecs_expr_cast_to(
                                script,
                                &raw mut (*node).index,
                                index_type,
                            ) != 0
                        {
                            current_block = 17258507582891130229;
                        } else {
                            (*node).node.type_0 = ecs_meta_get_type(cur);
                            (*node).elem_size = (*ecs_get_type_info(
                                world,
                                (*node).node.type_0 as ecs_id_t,
                            ))
                                .size;
                            (*node).elem_count = if is_map as ::core::ffi::c_int != 0 {
                                0 as int32_t
                            } else {
                                (*cur)
                                    .scope[((*cur).depth as ::core::ffi::c_int
                                        - 1 as ::core::ffi::c_int) as usize]
                                    .elem_count
                            };
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
                match current_block {
                    17258507582891130229 => {}
                    _ => {
                        flecs_expr_visit_error_(
                            script,
                            node as *const ::core::ffi::c_void,
                            b"invalid usage of [] on non collection/entity type '%s'\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            flecs_errstr(
                                ecs_get_path_w_sep(
                                    world,
                                    0 as ecs_entity_t,
                                    (*(*node).left).type_0,
                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                ),
                            ),
                        );
                    }
                }
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_has_id_elem_name(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_has_t,
    mut elem: *mut ecs_expr_node_t,
    mut name: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if (*elem).kind as ::core::ffi::c_uint
        != EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_expr_visit_error_(
            script,
            node as *const ::core::ffi::c_void,
            b"expected component identifier in ?[] expression\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    *name = (*(elem as *mut ecs_expr_identifier_t)).value;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_has_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_has_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut first: ecs_entity_t = 0;
    let mut unresolved: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut current_block: u64;
    let mut first_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut second_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if !(flecs_expr_has_id_elem_name(script, node, (*node).first, &raw mut first_name)
        != 0)
    {
        if !(!(*node).second.is_null()
            && flecs_expr_has_id_elem_name(
                script,
                node,
                (*node).second,
                &raw mut second_name,
            ) != 0)
        {
            first = 0 as ecs_entity_t;
            unresolved = ::core::ptr::null::<::core::ffi::c_char>();
            if flecs_script_id_lookup(
                script,
                desc,
                first_name,
                second_name,
                FlecsScriptLookupEntity as ::core::ffi::c_int as ecs_flags32_t,
                &raw mut first,
                &raw mut (*node).id,
                &raw mut unresolved,
            ) != 0
            {
                if !flecs_expr_unresolved_ref(
                    script,
                    desc,
                    node as *mut ecs_expr_node_t,
                    unresolved,
                    FlecsScriptUnresolvedEntity,
                ) {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"unresolved component identifier '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        unresolved,
                    );
                }
            } else {
                if (*(*node).left).kind as ::core::ffi::c_uint
                    == EcsExprVariable as ::core::ffi::c_int as ::core::ffi::c_uint
                    && *(*((*node).left as *mut ecs_expr_variable_t))
                        .name
                        .offset(0 as ::core::ffi::c_int as isize) == 0
                {
                    flecs_expr_visit_free(script, (*node).left);
                    let mut left: *mut ecs_expr_value_node_t = flecs_expr_value_from(
                        script,
                        node as *mut ecs_expr_node_t,
                        FLECS_IDecs_entity_tID_,
                    );
                    (*left).storage.entity = first;
                    (*left).ptr = &raw mut (*left).storage.entity
                        as *mut ::core::ffi::c_void;
                    (*node).left = left as *mut ecs_expr_node_t;
                    current_block = 15976848397966268834;
                } else {
                    let mut left_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
                        world: ::core::ptr::null::<ecs_world_t>(),
                        scope: [ecs_meta_scope_t {
                            type_0: 0,
                            ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                            ops_count: 0,
                            ops_cur: 0,
                            prev_depth: 0,
                            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                            opaque: ::core::ptr::null::<EcsOpaque>(),
                            members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                            is_collection: false,
                            is_map: false,
                            is_value: false,
                            is_empty_scope: false,
                            is_moved_scope: false,
                            elem: 0,
                            elem_count: 0,
                        }; 32],
                        depth: 0,
                        valid: false,
                        is_primitive_scope: false,
                        lookup_action: None,
                        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    };
                    if flecs_expr_visit_type_priv(
                        script,
                        &raw mut (*node).left,
                        &raw mut left_cur,
                        desc,
                    ) != 0
                    {
                        current_block = 8052346005524481700;
                    } else {
                        let mut is_opaque: bool = false_0 != 0;
                        if !flecs_expr_is_entity_type(
                            (*script).world,
                            (*(*node).left).type_0,
                            &raw mut is_opaque,
                        ) || is_opaque as ::core::ffi::c_int != 0
                        {
                            flecs_expr_visit_error_(
                                script,
                                node as *const ::core::ffi::c_void,
                                b"invalid usage of ?[] on non-entity type '%s'\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                flecs_errstr(
                                    ecs_get_path_w_sep(
                                        (*script).world,
                                        0 as ecs_entity_t,
                                        (*(*node).left).type_0,
                                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    ),
                                ),
                            );
                            current_block = 8052346005524481700;
                        } else {
                            current_block = 15976848397966268834;
                        }
                    }
                }
                match current_block {
                    8052346005524481700 => {}
                    _ => {
                        flecs_expr_unresolved_component_ref(
                            script,
                            desc,
                            &raw mut (*node).node,
                            (*node).left,
                            (*node).id,
                            true_0 != 0,
                        );
                        (*node).node.type_0 = FLECS_IDecs_bool_tID_;
                        return 0 as ::core::ffi::c_int;
                    }
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_identifier_is_any(
    mut node: *mut ecs_expr_node_t,
) -> bool {
    if (*node).kind as ::core::ffi::c_uint
        == EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut id: *mut ecs_expr_identifier_t = node as *mut ecs_expr_identifier_t;
        if !(*id).value.is_null()
            && strcmp((*id).value, b"_\0" as *const u8 as *const ::core::ffi::c_char)
                == 0
        {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_expr_match_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_match_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut i: int32_t = 0;
    let mut count: int32_t = 0;
    let mut elems: *mut ecs_expr_match_element_t = ::core::ptr::null_mut::<
        ecs_expr_match_element_t,
    >();
    let mut expr_type: ecs_entity_t = 0;
    let mut enum_type: *const EcsEnum = ::core::ptr::null::<EcsEnum>();
    let mut compare_type: ecs_entity_t = 0;
    let mut current_block: u64;
    if node.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"node != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            2899 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !node.is_null() {} else {
            __assert_fail(
                b"node != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2899 as ::core::ffi::c_uint,
                b"int flecs_expr_match_visit_type(ecs_script_t *, ecs_expr_match_t *, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut expr_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
        world: ::core::ptr::null::<ecs_world_t>(),
        scope: [ecs_meta_scope_t {
            type_0: 0,
            ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
            ops_count: 0,
            ops_cur: 0,
            prev_depth: 0,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            opaque: ::core::ptr::null::<EcsOpaque>(),
            members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
            is_collection: false,
            is_map: false,
            is_value: false,
            is_empty_scope: false,
            is_moved_scope: false,
            elem: 0,
            elem_count: 0,
        }; 32],
        depth: 0,
        valid: false,
        is_primitive_scope: false,
        lookup_action: None,
        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    memset(
        &raw mut expr_cur as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t as size_t,
    );
    if !(flecs_expr_visit_type_priv(
        script,
        &raw mut (*node).expr,
        &raw mut expr_cur,
        desc,
    ) != 0)
    {
        i = 0;
        count = ecs_vec_count(&raw mut (*node).elements);
        elems = ecs_vec_first(&raw mut (*node).elements)
            as *mut ecs_expr_match_element_t;
        if count == 0 {
            flecs_expr_visit_error_(
                script,
                node as *const ::core::ffi::c_void,
                b"match statement must have at least one case\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            (*node).node.type_0 = ecs_meta_get_type(cur);
            i = 0 as ::core::ffi::c_int as int32_t;
            loop {
                if !(i < count) {
                    current_block = 13242334135786603907;
                    break;
                }
                let mut elem: *mut ecs_expr_match_element_t = elems.offset(i as isize)
                    as *mut ecs_expr_match_element_t;
                if (*node).node.type_0 != 0 {
                    expr_cur = ecs_meta_cursor(
                        (*script).world,
                        (*node).node.type_0,
                        NULL,
                    );
                } else {
                    memset(
                        &raw mut expr_cur as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<ecs_meta_cursor_t>() as ecs_size_t
                            as size_t,
                    );
                }
                if flecs_expr_visit_type_priv(
                    script,
                    &raw mut (*elem).expr,
                    &raw mut expr_cur,
                    desc,
                ) != 0
                {
                    current_block = 3434593876563373870;
                    break;
                }
                if flecs_expr_unify_type(
                    script,
                    &raw mut (*node).node,
                    (*elem).expr,
                    true_0 != 0,
                    b"case\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    b"match\0" as *const u8 as *const ::core::ffi::c_char,
                ) != 0
                {
                    current_block = 3434593876563373870;
                    break;
                }
                i += 1;
            }
            match current_block {
                3434593876563373870 => {}
                _ => {
                    i = 0 as ::core::ffi::c_int as int32_t;
                    loop {
                        if !(i < count) {
                            current_block = 14401909646449704462;
                            break;
                        }
                        if flecs_expr_cast_to(
                            script,
                            &raw mut (*elems.offset(i as isize)).expr,
                            (*node).node.type_0,
                        ) != 0
                        {
                            current_block = 3434593876563373870;
                            break;
                        }
                        i += 1;
                    }
                    match current_block {
                        3434593876563373870 => {}
                        _ => {
                            expr_type = (*(*node).expr).type_0;
                            enum_type = ecs_get_id(
                                (*script).world,
                                expr_type,
                                FLECS_IDEcsEnumID_ as ecs_id_t,
                            ) as *const EcsEnum;
                            compare_type = expr_type;
                            if !enum_type.is_null() {
                                compare_type = (*enum_type).underlying_type;
                            } else if ecs_has_id(
                                (*script).world,
                                expr_type,
                                FLECS_IDEcsBitmaskID_ as ecs_id_t,
                            ) {
                                compare_type = FLECS_IDecs_u32_tID_;
                            }
                            if !(flecs_expr_cast_to(
                                script,
                                &raw mut (*node).expr,
                                compare_type,
                            ) != 0)
                            {
                                i = 0 as ::core::ffi::c_int as int32_t;
                                loop {
                                    if !(i < count) {
                                        current_block = 2480299350034459858;
                                        break;
                                    }
                                    let mut elem_0: *mut ecs_expr_match_element_t = elems
                                        .offset(i as isize) as *mut ecs_expr_match_element_t;
                                    if flecs_expr_identifier_is_any((*elem_0).compare) {
                                        if i != count - 1 as int32_t {
                                            flecs_expr_visit_error_(
                                                script,
                                                node as *const ::core::ffi::c_void,
                                                b"any (_) must be the last case in match\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            current_block = 3434593876563373870;
                                            break;
                                        } else {
                                            (*node).any.compare = (*elem_0).compare;
                                            (*node).any.expr = (*elem_0).expr;
                                            ecs_vec_remove_last(&raw mut (*node).elements);
                                        }
                                    } else {
                                        expr_cur = ecs_meta_cursor(
                                            (*script).world,
                                            expr_type,
                                            NULL,
                                        );
                                        if flecs_expr_visit_type_priv(
                                            script,
                                            &raw mut (*elem_0).compare,
                                            &raw mut expr_cur,
                                            desc,
                                        ) != 0
                                        {
                                            current_block = 3434593876563373870;
                                            break;
                                        }
                                        if flecs_expr_cast_to(
                                            script,
                                            &raw mut (*elem_0).compare,
                                            (*(*node).expr).type_0,
                                        ) != 0
                                        {
                                            current_block = 3434593876563373870;
                                            break;
                                        }
                                    }
                                    i += 1;
                                }
                                match current_block {
                                    3434593876563373870 => {}
                                    _ => return 0 as ::core::ffi::c_int,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_range_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_range_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut type_0: ecs_entity_t = 0;
    let mut current_block: u64;
    let mut bounds: [*mut *mut ecs_expr_node_t; 2] = [
        &raw mut (*node).from,
        &raw mut (*node).to,
    ];
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(i < 2 as int32_t) {
            current_block = 820271813250567934;
            break;
        }
        let mut bound_cur: ecs_meta_cursor_t = ecs_meta_cursor(
            (*script).world,
            FLECS_IDecs_i32_tID_,
            NULL,
        );
        if flecs_expr_visit_type_priv(
            script,
            bounds[i as usize],
            &raw mut bound_cur,
            desc,
        ) != 0
            || flecs_expr_cast_to(script, bounds[i as usize], FLECS_IDecs_i32_tID_) != 0
        {
            current_block = 6087701814168973695;
            break;
        }
        i += 1;
    }
    match current_block {
        820271813250567934 => {
            type_0 = 0 as ecs_entity_t;
            if !cur.is_null() && (*cur).valid as ::core::ffi::c_int != 0 {
                type_0 = ecs_meta_get_type(cur);
            }
            if type_0 != 0 && type_0 != FLECS_IDecs_value_tID_ {
                let mut ptr: *const EcsType = ecs_get_id(
                    (*script).world,
                    type_0,
                    FLECS_IDEcsTypeID_ as ecs_id_t,
                ) as *const EcsType;
                if ptr.is_null()
                    || (*ptr).kind as ::core::ffi::c_uint
                        != EcsVectorType as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"cannot assign range to non-vector type '%s'\0" as *const u8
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
                    current_block = 6087701814168973695;
                } else {
                    (*node).node.type_0 = type_0;
                    current_block = 17407779659766490442;
                }
            } else {
                (*node).node.type_0 = flecs_script_vector_type(
                    (*script).world,
                    FLECS_IDecs_i32_tID_,
                );
                if (*node).node.type_0 == 0 {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"failed to create vector type for range\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 6087701814168973695;
                } else {
                    current_block = 17407779659766490442;
                }
            }
            match current_block {
                6087701814168973695 => {}
                _ => return 0 as ::core::ffi::c_int,
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_new_visit_type(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_new_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (*desc).script_visitor
        as *mut ecs_script_eval_visitor_t;
    if flecs_script_visit_type_entity_expr(script, desc, v, (*node).entity) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*node).node.type_0 = FLECS_IDecs_entity_tID_;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_visit_type_ex(
    mut script: *mut ecs_script_t,
    mut node_ptr: *mut *mut ecs_expr_node_t,
    mut cur: *mut ecs_meta_cursor_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut swizzle_expand_allowed: bool,
) -> ::core::ffi::c_int {
    if node_ptr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"node_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            3068 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !node_ptr.is_null() {} else {
            __assert_fail(
                b"node_ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                3068 as ::core::ffi::c_uint,
                b"int flecs_expr_visit_type_ex(ecs_script_t *, ecs_expr_node_t **, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut node: *mut ecs_expr_node_t = *node_ptr;
    if node.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"node != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            3071 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !node.is_null() {} else {
            __assert_fail(
                b"node != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                3071 as ::core::ffi::c_uint,
                b"int flecs_expr_visit_type_ex(ecs_script_t *, ecs_expr_node_t **, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match (*node).kind as ::core::ffi::c_uint {
        1 => {
            r = flecs_expr_interpolated_string_visit_type(
                script,
                node as *mut ecs_expr_interpolated_string_t,
                cur,
                desc,
            );
        }
        3 => {
            r = flecs_expr_empty_initializer_visit_type(
                script,
                node as *mut ecs_expr_initializer_t,
                cur,
            );
        }
        2 => {
            r = flecs_expr_initializer_visit_type(script, node_ptr, cur, desc);
        }
        4 => {
            r = flecs_expr_unary_visit_type(
                script,
                node as *mut ecs_expr_unary_t,
                cur,
                desc,
            );
        }
        5 => {
            r = flecs_expr_binary_visit_type(
                script,
                node as *mut ecs_expr_binary_t,
                cur,
                desc,
            );
        }
        6 => {
            r = flecs_expr_identifier_visit_type(
                script,
                node as *mut ecs_expr_identifier_t,
                cur,
                desc,
                swizzle_expand_allowed,
            );
        }
        7 => {
            r = flecs_expr_variable_visit_type(
                script,
                node as *mut ecs_expr_variable_t,
                desc,
            );
        }
        8 => {
            r = flecs_expr_global_variable_resolve(
                script,
                node as *mut ecs_expr_variable_t,
                desc,
            );
        }
        9 => {
            r = flecs_expr_function_visit_type(
                script,
                node as *mut ecs_expr_function_t,
                cur,
                desc,
            );
        }
        11 => {
            r = flecs_expr_template_visit_type(
                script,
                node as *mut ecs_expr_function_t,
                cur,
                desc,
            );
        }
        12 => {
            r = flecs_expr_member_visit_type(
                script,
                node_ptr,
                cur,
                desc,
                swizzle_expand_allowed,
            );
        }
        14 => {
            r = flecs_expr_element_visit_type(
                script,
                node as *mut ecs_expr_element_t,
                cur,
                desc,
            );
        }
        16 => {
            r = flecs_expr_has_visit_type(script, node as *mut ecs_expr_has_t, desc);
        }
        19 => {
            r = flecs_expr_match_visit_type(
                script,
                node as *mut ecs_expr_match_t,
                cur,
                desc,
            );
        }
        20 => {
            r = flecs_expr_range_visit_type(
                script,
                node as *mut ecs_expr_range_t,
                cur,
                desc,
            );
        }
        21 => {
            r = flecs_expr_new_visit_type(script, node as *mut ecs_expr_new_t, desc);
        }
        22 => {
            (*node).type_0 = FLECS_IDecs_entity_tID_;
        }
        0 | 17 | 18 | 13 | 10 | 15 | _ => {}
    }
    if r != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    node = *node_ptr;
    if !((*node).type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"node->type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            3156 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*node).type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"node->type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                3156 as ::core::ffi::c_uint,
                b"int flecs_expr_visit_type_ex(ecs_script_t *, ecs_expr_node_t **, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*node).type_info = ecs_get_type_info((*script).world, (*node).type_0 as ecs_id_t);
    if (*node).type_info.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"node->type_info != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            3158 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !(*node).type_info.is_null() {} else {
            __assert_fail(
                b"node->type_info != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_type.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                3158 as ::core::ffi::c_uint,
                b"int flecs_expr_visit_type_ex(ecs_script_t *, ecs_expr_node_t **, ecs_meta_cursor_t *, const ecs_expr_eval_desc_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_expr_visit_type_cursor((*script).world, cur, (*node).type_0);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_visit_type(
    mut script: *mut ecs_script_t,
    mut node_ptr: *mut *mut ecs_expr_node_t,
    mut desc: *const ecs_expr_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut node: *mut ecs_expr_node_t = *node_ptr;
    if (*node).kind as ::core::ffi::c_uint
        == EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*node).type_0 = (*desc).type_0;
        if (*node).type_0 != 0 {
            let mut init_node: *mut ecs_expr_initializer_t = node
                as *mut ecs_expr_initializer_t;
            (*init_node).is_dynamic = flecs_expr_initializer_is_dynamic(
                (*script).world,
                (*node).type_0,
            );
            if flecs_expr_initializer_collection_check(
                script,
                init_node,
                ::core::ptr::null_mut::<ecs_meta_cursor_t>(),
                (*node).type_0,
            ) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            (*node).type_info = ecs_get_type_info(
                (*script).world,
                (*node).type_0 as ecs_id_t,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    let mut cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
        world: ::core::ptr::null::<ecs_world_t>(),
        scope: [ecs_meta_scope_t {
            type_0: 0,
            ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
            ops_count: 0,
            ops_cur: 0,
            prev_depth: 0,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            opaque: ::core::ptr::null::<EcsOpaque>(),
            members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
            is_collection: false,
            is_map: false,
            is_value: false,
            is_empty_scope: false,
            is_moved_scope: false,
            elem: 0,
            elem_count: 0,
        }; 32],
        depth: 0,
        valid: false,
        is_primitive_scope: false,
        lookup_action: None,
        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if (*desc).type_0 != 0 {
        cur = ecs_meta_cursor((*script).world, (*desc).type_0, NULL);
    }
    return flecs_expr_visit_type_priv(script, node_ptr, &raw mut cur, desc);
}

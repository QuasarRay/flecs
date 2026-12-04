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
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    fn ecs_strbuf_reset(buffer: *mut ecs_strbuf_t);
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_type_info_ctor(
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
    fn flecs_type_info_move(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_move_dtor(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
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
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    static mut FLECS_IDecs_script_template_ref_tID_: ecs_entity_t;
    fn ecs_script_vars_from_sp(
        vars: *const ecs_script_vars_t,
        sp: int32_t,
    ) -> *mut ecs_script_var_t;
    fn ecs_ptr_to_str(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        data: *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_char;
    static FLECS_IDEcsTypeID_: ecs_entity_t;
    static FLECS_IDecs_bool_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    static FLECS_IDecs_id_tID_: ecs_entity_t;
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
    fn ecs_ptr_free(
        world: *mut ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_copy(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_move(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_expr_stack_init(stack: *mut ecs_expr_stack_t);
    fn flecs_expr_stack_fini(stack: *mut ecs_expr_stack_t);
    fn flecs_expr_stack_result(
        stack: *mut ecs_expr_stack_t,
        node: *mut ecs_expr_node_t,
    ) -> *mut ecs_expr_value_t;
    fn flecs_expr_stack_storage(stack: *mut ecs_expr_stack_t, v: *mut ecs_expr_value_t);
    fn flecs_expr_stack_push(stack: *mut ecs_expr_stack_t);
    fn flecs_expr_stack_pop(stack: *mut ecs_expr_stack_t);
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
    fn flecs_expr_expand_swizzle_get(
        node: *mut ecs_expr_node_t,
    ) -> *mut ecs_expr_swizzle_t;
    fn flecs_expr_template_ref_var(
        left: *const ecs_expr_node_t,
    ) -> *const ecs_expr_variable_t;
    fn flecs_script_runtime_get(world: *mut ecs_world_t) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_expr_stack(
        r: *mut ecs_script_runtime_t,
    ) -> *mut ecs_expr_stack_t;
    fn flecs_script_eval_entity(
        v: *mut ecs_script_eval_visitor_t,
        script: *const ecs_script_t,
        vars: *const ecs_script_vars_t,
        node: *mut ecs_script_entity_t,
        out: *mut ecs_entity_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_symbol_lookup(
        script: *const ecs_script_t,
        desc: *const ecs_expr_eval_desc_t,
        from: ecs_entity_t,
        name: *const ::core::ffi::c_char,
        lookup_kind: ecs_flags32_t,
        symbol: *mut flecs_script_symbol_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_symbol_entity(
        v: *const ecs_script_eval_visitor_t,
        slot: int32_t,
    ) -> ecs_entity_t;
    fn flecs_script_template_ref_set(
        world: *mut ecs_world_t,
        ref_0: *mut ecs_script_template_ref_t,
        type_0: ecs_entity_t,
        value: *mut ::core::ffi::c_void,
    );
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
pub type ecs_poly_t = ();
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
pub struct ecs_expr_script_t {
    pub node: ecs_expr_node_t,
    pub script: *mut ecs_script_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_eval_ctx_t {
    pub script: *const ecs_script_t,
    pub world: *mut ecs_world_t,
    pub desc: *const ecs_expr_eval_desc_t,
    pub stack: *mut ecs_expr_stack_t,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
unsafe extern "C" fn flecs_expr_eval_result(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_node_t,
    mut literal: *mut ecs_expr_value_t,
) -> *mut ecs_expr_value_t {
    if (*node).kind as ::core::ffi::c_uint
        == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*literal).value = ecs_value_t {
            type_0: (*node).type_0,
            ptr: (*(node as *mut ecs_expr_value_node_t)).ptr,
        };
        (*literal).type_info = (*node).type_info;
        (*literal).owned = false_0 != 0;
        return literal;
    }
    let mut result: *mut ecs_expr_value_t = flecs_expr_stack_result((*ctx).stack, node);
    return if flecs_expr_visit_eval_priv(ctx, node, result) != 0 {
        ::core::ptr::null_mut::<ecs_expr_value_t>()
    } else {
        result
    };
}
unsafe extern "C" fn flecs_expr_value_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_value_node_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    (*out).value.type_0 = (*node).node.type_0;
    (*out).value.ptr = (*node).ptr;
    (*out).owned = false_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_interpolated_fragment_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut expr: *mut ecs_expr_node_t,
    mut format: *mut ecs_expr_format_t,
    mut buf: *mut ecs_strbuf_t,
) -> ::core::ffi::c_int {
    let mut fresh25: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut val: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        expr,
        &raw mut fresh25,
    );
    if val.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if (*format).is_present {
        let mut width: int32_t = 0 as int32_t;
        let mut precision: int32_t = -(1 as int32_t);
        let mut format_exprs: [*mut ecs_expr_node_t; 2] = [
            (*format).width,
            (*format).precision,
        ];
        let mut format_values: [*mut int32_t; 2] = [&raw mut width, &raw mut precision];
        let mut f: int32_t = 0;
        f = 0 as ::core::ffi::c_int as int32_t;
        while f < 2 as int32_t {
            if !format_exprs[f as usize].is_null() {
                let mut fresh26: ecs_expr_value_t = ecs_expr_value_t {
                    value: ecs_value_t {
                        type_0: 0 as ecs_entity_t,
                        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    },
                    type_info: ::core::ptr::null::<ecs_type_info_t>(),
                    owned: false,
                };
                let mut format_val: *mut ecs_expr_value_t = flecs_expr_eval_result(
                    ctx,
                    format_exprs[f as usize],
                    &raw mut fresh26,
                );
                if format_val.is_null() {
                    return -(1 as ::core::ffi::c_int);
                }
                if !((*format_val).value.type_0 == FLECS_IDecs_i32_tID_) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"format_val->value.type == ecs_id(ecs_i32_t)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        87 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if (*format_val).value.type_0 == FLECS_IDecs_i32_tID_ {} else {
                        __assert_fail(
                            b"format_val->value.type == FLECS_IDecs_i32_tID_\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            87 as ::core::ffi::c_uint,
                            b"int flecs_expr_interpolated_fragment_eval(ecs_script_eval_ctx_t *, ecs_expr_node_t *, ecs_expr_format_t *, ecs_strbuf_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                *format_values[f as usize].offset(0 as ::core::ffi::c_int as isize) = *((*format_val)
                    .value
                    .ptr as *mut int32_t);
            }
            f += 1;
        }
        return flecs_expr_format_value(
            (*ctx).script,
            expr,
            &raw mut (*val).value,
            format,
            width,
            precision,
            buf,
        );
    }
    if !((*val).value.type_0 == FLECS_IDecs_string_tID_) {
        ecs_assert_log_(
            7 as int32_t,
            b"val->value.type == ecs_id(ecs_string_t)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            96 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*val).value.type_0 == FLECS_IDecs_string_tID_ {} else {
            __assert_fail(
                b"val->value.type == FLECS_IDecs_string_tID_\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                96 as ::core::ffi::c_uint,
                b"int flecs_expr_interpolated_fragment_eval(ecs_script_eval_ctx_t *, ecs_expr_node_t *, ecs_expr_format_t *, ecs_strbuf_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut str: *const ::core::ffi::c_char = *((*val).value.ptr
        as *mut *mut ::core::ffi::c_char);
    if !str.is_null() {
        ecs_strbuf_appendstr(buf, str);
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_expr_interpolated_string_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_interpolated_string_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    if !((*node).node.type_0 == FLECS_IDecs_string_tID_) {
        ecs_assert_log_(
            7 as int32_t,
            b"node->node.type == ecs_id(ecs_string_t)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            111 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*node).node.type_0 == FLECS_IDecs_string_tID_ {} else {
            __assert_fail(
                b"node->node.type == FLECS_IDecs_string_tID_\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                111 as ::core::ffi::c_uint,
                b"int flecs_expr_interpolated_string_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_interpolated_string_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).fragments);
    let mut fragments: *mut ecs_expr_fragment_t = ecs_vec_first(
        &raw mut (*node).fragments,
    ) as *mut ecs_expr_fragment_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut fragment: *mut ::core::ffi::c_char = (*fragments.offset(i as isize))
            .text;
        if !fragment.is_null() {
            ecs_strbuf_appendstr(&raw mut buf, fragment);
        }
        if !(*fragments.offset(i as isize)).expr.is_null() {
            flecs_expr_stack_push((*ctx).stack);
            let mut result: ::core::ffi::c_int = flecs_expr_interpolated_fragment_eval(
                ctx,
                (*fragments.offset(i as isize)).expr,
                &raw mut (*fragments.offset(i as isize)).format,
                &raw mut buf,
            );
            flecs_expr_stack_pop((*ctx).stack);
            if result != 0 {
                ecs_strbuf_reset(&raw mut buf);
                return -(1 as ::core::ffi::c_int);
            }
        }
        i += 1;
    }
    let ref mut fresh24 = *((*out).value.ptr as *mut *mut ::core::ffi::c_char);
    *fresh24 = ecs_strbuf_get(&raw mut buf);
    (*out).owned = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_value_move(
    mut dst: *mut ::core::ffi::c_void,
    mut src: *mut ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) {
    if (*ti).hooks.dtor.is_some() {
        flecs_type_info_move_dtor(dst, src, 1 as int32_t, ti);
        flecs_type_info_ctor(src, 1 as int32_t, ti);
    } else {
        flecs_type_info_move(dst, src, 1 as int32_t, ti);
    };
}
unsafe extern "C" fn flecs_expr_initializer_eval_static(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_initializer_t,
    mut value: *mut ::core::ffi::c_void,
    mut value_size: ecs_size_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    flecs_expr_stack_push((*ctx).stack);
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*node).elements,
    ) as *mut ecs_expr_initializer_element_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).elements);
    i = 0 as ::core::ffi::c_int as int32_t;
    's_9: loop {
        if !(i < count) {
            current_block = 2873832966593178012;
            break;
        }
        let mut elem: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
            as *mut ecs_expr_initializer_element_t;
        if (*elem).value.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"elem->value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                175 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(*elem).value.is_null() {} else {
                __assert_fail(
                    b"elem->value != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    175 as ::core::ffi::c_uint,
                    b"int flecs_expr_initializer_eval_static(ecs_script_eval_ctx_t *, ecs_expr_initializer_t *, void *, ecs_size_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if i != 0 {
            flecs_expr_stack_pop((*ctx).stack);
            flecs_expr_stack_push((*ctx).stack);
        }
        if (*(*elem).value).kind as ::core::ffi::c_uint
            == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut inner: *mut ecs_expr_initializer_t = (*elem).value
                as *mut ecs_expr_initializer_t;
            let mut inner_value: *mut ::core::ffi::c_void = value;
            let mut inner_size: ecs_size_t = value_size;
            if (*inner).is_dynamic {
                inner_value = (value as uintptr_t).wrapping_add((*elem).offset)
                    as *mut ::core::ffi::c_void;
                inner_size = (*(*inner).node.type_info).size;
            }
            if flecs_expr_initializer_eval(
                ctx,
                inner,
                inner_value,
                ::core::ptr::null_mut::<ecs_meta_cursor_t>(),
                inner_size,
            ) != 0
            {
                current_block = 6047038485901414743;
                break;
            }
        } else {
            let mut swizzle: *mut ecs_expr_swizzle_t = flecs_expr_expand_swizzle_get(
                (*elem).value,
            );
            if !swizzle.is_null() {
                let mut fresh19: ecs_expr_value_t = ecs_expr_value_t {
                    value: ecs_value_t {
                        type_0: 0 as ecs_entity_t,
                        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    },
                    type_info: ::core::ptr::null::<ecs_type_info_t>(),
                    owned: false,
                };
                let mut left: *mut ecs_expr_value_t = flecs_expr_eval_result(
                    ctx,
                    (*swizzle).left,
                    &raw mut fresh19,
                );
                if left.is_null() {
                    current_block = 6047038485901414743;
                    break;
                }
                let mut size: ecs_size_t = (*swizzle).elem_size;
                let mut s: int32_t = 0;
                s = 0 as ::core::ffi::c_int as int32_t;
                while s < (*swizzle).count {
                    let mut offset: uintptr_t = (*elem)
                        .offset
                        .wrapping_add((*swizzle).dst[s as usize] as uintptr_t);
                    if flecs_expr_initializer_check(
                        (*ctx).script,
                        node as *const ::core::ffi::c_void,
                        (*swizzle).node.type_0,
                        offset,
                        size,
                        flecs_ito_(
                            ::core::mem::size_of::<uintptr_t>() as size_t,
                            flecs_signed_uintptr_t__ != 0,
                            false_0 != 0,
                            value_size as uint64_t,
                            b"illegal conversion from value (value_size) to type uintptr_t\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        ) as uintptr_t,
                    ) != 0
                    {
                        current_block = 6047038485901414743;
                        break 's_9;
                    }
                    memcpy(
                        (value as uintptr_t).wrapping_add(offset)
                            as *mut ::core::ffi::c_void,
                        ((*left).value.ptr as uintptr_t)
                            .wrapping_add((*swizzle).src[s as usize] as uintptr_t)
                            as *mut ::core::ffi::c_void,
                        size as size_t,
                    );
                    s += 1;
                }
            } else {
                let mut fresh20: ecs_expr_value_t = ecs_expr_value_t {
                    value: ecs_value_t {
                        type_0: 0 as ecs_entity_t,
                        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    },
                    type_info: ::core::ptr::null::<ecs_type_info_t>(),
                    owned: false,
                };
                let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
                    ctx,
                    (*elem).value,
                    &raw mut fresh20,
                );
                if expr.is_null() {
                    current_block = 6047038485901414743;
                    break;
                }
                let mut type_0: ecs_entity_t = (*(*elem).value).type_0;
                if flecs_expr_initializer_check(
                    (*ctx).script,
                    node as *const ::core::ffi::c_void,
                    type_0,
                    (*elem).offset,
                    (*(*(*elem).value).type_info).size,
                    flecs_ito_(
                        ::core::mem::size_of::<uintptr_t>() as size_t,
                        flecs_signed_uintptr_t__ != 0,
                        false_0 != 0,
                        value_size as uint64_t,
                        b"illegal conversion from value (value_size) to type uintptr_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as uintptr_t,
                ) != 0
                {
                    current_block = 6047038485901414743;
                    break;
                }
                if (*expr).owned {
                    flecs_expr_value_move(
                        (value as uintptr_t).wrapping_add((*elem).offset)
                            as *mut ::core::ffi::c_void,
                        (*expr).value.ptr,
                        (*(*elem).value).type_info,
                    );
                } else if ecs_ptr_copy(
                    (*ctx).world,
                    type_0,
                    (value as uintptr_t).wrapping_add((*elem).offset)
                        as *mut ::core::ffi::c_void,
                    (*expr).value.ptr,
                ) != 0
                {
                    current_block = 6047038485901414743;
                    break;
                }
            }
        }
        i += 1;
    }
    match current_block {
        6047038485901414743 => {
            flecs_expr_stack_pop((*ctx).stack);
            return -(1 as ::core::ffi::c_int);
        }
        _ => {
            flecs_expr_stack_pop((*ctx).stack);
            return 0 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn flecs_expr_initializer_eval_dynamic(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_initializer_t,
    mut value: *mut ::core::ffi::c_void,
    mut cur: *mut ecs_meta_cursor_t,
    mut value_size: ecs_size_t,
) -> ::core::ffi::c_int {
    let mut i: int32_t = 0;
    let mut count: int32_t = 0;
    let mut elems: *mut ecs_expr_initializer_element_t = ::core::ptr::null_mut::<
        ecs_expr_initializer_element_t,
    >();
    let mut current_block: u64;
    flecs_expr_stack_push((*ctx).stack);
    let mut local_cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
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
    if cur.is_null() {
        local_cur = ecs_meta_cursor((*ctx).world, (*node).node.type_0, value);
        cur = &raw mut local_cur;
    }
    if !(ecs_meta_push(cur) != 0) {
        i = 0;
        count = ecs_vec_count(&raw mut (*node).elements);
        elems = ecs_vec_first(&raw mut (*node).elements)
            as *mut ecs_expr_initializer_element_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        loop {
            if !(i < count) {
                current_block = 10692455896603418738;
                break;
            }
            let mut elem: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
                as *mut ecs_expr_initializer_element_t;
            if (*elem).value.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"elem->value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    288 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !(*elem).value.is_null() {} else {
                    __assert_fail(
                        b"elem->value != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        288 as ::core::ffi::c_uint,
                        b"int flecs_expr_initializer_eval_dynamic(ecs_script_eval_ctx_t *, ecs_expr_initializer_t *, void *, ecs_meta_cursor_t *, ecs_size_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if i != 0 {
                flecs_expr_stack_pop((*ctx).stack);
                flecs_expr_stack_push((*ctx).stack);
                if ecs_meta_next(cur) != 0 {
                    current_block = 4492700196764144473;
                    break;
                }
            }
            if !(*elem).key.is_null() {
                let mut fresh21: ecs_expr_value_t = ecs_expr_value_t {
                    value: ecs_value_t {
                        type_0: 0 as ecs_entity_t,
                        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    },
                    type_info: ::core::ptr::null::<ecs_type_info_t>(),
                    owned: false,
                };
                let mut key: *mut ecs_expr_value_t = flecs_expr_eval_result(
                    ctx,
                    (*elem).key,
                    &raw mut fresh21,
                );
                if key.is_null() {
                    current_block = 4492700196764144473;
                    break;
                }
                if ecs_meta_key(cur, &raw mut (*key).value) != 0 {
                    current_block = 4492700196764144473;
                    break;
                }
            } else if !(*elem).member.is_null() {
                if ecs_meta_member(cur, (*elem).member) != 0 {
                    current_block = 4492700196764144473;
                    break;
                }
            }
            if (*(*elem).value).kind as ::core::ffi::c_uint
                == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if flecs_expr_initializer_eval_dynamic(
                    ctx,
                    (*elem).value as *mut ecs_expr_initializer_t,
                    value,
                    cur,
                    value_size,
                ) != 0
                {
                    current_block = 4492700196764144473;
                    break;
                }
            } else {
                let mut swizzle: *mut ecs_expr_swizzle_t = flecs_expr_expand_swizzle_get(
                    (*elem).value,
                );
                if !swizzle.is_null() {
                    let mut fresh22: ecs_expr_value_t = ecs_expr_value_t {
                        value: ecs_value_t {
                            type_0: 0 as ecs_entity_t,
                            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        },
                        type_info: ::core::ptr::null::<ecs_type_info_t>(),
                        owned: false,
                    };
                    let mut left: *mut ecs_expr_value_t = flecs_expr_eval_result(
                        ctx,
                        (*swizzle).left,
                        &raw mut fresh22,
                    );
                    if left.is_null() {
                        current_block = 4492700196764144473;
                        break;
                    }
                    if flecs_expr_swizzle_set(cur, swizzle, (*left).value.ptr) != 0 {
                        current_block = 4492700196764144473;
                        break;
                    }
                } else {
                    let mut fresh23: ecs_expr_value_t = ecs_expr_value_t {
                        value: ecs_value_t {
                            type_0: 0 as ecs_entity_t,
                            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        },
                        type_info: ::core::ptr::null::<ecs_type_info_t>(),
                        owned: false,
                    };
                    let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
                        ctx,
                        (*elem).value,
                        &raw mut fresh23,
                    );
                    if expr.is_null() {
                        current_block = 4492700196764144473;
                        break;
                    }
                    let mut v_elem_value: ecs_value_t = ecs_value_t {
                        type_0: (*expr).value.type_0,
                        ptr: (*expr).value.ptr,
                    };
                    if ecs_meta_set_value(cur, &raw mut v_elem_value) != 0 {
                        current_block = 4492700196764144473;
                        break;
                    }
                }
            }
            i += 1;
        }
        match current_block {
            4492700196764144473 => {}
            _ => {
                if !(ecs_meta_pop(cur) != 0) {
                    flecs_expr_stack_pop((*ctx).stack);
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    flecs_expr_stack_pop((*ctx).stack);
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_expr_initializer_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_initializer_t,
    mut value: *mut ::core::ffi::c_void,
    mut cur: *mut ecs_meta_cursor_t,
    mut value_size: ecs_size_t,
) -> ::core::ffi::c_int {
    if (*node).is_dynamic {
        return flecs_expr_initializer_eval_dynamic(ctx, node, value, cur, value_size)
    } else {
        return flecs_expr_initializer_eval_static(ctx, node, value, value_size)
    };
}
#[inline(never)]
unsafe extern "C" fn flecs_expr_initializer_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_initializer_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    (*out).owned = true_0 != 0;
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(
        (*ctx).world,
        (*node).node.type_0 as ecs_id_t,
    );
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            390 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                390 as ::core::ffi::c_uint,
                b"int flecs_expr_initializer_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_initializer_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_expr_initializer_eval(
        ctx,
        node,
        (*out).value.ptr,
        ::core::ptr::null_mut::<ecs_meta_cursor_t>(),
        (*ti).size,
    );
}
#[inline(never)]
unsafe extern "C" fn flecs_expr_empty_initializer_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_initializer_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    if (*node).is_dynamic {
        let mut cur: ecs_meta_cursor_t = ecs_meta_cursor(
            (*ctx).world,
            (*node).node.type_0,
            (*out).value.ptr,
        );
        if ecs_meta_push(&raw mut cur) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        if ecs_meta_pop(&raw mut cur) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_unary_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_unary_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut fresh18: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).expr,
        &raw mut fresh18,
    );
    if expr.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_value_unary(
        (*ctx).script,
        &raw mut (*expr).value,
        &raw mut (*out).value,
        (*node).operator,
    );
}
unsafe extern "C" fn flecs_expr_binary_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_binary_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut fresh16: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut left: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).left,
        &raw mut fresh16,
    );
    if left.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if (*node).vector_count == 0 && (*left).value.type_0 == FLECS_IDecs_bool_tID_ {
        if (*node).operator as ::core::ffi::c_uint
            == EcsTokAnd as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).operator as ::core::ffi::c_uint
                == EcsTokOr as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut lval: bool = *((*left).value.ptr as *mut bool);
            if ((*node).operator as ::core::ffi::c_uint
                == EcsTokAnd as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int != lval as ::core::ffi::c_int
            {
                *((*out).value.ptr as *mut bool) = lval;
                return 0 as ::core::ffi::c_int;
            }
        }
    }
    let mut fresh17: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut right: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).right,
        &raw mut fresh17,
    );
    if right.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    return flecs_expr_binary_eval(
        (*ctx).script,
        node,
        &raw mut (*left).value,
        &raw mut (*right).value,
        (*out).value.ptr,
        (*node).operator,
    );
}
unsafe extern "C" fn flecs_expr_identifier_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_identifier_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    if !(*node).expr.is_null() {
        return flecs_expr_visit_eval_priv(ctx, (*node).expr, out);
    }
    let mut entity: ecs_entity_t = 0 as ecs_entity_t;
    if (*node).symbol != -(1 as int32_t) {
        let mut v: *mut ecs_script_eval_visitor_t = (if !(*ctx).desc.is_null() {
            (*(*ctx).desc).script_visitor
        } else {
            NULL
        }) as *mut ecs_script_eval_visitor_t;
        if v.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"v != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                476 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !v.is_null() {} else {
                __assert_fail(
                    b"v != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    476 as ::core::ffi::c_uint,
                    b"int flecs_expr_identifier_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_identifier_t *, ecs_expr_value_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        entity = flecs_script_symbol_entity(v, (*node).symbol);
    } else {
        let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
            kind: FlecsScriptSymbolNone,
            entity: 0,
            slot: 0,
            sp: 0,
        };
        if flecs_script_symbol_lookup(
            (*ctx).script,
            (*ctx).desc,
            0 as ecs_entity_t,
            (*node).value,
            (FlecsScriptLookupEntity as ::core::ffi::c_int
                | FlecsScriptLookupDynamic as ::core::ffi::c_int) as ecs_flags32_t,
            &raw mut symbol,
        ) == 0
        {
            entity = symbol.entity;
        }
    }
    return flecs_expr_identifier_set((*ctx).script, node, entity, &raw mut (*out).value);
}
unsafe extern "C" fn flecs_expr_variable_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_variable_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    if (*ctx).desc.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"ctx->desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            497 as int32_t,
            b"variables available at parse time are not provided\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*ctx).desc.is_null() {} else {
            __assert_fail(
                b"ctx->desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                497 as ::core::ffi::c_uint,
                b"int flecs_expr_variable_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_variable_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*ctx).desc).vars.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"ctx->desc->vars != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            499 as int32_t,
            b"variables available at parse time are not provided\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*(*ctx).desc).vars.is_null() {} else {
            __assert_fail(
                b"ctx->desc->vars != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                499 as ::core::ffi::c_uint,
                b"int flecs_expr_variable_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_variable_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*(*ctx).desc).script_visitor.is_null()
        || (*(*ctx).desc).disable_dynamic_variable_binding as ::core::ffi::c_int != 0)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"!ctx->desc->script_visitor || ctx->desc->disable_dynamic_variable_binding\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            502 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*(*ctx).desc).script_visitor.is_null()
            || (*(*ctx).desc).disable_dynamic_variable_binding as ::core::ffi::c_int != 0
        {} else {
            __assert_fail(
                b"!ctx->desc->script_visitor || ctx->desc->disable_dynamic_variable_binding\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                502 as ::core::ffi::c_uint,
                b"int flecs_expr_variable_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_variable_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut var: *const ecs_script_var_t = ::core::ptr::null::<ecs_script_var_t>();
    if (*(*ctx).desc).disable_dynamic_variable_binding {
        var = ecs_script_vars_from_sp((*(*ctx).desc).vars, (*node).sp);
    } else {
        let mut symbol: flecs_script_symbol_t = flecs_script_symbol_t {
            kind: FlecsScriptSymbolNone,
            entity: 0,
            slot: 0,
            sp: 0,
        };
        if flecs_script_symbol_lookup(
            (*ctx).script,
            (*ctx).desc,
            0 as ecs_entity_t,
            (*node).name,
            (FlecsScriptLookupVariable as ::core::ffi::c_int
                | FlecsScriptLookupDynamic as ::core::ffi::c_int) as ecs_flags32_t,
            &raw mut symbol,
        ) != 0
        {
            symbol.sp = -(1 as ::core::ffi::c_int) as int32_t;
        }
        var = if symbol.sp == -(1 as int32_t) {
            ::core::ptr::null_mut::<ecs_script_var_t>()
        } else {
            ecs_script_vars_from_sp((*(*ctx).desc).vars, symbol.sp)
        };
    }
    var = flecs_expr_var_check((*ctx).script, node, var);
    if var.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    (*out).value = (*var).value;
    (*out).owned = false_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_global_variable_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_variable_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    if (*ctx).desc.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"ctx->desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            536 as int32_t,
            b"variables available at parse time are not provided\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*ctx).desc.is_null() {} else {
            __assert_fail(
                b"ctx->desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                536 as ::core::ffi::c_uint,
                b"int flecs_expr_global_variable_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_variable_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut value: ecs_value_t = flecs_script_global_var_get(
        (*ctx).world,
        (*node).global,
        ::core::ptr::null_mut::<ecs_id_t>(),
    );
    if !(value.type_0 == (*node).node.type_0) {
        ecs_assert_log_(
            7 as int32_t,
            b"value.type == node->node.type\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            539 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if value.type_0 == (*node).node.type_0 {} else {
            __assert_fail(
                b"value.type == node->node.type\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                539 as ::core::ffi::c_uint,
                b"int flecs_expr_global_variable_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_variable_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if value.ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            540 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !value.ptr.is_null() {} else {
            __assert_fail(
                b"value.ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                540 as ::core::ffi::c_uint,
                b"int flecs_expr_global_variable_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_variable_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*out).value = value;
    (*out).owned = false_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_cast_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_cast_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut fresh1: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).expr,
        &raw mut fresh1,
    );
    if expr.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_value_copy_to((*ctx).world, &raw mut (*out).value, expr) != 0 {
        flecs_expr_visit_error_(
            (*ctx).script,
            node as *const ::core::ffi::c_void,
            b"failed to cast value\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*out).owned = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_cast_number_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_cast_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut fresh0: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).expr,
        &raw mut fresh0,
    );
    if expr.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    (*node)
        .cast
        .expect("non-null function pointer")((*out).value.ptr, (*expr).value.ptr);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_function_args_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_initializer_t,
    mut args: *mut ecs_value_t,
) -> ::core::ffi::c_int {
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*node).elements,
    ) as *mut ecs_expr_initializer_element_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).elements);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut elem: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
            as *mut ecs_expr_initializer_element_t;
        let mut fresh15: ecs_expr_value_t = ecs_expr_value_t {
            value: ecs_value_t {
                type_0: 0 as ecs_entity_t,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            type_info: ::core::ptr::null::<ecs_type_info_t>(),
            owned: false,
        };
        let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
            ctx,
            (*elem).value,
            &raw mut fresh15,
        );
        if expr.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        *args.offset(i as isize) = (*expr).value;
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_expr_function_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_function_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut method: bool = (*node).node.kind as ::core::ffi::c_uint
        == EcsExprMethod as ::core::ffi::c_int as ::core::ffi::c_uint;
    if method as ::core::ffi::c_int != 0 && (*node).left.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    let mut receiver: ecs_value_t = ecs_value_t {
        type_0: 0 as ecs_entity_t,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if method {
        let mut fresh14: ecs_expr_value_t = ecs_expr_value_t {
            value: ecs_value_t {
                type_0: 0 as ecs_entity_t,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            type_info: ::core::ptr::null::<ecs_type_info_t>(),
            owned: false,
        };
        let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
            ctx,
            (*node).left,
            &raw mut fresh14,
        );
        if expr.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        receiver = (*expr).value;
    }
    if (*out).value.ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"out->value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            624 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*out).value.ptr.is_null() {} else {
            __assert_fail(
                b"out->value.ptr != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                624 as ::core::ffi::c_uint,
                b"int flecs_expr_function_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_function_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut argv: *mut ecs_value_t = ::core::ptr::null_mut::<ecs_value_t>();
    let mut argc: int32_t = ecs_vec_count(&raw mut (*(*node).args).elements);
    if argc != 0 || method as ::core::ffi::c_int != 0 {
        alloca_allocations
            .push(
                ::std::vec::from_elem(
                    0,
                    (::core::mem::size_of::<ecs_value_t>() as ecs_size_t
                        * (argc as ecs_size_t + method as ecs_size_t)) as size_t as usize,
                ),
            );
        argv = alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ecs_value_t;
        if method {
            *argv.offset(0 as ::core::ffi::c_int as isize) = receiver;
        }
        if flecs_expr_function_args_visit_eval(
            ctx,
            (*node).args,
            argv.offset(method as ::core::ffi::c_int as isize),
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if flecs_expr_function_call((*ctx).script, node, argc, argv, &raw mut (*out).value)
        != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*out).owned = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_expr_template_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_function_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = (*ctx).world;
    let mut tmpl: ecs_entity_t = (*node).calldata.function;
    let mut is_ref: bool = (*node).node.type_0 == FLECS_IDecs_script_template_ref_tID_;
    let mut has_args: bool = !(*node).args.is_null()
        && ecs_vec_count(&raw mut (*(*node).args).elements) != 0 as int32_t;
    let mut has_type: bool = !(*node).args.is_null()
        && !(*(*node).args).node.type_info.is_null();
    let mut value: *mut ::core::ffi::c_void = NULL;
    if (*out).value.ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"out->value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            659 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*out).value.ptr.is_null() {} else {
            __assert_fail(
                b"out->value.ptr != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                659 as ::core::ffi::c_uint,
                b"int flecs_expr_template_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_function_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !flecs_expr_template_ref_var((*node).left).is_null() {
        let mut fresh13: ecs_expr_value_t = ecs_expr_value_t {
            value: ecs_value_t {
                type_0: 0 as ecs_entity_t,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            type_info: ::core::ptr::null::<ecs_type_info_t>(),
            owned: false,
        };
        let mut ref_value: *mut ecs_expr_value_t = flecs_expr_eval_result(
            ctx,
            (*node).left,
            &raw mut fresh13,
        );
        if ref_value.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        let mut ref_0: *const ecs_script_template_ref_t = (*ref_value).value.ptr
            as *const ecs_script_template_ref_t;
        value = flecs_expr_template_ref_value((*ctx).script, node, ref_0);
        if value.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        tmpl = (*ref_0).type_0;
    } else if has_args as ::core::ffi::c_int != 0 || has_type as ::core::ffi::c_int != 0
        || !is_ref
    {
        value = ecs_ptr_new(world, tmpl);
        if value.is_null() {
            flecs_expr_visit_error_(
                (*ctx).script,
                node as *const ::core::ffi::c_void,
                b"failed to create value for template '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).function_name,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if has_args {
        let mut args_out: ecs_expr_value_t = ecs_expr_value_t {
            value: ecs_value_t {
                type_0: (*(*node).args).node.type_0,
                ptr: value,
            },
            type_info: (*(*node).args).node.type_info,
            owned: false_0 != 0,
        };
        if flecs_expr_visit_eval_priv(
            ctx,
            (*node).args as *mut ecs_expr_node_t,
            &raw mut args_out,
        ) != 0
        {
            ecs_ptr_free(world, tmpl, value);
            return -(1 as ::core::ffi::c_int);
        }
    }
    if is_ref {
        flecs_script_template_ref_set(
            world,
            (*out).value.ptr as *mut ecs_script_template_ref_t,
            tmpl,
            value,
        );
    } else {
        ecs_ptr_move(world, tmpl, (*out).value.ptr, value);
        ecs_ptr_free(world, tmpl, value);
    }
    (*out).owned = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_member_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_member_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut fresh12: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).left,
        &raw mut fresh12,
    );
    if expr.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    (*out).value.ptr = ((*expr).value.ptr as uintptr_t).wrapping_add((*node).offset)
        as *mut ::core::ffi::c_void;
    (*out).value.type_0 = (*node).node.type_0;
    (*out).owned = false_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_swizzle_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_swizzle_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    if (*node).expand {
        ecs_assert_log_(
            7 as int32_t,
            b"!node->expand\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            734 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*node).expand {} else {
            __assert_fail(
                b"!node->expand\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                734 as ::core::ffi::c_uint,
                b"int flecs_expr_swizzle_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_swizzle_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh11: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).left,
        &raw mut fresh11,
    );
    if expr.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut size: ecs_size_t = (*node).elem_size;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*node).count {
        memcpy(
            ((*out).value.ptr as uintptr_t)
                .wrapping_add((i * size as int32_t) as uintptr_t)
                as *mut ::core::ffi::c_void,
            ((*expr).value.ptr as uintptr_t)
                .wrapping_add((*node).src[i as usize] as uintptr_t)
                as *mut ::core::ffi::c_void,
            size as size_t,
        );
        i += 1;
    }
    (*out).value.type_0 = (*node).node.type_0;
    (*out).owned = false_0 != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_element_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_element_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut fresh9: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).left,
        &raw mut fresh9,
    );
    if expr.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut fresh10: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut index: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).index,
        &raw mut fresh10,
    );
    if index.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut type_0: *const EcsType = ecs_get_id(
        (*ctx).world,
        (*expr).value.type_0,
        FLECS_IDEcsTypeID_ as ecs_id_t,
    ) as *const EcsType;
    if type_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"type != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            772 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !type_0.is_null() {} else {
            __assert_fail(
                b"type != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                772 as ::core::ffi::c_uint,
                b"int flecs_expr_element_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_element_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_expr_element_get(
        (*ctx).script,
        node,
        (*type_0).kind,
        &raw mut (*expr).value,
        &raw mut (*index).value,
        &raw mut (*out).value.ptr,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*out).value.type_0 = (*node).node.type_0;
    (*out).owned = false_0 != 0;
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_expr_range_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_range_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut fresh4: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut from: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).from,
        &raw mut fresh4,
    );
    if from.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut fresh5: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut to: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).to,
        &raw mut fresh5,
    );
    if to.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_expr_range_eval(
        (*ctx).world,
        (*node).node.type_0,
        *((*from).value.ptr as *mut int32_t),
        *((*to).value.ptr as *mut int32_t),
        (*out).value.ptr,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*out).owned = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn flecs_expr_match_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_match_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut fresh6: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut expr: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).expr,
        &raw mut fresh6,
    );
    if expr.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).elements);
    let mut elems: *mut ecs_expr_match_element_t = ecs_vec_first(
        &raw mut (*node).elements,
    ) as *mut ecs_expr_match_element_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut elem: *mut ecs_expr_match_element_t = elems.offset(i as isize)
            as *mut ecs_expr_match_element_t;
        flecs_expr_stack_push((*ctx).stack);
        let mut fresh7: ecs_expr_value_t = ecs_expr_value_t {
            value: ecs_value_t {
                type_0: 0 as ecs_entity_t,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            type_info: ::core::ptr::null::<ecs_type_info_t>(),
            owned: false,
        };
        let mut compare: *mut ecs_expr_value_t = flecs_expr_eval_result(
            ctx,
            (*elem).compare,
            &raw mut fresh7,
        );
        let mut value: bool = false_0 != 0;
        let mut result: ecs_value_t = ecs_value_t {
            type_0: FLECS_IDecs_bool_tID_,
            ptr: &raw mut value as *mut ::core::ffi::c_void,
        };
        let mut r: ::core::ffi::c_int = (compare.is_null()
            || flecs_value_binary(
                (*ctx).script,
                &raw mut (*node).node,
                &raw mut (*expr).value,
                &raw mut (*compare).value,
                &raw mut result,
                EcsTokEq,
            ) != 0) as ::core::ffi::c_int;
        flecs_expr_stack_pop((*ctx).stack);
        if r != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        if value {
            break;
        }
        i += 1;
    }
    let mut branch: *mut ecs_expr_node_t = if i < count {
        (*elems.offset(i as isize)).expr
    } else {
        (*node).any.expr
    };
    if branch.is_null() {
        let mut str: *mut ::core::ffi::c_char = ecs_ptr_to_str(
            (*ctx).world,
            (*expr).value.type_0,
            (*expr).value.ptr,
        );
        flecs_expr_visit_error_(
            (*ctx).script,
            node as *const ::core::ffi::c_void,
            b"match value '%s' not handled by case\0" as *const u8
                as *const ::core::ffi::c_char,
            str,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    let mut fresh8: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut result_0: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        branch,
        &raw mut fresh8,
    );
    if result_0.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if (*out).value.ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"out->value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            868 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*out).value.ptr.is_null() {} else {
            __assert_fail(
                b"out->value.ptr != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                868 as ::core::ffi::c_uint,
                b"int flecs_expr_match_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_match_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*result_0).owned {
        flecs_expr_value_move(
            (*out).value.ptr,
            (*result_0).value.ptr,
            (*node).node.type_info,
        );
    } else {
        flecs_type_info_copy(
            (*out).value.ptr,
            (*result_0).value.ptr,
            1 as int32_t,
            (*node).node.type_info,
        );
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_new_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_new_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (if !(*ctx).desc.is_null() {
        (*(*ctx).desc).script_visitor
    } else {
        NULL
    }) as *mut ecs_script_eval_visitor_t;
    if !v.is_null() && !(*v).template.is_null() {
        *((*out).value.ptr as *mut ecs_entity_t) = 0 as ecs_entity_t;
        (*out).value.type_0 = FLECS_IDecs_entity_tID_;
        return 0 as ::core::ffi::c_int;
    }
    let mut result: ecs_entity_t = 0 as ecs_entity_t;
    if flecs_script_eval_entity(
        v,
        (*ctx).script,
        if !(*ctx).desc.is_null() {
            (*(*ctx).desc).vars
        } else {
            ::core::ptr::null::<ecs_script_vars_t>()
        },
        (*node).entity,
        &raw mut result,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    *((*out).value.ptr as *mut ecs_entity_t) = result;
    (*out).value.type_0 = FLECS_IDecs_entity_tID_;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_script_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_script_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (if !(*ctx).desc.is_null() {
        (*(*ctx).desc).script_visitor
    } else {
        NULL
    }) as *mut ecs_script_eval_visitor_t;
    if !v.is_null() && !(*v).template.is_null() {
        *((*out).value.ptr as *mut ecs_entity_t) = 0 as ecs_entity_t;
        (*out).value.type_0 = FLECS_IDecs_entity_tID_;
        return 0 as ::core::ffi::c_int;
    }
    *((*out).value.ptr as *mut ecs_entity_t) = flecs_expr_script_new(
        (*ctx).world,
        (*node).script,
    );
    (*out).value.type_0 = FLECS_IDecs_entity_tID_;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_expr_component_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_element_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = (if !(*ctx).desc.is_null() {
        (*(*ctx).desc).script_visitor
    } else {
        NULL
    }) as *mut ecs_script_eval_visitor_t;
    if !v.is_null() && !(*v).template.is_null() {
        if !((*out).value.type_0 == (*node).node.type_0) {
            ecs_assert_log_(
                7 as int32_t,
                b"out->value.type == node->node.type\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                932 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*out).value.type_0 == (*node).node.type_0 {} else {
                __assert_fail(
                    b"out->value.type == node->node.type\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    932 as ::core::ffi::c_uint,
                    b"int flecs_expr_component_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_element_t *, ecs_expr_value_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_expr_stack_storage((*ctx).stack, out);
        (*out).owned = true_0 != 0;
        return 0 as ::core::ffi::c_int;
    }
    let mut fresh3: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut left: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).left,
        &raw mut fresh3,
    );
    if left.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if !((*left).value.type_0 == FLECS_IDecs_entity_tID_) {
        ecs_assert_log_(
            7 as int32_t,
            b"left->value.type == ecs_id(ecs_entity_t)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            946 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*left).value.type_0 == FLECS_IDecs_entity_tID_ {} else {
            __assert_fail(
                b"left->value.type == FLECS_IDecs_entity_tID_\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                946 as ::core::ffi::c_uint,
                b"int flecs_expr_component_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_element_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut index: *mut ecs_expr_node_t = (*node).index;
    if (*index).kind as ::core::ffi::c_uint
        == EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        index = (*(index as *mut ecs_expr_identifier_t)).expr;
    }
    let mut entity: ecs_entity_t = *((*left).value.ptr as *mut ecs_entity_t);
    let mut component: ecs_entity_t = 0;
    if !index.is_null() {
        if !((*index).kind as ::core::ffi::c_uint
            == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"index->kind == EcsExprValue\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                957 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*index).kind as ::core::ffi::c_uint
                == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
            {} else {
                __assert_fail(
                    b"index->kind == EcsExprValue\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    957 as ::core::ffi::c_uint,
                    b"int flecs_expr_component_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_element_t *, ecs_expr_value_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        component = (*(index as *mut ecs_expr_value_node_t)).storage.entity;
    } else {
        component = (*node).node.type_0;
    }
    if !((*out).value.type_0 == (*node).node.type_0) {
        ecs_assert_log_(
            7 as int32_t,
            b"out->value.type == node->node.type\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            963 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*out).value.type_0 == (*node).node.type_0 {} else {
            __assert_fail(
                b"out->value.type == node->node.type\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                963 as ::core::ffi::c_uint,
                b"int flecs_expr_component_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_element_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*out).value.ptr = flecs_expr_component_get(
        (*ctx).script,
        v as *mut ecs_script_eval_visitor_t,
        node,
        entity,
        component,
    ) as uintptr_t as *mut ::core::ffi::c_void;
    (*out).owned = false_0 != 0;
    return if !(*out).value.ptr.is_null() {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
}
unsafe extern "C" fn flecs_expr_has_visit_eval(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_has_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    if !((*out).value.type_0 == (*node).node.type_0) {
        ecs_assert_log_(
            7 as int32_t,
            b"out->value.type == node->node.type\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            976 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*out).value.type_0 == (*node).node.type_0 {} else {
            __assert_fail(
                b"out->value.type == node->node.type\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                976 as ::core::ffi::c_uint,
                b"int flecs_expr_has_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_has_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*out).value.ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"out->value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            977 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*out).value.ptr.is_null() {} else {
            __assert_fail(
                b"out->value.ptr != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                977 as ::core::ffi::c_uint,
                b"int flecs_expr_has_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_has_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut v: *mut ecs_script_eval_visitor_t = (if !(*ctx).desc.is_null() {
        (*(*ctx).desc).script_visitor
    } else {
        NULL
    }) as *mut ecs_script_eval_visitor_t;
    if !v.is_null() && !(*v).template.is_null() {
        *((*out).value.ptr as *mut bool) = false_0 != 0;
        (*out).owned = true_0 != 0;
        return 0 as ::core::ffi::c_int;
    }
    let mut fresh2: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut left: *mut ecs_expr_value_t = flecs_expr_eval_result(
        ctx,
        (*node).left,
        &raw mut fresh2,
    );
    if left.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if !((*left).value.type_0 == FLECS_IDecs_entity_tID_
        || (*left).value.type_0 == FLECS_IDecs_id_tID_)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"left->value.type == ecs_id(ecs_entity_t) || left->value.type == ecs_id(ecs_id_t)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            993 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*left).value.type_0 == FLECS_IDecs_entity_tID_
            || (*left).value.type_0 == FLECS_IDecs_id_tID_
        {} else {
            __assert_fail(
                b"left->value.type == FLECS_IDecs_entity_tID_ || left->value.type == FLECS_IDecs_id_tID_\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                993 as ::core::ffi::c_uint,
                b"int flecs_expr_has_visit_eval(ecs_script_eval_ctx_t *, ecs_expr_has_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *((*out).value.ptr as *mut bool) = flecs_expr_has_eval(
        (*ctx).script,
        v as *mut ecs_script_eval_visitor_t,
        node,
        *((*left).value.ptr as *mut ecs_entity_t),
    );
    (*out).owned = true_0 != 0;
    return 0 as ::core::ffi::c_int;
}
static mut flecs_expr_eval_has_frame: [bool; 23] = [
    false,
    false,
    false,
    false,
    true_0 != 0,
    true_0 != 0,
    false,
    false,
    false,
    true_0 != 0,
    true_0 != 0,
    true_0 != 0,
    false,
    true_0 != 0,
    false,
    false,
    false,
    true_0 != 0,
    true_0 != 0,
    true_0 != 0,
    true_0 != 0,
    false,
    false_0 != 0,
];
unsafe extern "C" fn flecs_expr_visit_eval_priv(
    mut ctx: *mut ecs_script_eval_ctx_t,
    mut node: *mut ecs_expr_node_t,
    mut out: *mut ecs_expr_value_t,
) -> ::core::ffi::c_int {
    if node.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"node != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1020 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !node.is_null() {} else {
            __assert_fail(
                b"node != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/visit_eval.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1020 as ::core::ffi::c_uint,
                b"int flecs_expr_visit_eval_priv(ecs_script_eval_ctx_t *, ecs_expr_node_t *, ecs_expr_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut frame: bool = flecs_expr_eval_has_frame[(*node).kind as usize];
    if frame {
        flecs_expr_stack_push((*ctx).stack);
    }
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match (*node).kind as ::core::ffi::c_uint {
        0 => {
            result = flecs_expr_value_visit_eval(
                ctx,
                node as *mut ecs_expr_value_node_t,
                out,
            );
        }
        1 => {
            result = flecs_expr_interpolated_string_visit_eval(
                ctx,
                node as *mut ecs_expr_interpolated_string_t,
                out,
            );
        }
        3 => {
            result = flecs_expr_empty_initializer_visit_eval(
                ctx,
                node as *mut ecs_expr_initializer_t,
                out,
            );
        }
        2 => {
            result = flecs_expr_initializer_visit_eval(
                ctx,
                node as *mut ecs_expr_initializer_t,
                out,
            );
        }
        4 => {
            result = flecs_expr_unary_visit_eval(
                ctx,
                node as *mut ecs_expr_unary_t,
                out,
            );
        }
        5 => {
            result = flecs_expr_binary_visit_eval(
                ctx,
                node as *mut ecs_expr_binary_t,
                out,
            );
        }
        6 => {
            result = flecs_expr_identifier_visit_eval(
                ctx,
                node as *mut ecs_expr_identifier_t,
                out,
            );
        }
        7 => {
            result = flecs_expr_variable_visit_eval(
                ctx,
                node as *mut ecs_expr_variable_t,
                out,
            );
        }
        8 => {
            result = flecs_expr_global_variable_visit_eval(
                ctx,
                node as *mut ecs_expr_variable_t,
                out,
            );
        }
        9 | 10 => {
            result = flecs_expr_function_visit_eval(
                ctx,
                node as *mut ecs_expr_function_t,
                out,
            );
        }
        11 => {
            result = flecs_expr_template_visit_eval(
                ctx,
                node as *mut ecs_expr_function_t,
                out,
            );
        }
        12 => {
            result = flecs_expr_member_visit_eval(
                ctx,
                node as *mut ecs_expr_member_t,
                out,
            );
        }
        13 => {
            result = flecs_expr_swizzle_visit_eval(
                ctx,
                node as *mut ecs_expr_swizzle_t,
                out,
            );
        }
        14 => {
            result = flecs_expr_element_visit_eval(
                ctx,
                node as *mut ecs_expr_element_t,
                out,
            );
        }
        19 => {
            result = flecs_expr_match_visit_eval(
                ctx,
                node as *mut ecs_expr_match_t,
                out,
            );
        }
        20 => {
            result = flecs_expr_range_visit_eval(
                ctx,
                node as *mut ecs_expr_range_t,
                out,
            );
        }
        21 => {
            result = flecs_expr_new_visit_eval(ctx, node as *mut ecs_expr_new_t, out);
        }
        22 => {
            result = flecs_expr_script_visit_eval(
                ctx,
                node as *mut ecs_expr_script_t,
                out,
            );
        }
        15 => {
            result = flecs_expr_component_visit_eval(
                ctx,
                node as *mut ecs_expr_element_t,
                out,
            );
        }
        16 => {
            result = flecs_expr_has_visit_eval(ctx, node as *mut ecs_expr_has_t, out);
        }
        17 => {
            result = flecs_expr_cast_visit_eval(ctx, node as *mut ecs_expr_cast_t, out);
        }
        18 => {
            result = flecs_expr_cast_number_visit_eval(
                ctx,
                node as *mut ecs_expr_cast_t,
                out,
            );
        }
        _ => {}
    }
    if frame {
        flecs_expr_stack_pop((*ctx).stack);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_visit_eval(
    mut script: *const ecs_script_t,
    mut node: *mut ecs_expr_node_t,
    mut desc: *const ecs_expr_eval_desc_t,
    mut out: *mut ecs_value_t,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = ::core::ptr::null_mut::<ecs_world_t>();
    let mut current_block: u64;
    let mut stack: *mut ecs_expr_stack_t = ::core::ptr::null_mut::<ecs_expr_stack_t>();
    let mut stack_local: ecs_expr_stack_t = ecs_expr_stack_t {
        values: [ecs_expr_value_t {
            value: ecs_value_t {
                type_0: 0,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            type_info: ::core::ptr::null::<ecs_type_info_t>(),
            owned: false,
        }; 256],
        frames: [ecs_expr_stack_frame_t {
            page: ::core::ptr::null_mut::<ecs_stack_page_t>(),
            page_sp: 0,
            sp: 0,
        }; 256],
        stack: ecs_stack_t {
            first: ::core::ptr::null_mut::<ecs_stack_page_t>(),
            tail_page: ::core::ptr::null_mut::<ecs_stack_page_t>(),
            tail_cursor: ::core::ptr::null_mut::<ecs_stack_cursor_t>(),
            cursor_count: 0,
            oversized_count: 0,
        },
        frame: 0,
    };
    if !desc.is_null() && !(*desc).runtime.is_null() {
        stack = flecs_script_runtime_expr_stack((*desc).runtime);
    }
    if stack.is_null() {
        stack = &raw mut stack_local;
        flecs_expr_stack_init(stack);
    }
    flecs_expr_stack_push(stack);
    let mut val_tmp: ecs_expr_value_t = ecs_expr_value_t {
        value: ecs_value_t {
            type_0: 0,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        type_info: ::core::ptr::null::<ecs_type_info_t>(),
        owned: false,
    };
    let mut is_initializer: bool = (*node).kind as ::core::ffi::c_uint
        == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).kind as ::core::ffi::c_uint
            == EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint;
    let mut direct: bool = is_initializer as ::core::ffi::c_int != 0
        && (*out).type_0 != 0 && !(*out).ptr.is_null()
        && ((*out).type_0 == (*node).type_0
            || flecs_struct_is_derived_from(
                (*script).world,
                (*out).type_0,
                (*node).type_0,
            ) as ::core::ffi::c_int != 0);
    let mut ctx: ecs_script_eval_ctx_t = ecs_script_eval_ctx_t {
        script: script,
        world: (*script).world,
        desc: desc,
        stack: stack,
    };
    let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut val: *mut ecs_expr_value_t = &raw mut val_tmp;
    if direct {
        val_tmp = ecs_expr_value_t {
            value: *out,
            type_info: ecs_get_type_info((*script).world, (*out).type_0 as ecs_id_t),
            owned: false_0 != 0,
        };
        if flecs_expr_visit_eval_priv(&raw mut ctx, node, val) != 0 {
            current_block = 5967920184622763200;
        } else {
            current_block = 8236137900636309791;
        }
    } else {
        val = flecs_expr_eval_result(&raw mut ctx, node, &raw mut val_tmp);
        if val.is_null() {
            current_block = 5967920184622763200;
        } else {
            current_block = 8236137900636309791;
        }
    }
    match current_block {
        8236137900636309791 => {
            if !desc.is_null() && (*out).type_0 == 0 {
                (*out).type_0 = (*desc).type_0;
            }
            if (*out).type_0 == 0 {
                (*out).type_0 = (*node).type_0;
            }
            world = ecs_get_world(ctx.world as *const ::core::ffi::c_void) as uintptr_t
                as *mut ecs_world_t;
            if (*out).type_0 != 0 && (*out).ptr.is_null() {
                (*out).ptr = ecs_ptr_new(world, (*out).type_0);
            }
            if val != &raw mut val_tmp || (*out).ptr != (*val).value.ptr {
                if (*val).owned as ::core::ffi::c_int != 0
                    && (*out).type_0 == (*val).value.type_0
                {
                    flecs_expr_value_move(
                        (*out).ptr,
                        (*val).value.ptr,
                        (*val).type_info,
                    );
                    current_block = 14648156034262866959;
                } else if flecs_value_copy_to(world, out, val) != 0 {
                    flecs_expr_visit_error_(
                        script,
                        node as *const ::core::ffi::c_void,
                        b"failed to write to output\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 5967920184622763200;
                } else {
                    current_block = 14648156034262866959;
                }
            } else {
                current_block = 14648156034262866959;
            }
            match current_block {
                5967920184622763200 => {}
                _ => {
                    result = 0 as ::core::ffi::c_int;
                }
            }
        }
        _ => {}
    }
    flecs_expr_stack_pop(stack);
    if stack == &raw mut stack_local {
        flecs_expr_stack_fini(stack);
    }
    return result;
}

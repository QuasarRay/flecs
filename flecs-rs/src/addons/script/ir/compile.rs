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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_insert(map: *mut ecs_map_t, key: ecs_map_key_t, value: ecs_map_val_t);
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_components_ensure(
        world: *mut ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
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
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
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
    static mut FLECS_IDEcsScriptMutVarID_: ecs_entity_t;
    static mut FLECS_IDecs_script_template_ref_tID_: ecs_entity_t;
    static FLECS_IDEcsTypeID_: ecs_entity_t;
    static FLECS_IDecs_bool_tID_: ecs_entity_t;
    static FLECS_IDecs_char_tID_: ecs_entity_t;
    static FLECS_IDecs_u64_tID_: ecs_entity_t;
    static FLECS_IDecs_i64_tID_: ecs_entity_t;
    static FLECS_IDecs_f64_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    static mut FLECS_IDEcsScriptVisitorID_: ecs_entity_t;
    fn flecs_expr_num_class(
        type_0: ecs_entity_t,
        size: *mut ecs_size_t,
    ) -> flecs_expr_num_class_t;
    fn flecs_expr_cast_handler(
        from: ecs_entity_t,
        to: ecs_entity_t,
    ) -> flecs_expr_cast_t;
    fn flecs_expr_expand_swizzle_get(
        node: *mut ecs_expr_node_t,
    ) -> *mut ecs_expr_swizzle_t;
    fn flecs_expr_template_ref_var(
        left: *const ecs_expr_node_t,
    ) -> *const ecs_expr_variable_t;
    fn flecs_script_stmt_support(node: *const ecs_script_node_t) -> bool;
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
pub struct ecs_script_region_t {
    pub scope_first: int32_t,
    pub scope_count: int32_t,
    pub for_first: int32_t,
    pub for_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_function_calldata_t {
    pub function: ecs_entity_t,
    pub is: C2RustUnnamed_6,
    pub vector_elem_count: int32_t,
    pub async_callback: ecs_async_function_callback_t,
    pub async_cancel: ecs_async_function_cancel_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_6 {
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
pub type flecs_expr_num_class_t = ::core::ffi::c_uint;
pub const EcsExprNumChar: flecs_expr_num_class_t = 4;
pub const EcsExprNumFloat: flecs_expr_num_class_t = 3;
pub const EcsExprNumUnsigned: flecs_expr_num_class_t = 2;
pub const EcsExprNumSigned: flecs_expr_num_class_t = 1;
pub const EcsExprNumNone: flecs_expr_num_class_t = 0;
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
    pub imm: C2RustUnnamed_7,
    pub node: *const ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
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
pub struct ecs_script_ir_compiler_t {
    pub script: *mut ecs_script_impl_t,
    pub world: *mut ecs_world_t,
    pub ir: *mut ecs_script_ir_t,
    pub scope: *mut ecs_script_scope_t,
    pub entry: int32_t,
    pub reg_count: int32_t,
    pub reg_floor: int32_t,
    pub reg_max: int32_t,
    pub force_depth: int32_t,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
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
unsafe extern "C" fn flecs_irc_emit(
    mut c: *mut ecs_script_ir_compiler_t,
    mut kind: ecs_script_ir_op_kind_t,
    mut a: int32_t,
    mut b: int32_t,
    mut cc: int32_t,
    mut node: *const ::core::ffi::c_void,
) -> int32_t {
    let mut op: *mut ecs_script_ir_op_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*(*c).ir).ops,
        ::core::mem::size_of::<ecs_script_ir_op_t>() as ecs_size_t,
    ) as *mut ecs_script_ir_op_t;
    (*op).kind = kind as uint16_t;
    (*op).flags = 0 as uint16_t;
    (*op).a = a;
    (*op).b = b;
    (*op).c = cc;
    (*op).imm.u64_0 = 0 as uint64_t;
    (*op).node = node;
    return ecs_vec_count(&raw mut (*(*c).ir).ops) - 1 as int32_t;
}
unsafe extern "C" fn flecs_irc_op(
    mut c: *mut ecs_script_ir_compiler_t,
    mut index: int32_t,
) -> *mut ecs_script_ir_op_t {
    return ecs_vec_get(
        &raw mut (*(*c).ir).ops,
        ::core::mem::size_of::<ecs_script_ir_op_t>() as ecs_size_t,
        index,
    ) as *mut ecs_script_ir_op_t;
}
unsafe extern "C" fn flecs_irc_pc(mut c: *mut ecs_script_ir_compiler_t) -> int32_t {
    return ecs_vec_count(&raw mut (*(*c).ir).ops);
}
unsafe extern "C" fn flecs_irc_reg(mut c: *mut ecs_script_ir_compiler_t) -> int32_t {
    let fresh2 = (*c).reg_count;
    (*c).reg_count = (*c).reg_count + 1;
    let mut reg: int32_t = fresh2;
    if (*c).reg_count > (*c).reg_max {
        (*c).reg_max = (*c).reg_count;
    }
    return reg;
}
unsafe extern "C" fn flecs_irc_entry_add(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *const ::core::ffi::c_void,
    mut kind: ecs_script_ir_entry_kind_t,
) -> int32_t {
    let mut existing: *const uint64_t = ecs_map_get(
        &raw mut (*(*c).ir).entry_index,
        node as ecs_map_key_t,
    );
    if !existing.is_null() {
        return *existing as int32_t;
    }
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*c).ir).entries);
    let mut entry: *mut ecs_script_ir_entry_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*(*c).ir).entries,
        ::core::mem::size_of::<ecs_script_ir_entry_t>() as ecs_size_t,
    ) as *mut ecs_script_ir_entry_t;
    (*entry).node = node;
    (*entry).kind = kind;
    (*entry).pc = -(1 as ::core::ffi::c_int) as int32_t;
    (*entry).reg_count = 0 as ::core::ffi::c_int as int32_t;
    ecs_map_insert(
        &raw mut (*(*c).ir).entry_index,
        node as ecs_map_key_t,
        count as ecs_map_val_t,
    );
    return count;
}
unsafe extern "C" fn flecs_irc_compile_tmp(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_node_t,
) -> int32_t {
    if node.is_null() {
        return -(1 as int32_t);
    }
    let mut reg: int32_t = flecs_irc_reg(c);
    flecs_irc_compile_expr(c, node, reg, false_0 != 0);
    return reg;
}
unsafe extern "C" fn flecs_irc_id(
    mut c: *mut ecs_script_ir_compiler_t,
    mut id: *mut ecs_script_id_t,
    mut is_component: bool,
    mut component_slot: int32_t,
) -> int32_t {
    let mut index_reg: int32_t = flecs_irc_compile_tmp(c, (*id).index_expr);
    let mut first_reg: int32_t = flecs_irc_compile_tmp(c, (*id).first_expr);
    let mut second_reg: int32_t = flecs_irc_compile_tmp(c, (*id).second_expr);
    let mut desc: *mut ecs_script_ir_id_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*(*c).ir).ids,
        ::core::mem::size_of::<ecs_script_ir_id_t>() as ecs_size_t,
    ) as *mut ecs_script_ir_id_t;
    memset(
        desc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_script_ir_id_t>() as ecs_size_t as size_t,
    );
    (*desc).id = id;
    (*desc).eval = (*id).eval;
    (*desc).flag = (*id).flag;
    (*desc).first_eval = (*id).first_eval;
    (*desc).second_eval = (*id).second_eval;
    (*desc).first = (*id).first;
    (*desc).second = (*id).second;
    (*desc).first_symbol = (*id).first_symbol;
    (*desc).second_symbol = (*id).second_symbol;
    (*desc).first_sp = (*id).first_sp;
    (*desc).second_sp = (*id).second_sp;
    (*desc).first_reg = first_reg;
    (*desc).second_reg = second_reg;
    (*desc).index_reg = index_reg;
    (*desc).component_slot = component_slot;
    (*desc).resolved = (*id).eval != 0 as ecs_id_t;
    (*desc).has_second = !(*id).second.is_null();
    (*desc).dynamic = !(*id).first_expr.is_null() || !(*id).second_expr.is_null()
        || !(*id).index_expr.is_null() || (*id).first_symbol != -(1 as int32_t)
        || (*id).second_symbol != -(1 as int32_t) || (*id).first_sp != -(1 as int32_t)
        || (*id).second_sp != -(1 as int32_t) || (*id).eval == 0;
    if !(*desc).dynamic && (*id).eval != 0 && is_component as ::core::ffi::c_int != 0 {
        let mut cr: *mut ecs_component_record_t = flecs_components_ensure(
            (*c).world,
            (*id).eval,
        );
        if !cr.is_null() && !(*cr).type_info.is_null() {
            (*desc).ti = (*cr).type_info;
            (*desc).needs_set = (*(*desc).ti).hooks.on_replace.is_some();
        }
        if !(*desc).has_second {
            (*desc).visitor = ecs_has_id(
                (*c).world,
                (*id).eval as ecs_entity_t,
                FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
            );
        }
    }
    return ecs_vec_count(&raw mut (*(*c).ir).ids) - 1 as int32_t;
}
unsafe extern "C" fn flecs_irc_id_needs_expr(mut id: *const ecs_script_id_t) -> bool {
    return !(*id).first_expr.is_null() || !(*id).second_expr.is_null()
        || !(*id).index_expr.is_null();
}
unsafe extern "C" fn flecs_irc_compile_dynamic_initializer(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_initializer_t,
    mut dst: int32_t,
) {
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*node).elements,
    ) as *mut ecs_expr_initializer_element_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).elements);
    flecs_irc_emit(
        c,
        EcsIrDynPush,
        dst,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut elem: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
            as *mut ecs_expr_initializer_element_t;
        if i != 0 {
            flecs_irc_emit(
                c,
                EcsIrDynNext,
                dst,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
        }
        if !(*elem).key.is_null() {
            let mut key: int32_t = flecs_irc_compile_tmp(c, (*elem).key);
            flecs_irc_emit(
                c,
                EcsIrDynKey,
                key,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
        } else if !(*elem).member.is_null() {
            let mut op: int32_t = flecs_irc_emit(
                c,
                EcsIrDynMember,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            let ref mut fresh7 = (*flecs_irc_op(c, op)).imm.str_0;
            *fresh7 = (*elem).member;
        }
        if (*(*elem).value).kind as ::core::ffi::c_uint
            == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            flecs_irc_compile_dynamic_initializer(
                c,
                (*elem).value as *mut ecs_expr_initializer_t,
                dst,
            );
        } else {
            let mut swizzle: *mut ecs_expr_swizzle_t = flecs_expr_expand_swizzle_get(
                (*elem).value,
            );
            if !swizzle.is_null() {
                let mut left: int32_t = flecs_irc_compile_tmp(c, (*swizzle).left);
                let mut op_0: int32_t = flecs_irc_emit(
                    c,
                    EcsIrDynSwizzle,
                    left,
                    0 as int32_t,
                    0 as int32_t,
                    node as *const ::core::ffi::c_void,
                );
                let ref mut fresh8 = (*flecs_irc_op(c, op_0)).imm.ptr;
                *fresh8 = swizzle as *mut ::core::ffi::c_void;
            } else {
                let mut value: int32_t = flecs_irc_compile_tmp(c, (*elem).value);
                flecs_irc_emit(
                    c,
                    EcsIrDynSet,
                    value,
                    0 as int32_t,
                    0 as int32_t,
                    node as *const ::core::ffi::c_void,
                );
            }
        }
        i += 1;
    }
    flecs_irc_emit(
        c,
        EcsIrDynPop,
        dst,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_static_initializer(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_initializer_t,
    mut dst: int32_t,
) {
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*node).elements,
    ) as *mut ecs_expr_initializer_element_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).elements);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut elem: *mut ecs_expr_initializer_element_t = elems.offset(i as isize)
            as *mut ecs_expr_initializer_element_t;
        if (*elem).value.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"elem->value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                232 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(*elem).value.is_null() {} else {
                __assert_fail(
                    b"elem->value != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    232 as ::core::ffi::c_uint,
                    b"void flecs_irc_compile_static_initializer(ecs_script_ir_compiler_t *, ecs_expr_initializer_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut offset: int32_t = flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            false_0 != 0,
            (*elem).offset as uint64_t,
            b"illegal conversion from value (elem->offset) to type int32_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int32_t;
        if (*(*elem).value).kind as ::core::ffi::c_uint
            == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut inner: *mut ecs_expr_initializer_t = (*elem).value
                as *mut ecs_expr_initializer_t;
            if (*inner).is_dynamic {
                let mut member: int32_t = flecs_irc_reg(c);
                flecs_irc_emit(
                    c,
                    EcsIrMember,
                    member,
                    dst,
                    offset,
                    inner as *const ::core::ffi::c_void,
                );
                flecs_irc_compile_initializer(c, inner, member);
            } else {
                flecs_irc_compile_static_initializer(c, inner, dst);
            }
        } else {
            let mut swizzle: *mut ecs_expr_swizzle_t = flecs_expr_expand_swizzle_get(
                (*elem).value,
            );
            if !swizzle.is_null() {
                let mut left: int32_t = flecs_irc_compile_tmp(c, (*swizzle).left);
                let mut op: int32_t = flecs_irc_emit(
                    c,
                    EcsIrInitSwizzle,
                    dst,
                    offset,
                    left,
                    node as *const ::core::ffi::c_void,
                );
                let ref mut fresh9 = (*flecs_irc_op(c, op)).imm.ptr;
                *fresh9 = swizzle as *mut ::core::ffi::c_void;
            } else if (*(*elem).value).kind as ::core::ffi::c_uint
                == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut value: *mut ecs_expr_value_node_t = (*elem).value
                    as *mut ecs_expr_value_node_t;
                let mut op_0: int32_t = flecs_irc_emit(
                    c,
                    EcsIrInitConst,
                    dst,
                    offset,
                    0 as int32_t,
                    (*elem).value as *const ::core::ffi::c_void,
                );
                let ref mut fresh10 = (*flecs_irc_op(c, op_0)).imm.ptr;
                *fresh10 = (*value).ptr;
            } else {
                let mut value_0: int32_t = flecs_irc_compile_tmp(c, (*elem).value);
                let mut op_1: int32_t = flecs_irc_emit(
                    c,
                    EcsIrInitAssign,
                    dst,
                    offset,
                    value_0,
                    (*elem).value as *const ::core::ffi::c_void,
                );
                let ref mut fresh11 = (*flecs_irc_op(c, op_1)).imm.ptr;
                *fresh11 = node as *mut ::core::ffi::c_void;
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_irc_compile_initializer(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_initializer_t,
    mut dst: int32_t,
) {
    if !(*node).is_dynamic {
        flecs_irc_compile_static_initializer(c, node, dst);
        return;
    }
    flecs_irc_emit(
        c,
        EcsIrDynBegin,
        dst,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    flecs_irc_compile_dynamic_initializer(c, node, dst);
    flecs_irc_emit(
        c,
        EcsIrDynEnd,
        dst,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_interpolated_string(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_interpolated_string_t,
    mut dst: int32_t,
) {
    flecs_irc_emit(
        c,
        EcsIrStrBegin,
        dst,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).fragments);
    let mut fragments: *mut ecs_expr_fragment_t = ecs_vec_first(
        &raw mut (*node).fragments,
    ) as *mut ecs_expr_fragment_t;
    let mut current_block_13: u64;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut fragment: *mut ::core::ffi::c_char = (*fragments.offset(i as isize))
            .text;
        if !fragment.is_null() {
            let mut op: int32_t = flecs_irc_emit(
                c,
                EcsIrStrFrag,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            let ref mut fresh12 = (*flecs_irc_op(c, op)).imm.str_0;
            *fresh12 = fragment;
        }
        if !(*fragments.offset(i as isize)).expr.is_null() {
            let mut expr: *mut ecs_expr_node_t = (*fragments.offset(i as isize)).expr;
            let mut format: *mut ecs_expr_format_t = &raw mut (*fragments
                .offset(i as isize))
                .format;
            if !(*format).is_present
                && (*expr).kind as ::core::ffi::c_uint
                    == EcsExprCast as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*expr).type_0 == FLECS_IDecs_string_tID_
            {
                let mut inner: *mut ecs_expr_node_t = (*(expr as *mut ecs_expr_cast_t))
                    .expr;
                let mut size: int32_t = 0;
                let mut cls: flecs_expr_num_class_t = (if (*inner).type_0
                    == FLECS_IDecs_char_tID_
                {
                    EcsExprNumChar as ::core::ffi::c_int as ::core::ffi::c_uint
                } else {
                    flecs_expr_num_class((*inner).type_0, &raw mut size)
                        as ::core::ffi::c_uint
                }) as flecs_expr_num_class_t;
                if cls as u64 != 0 {
                    let mut src: int32_t = flecs_irc_compile_tmp(c, inner);
                    let mut op_0: int32_t = flecs_irc_emit(
                        c,
                        EcsIrStrCast,
                        src,
                        0 as int32_t,
                        0 as int32_t,
                        inner as *const ::core::ffi::c_void,
                    );
                    (*flecs_irc_op(c, op_0)).flags = cls as uint16_t;
                    if cls as ::core::ffi::c_uint
                        != EcsExprNumChar as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        let ref mut fresh13 = (*flecs_irc_op(c, op_0)).imm.cast;
                        *fresh13 = flecs_expr_cast_handler(
                            (*inner).type_0,
                            if cls as ::core::ffi::c_uint
                                == EcsExprNumSigned as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                FLECS_IDecs_i64_tID_
                            } else if cls as ::core::ffi::c_uint
                                == EcsExprNumUnsigned as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                FLECS_IDecs_u64_tID_
                            } else {
                                FLECS_IDecs_f64_tID_
                            },
                        );
                    }
                    current_block_13 = 16559507199688588974;
                } else {
                    current_block_13 = 8831408221741692167;
                }
            } else {
                current_block_13 = 8831408221741692167;
            }
            match current_block_13 {
                16559507199688588974 => {}
                _ => {
                    let mut value: int32_t = flecs_irc_compile_tmp(c, expr);
                    if (*format).is_present {
                        let mut width: int32_t = flecs_irc_compile_tmp(
                            c,
                            (*format).width,
                        );
                        let mut precision: int32_t = flecs_irc_compile_tmp(
                            c,
                            (*format).precision,
                        );
                        let mut op_1: int32_t = flecs_irc_emit(
                            c,
                            EcsIrStrFormat,
                            value,
                            width,
                            precision,
                            expr as *const ::core::ffi::c_void,
                        );
                        let ref mut fresh14 = (*flecs_irc_op(c, op_1)).imm.ptr;
                        *fresh14 = format as *mut ::core::ffi::c_void;
                    } else {
                        flecs_irc_emit(
                            c,
                            EcsIrStrValue,
                            value,
                            0 as int32_t,
                            0 as int32_t,
                            expr as *const ::core::ffi::c_void,
                        );
                    }
                }
            }
        }
        i += 1;
    }
    flecs_irc_emit(
        c,
        EcsIrStrEnd,
        dst,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_args(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_function_t,
    mut count: *mut int32_t,
) -> int32_t {
    let mut method: int32_t = ((*node).node.kind as ::core::ffi::c_uint
        == EcsExprMethod as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
    let mut i: int32_t = 0;
    let mut argc: int32_t = ecs_vec_count(&raw mut (*(*node).args).elements);
    let mut first: int32_t = (*c).reg_count;
    *count = argc + method;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < *count {
        flecs_irc_reg(c);
        i += 1;
    }
    if method != 0 {
        flecs_irc_compile_expr(c, (*node).left, first, false_0 != 0);
    }
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*(*node).args).elements,
    ) as *mut ecs_expr_initializer_element_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < argc {
        flecs_irc_compile_expr(
            c,
            (*elems.offset(i as isize)).value,
            first + method + i,
            false_0 != 0,
        );
        i += 1;
    }
    return first;
}
unsafe extern "C" fn flecs_irc_compile_call(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_function_t,
    mut dst: int32_t,
    mut in_place: bool,
) {
    let mut count: int32_t = 0;
    let mut first: int32_t = flecs_irc_compile_args(c, node, &raw mut count);
    let mut op: int32_t = flecs_irc_emit(
        c,
        EcsIrCall,
        dst,
        first,
        count,
        node as *const ::core::ffi::c_void,
    );
    (*flecs_irc_op(c, op)).flags = ((if in_place as ::core::ffi::c_int != 0 {
        EcsIrInPlace
    } else {
        0 as ::core::ffi::c_uint
    })
        | (if (*node).node.kind as ::core::ffi::c_uint
            == EcsExprMethod as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            EcsIrCallMethod
        } else {
            0 as ::core::ffi::c_uint
        })) as uint16_t;
}
unsafe extern "C" fn flecs_irc_patch_jumps(
    mut c: *mut ecs_script_ir_compiler_t,
    mut jumps: *mut ecs_vec_t,
) {
    let mut i: int32_t = 0;
    let mut end: int32_t = flecs_irc_pc(c);
    let mut jump_ops: *mut int32_t = ecs_vec_first(jumps) as *mut int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < ecs_vec_count(jumps) {
        (*flecs_irc_op(c, *jump_ops.offset(i as isize))).a = end;
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        jumps,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    );
}
unsafe extern "C" fn flecs_irc_compile_match(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_match_t,
    mut dst: int32_t,
    mut in_place: bool,
) {
    let mut value: int32_t = flecs_irc_compile_tmp(c, (*node).expr);
    let mut jumps: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut jumps,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<int32_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*node).elements);
    let mut elems: *mut ecs_expr_match_element_t = ecs_vec_first(
        &raw mut (*node).elements,
    ) as *mut ecs_expr_match_element_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut compare: int32_t = flecs_irc_compile_tmp(
            c,
            (*elems.offset(i as isize)).compare,
        );
        let mut cmp: int32_t = flecs_irc_emit(
            c,
            EcsIrMatchCmp,
            value,
            compare,
            0 as int32_t,
            node as *const ::core::ffi::c_void,
        );
        flecs_irc_compile_expr(c, (*elems.offset(i as isize)).expr, dst, in_place);
        *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut jumps,
            ::core::mem::size_of::<int32_t>() as ecs_size_t,
        ) as *mut int32_t)
            .offset(0 as ::core::ffi::c_int as isize) = flecs_irc_emit(
            c,
            EcsIrJump,
            0 as int32_t,
            0 as int32_t,
            0 as int32_t,
            node as *const ::core::ffi::c_void,
        );
        (*flecs_irc_op(c, cmp)).c = flecs_irc_pc(c);
        i += 1;
    }
    if !(*node).any.expr.is_null() {
        flecs_irc_compile_expr(c, (*node).any.expr, dst, in_place);
    } else {
        flecs_irc_emit(
            c,
            EcsIrMatchFail,
            value,
            0 as int32_t,
            0 as int32_t,
            node as *const ::core::ffi::c_void,
        );
    }
    flecs_irc_patch_jumps(c, &raw mut jumps);
}
unsafe extern "C" fn flecs_irc_compile_binary(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_binary_t,
    mut dst: int32_t,
    mut in_place: bool,
) {
    let mut place: uint16_t = (if in_place as ::core::ffi::c_int != 0 {
        EcsIrInPlace
    } else {
        0 as ::core::ffi::c_uint
    }) as uint16_t;
    let mut left: int32_t = flecs_irc_compile_tmp(c, (*node).left);
    let mut skip: int32_t = -(1 as int32_t);
    if (*node).vector_count == 0 && (*(*node).left).type_0 == FLECS_IDecs_bool_tID_
        && ((*node).operator as ::core::ffi::c_uint
            == EcsTokAnd as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).operator as ::core::ffi::c_uint
                == EcsTokOr as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        skip = flecs_irc_emit(
            c,
            (if (*node).operator as ::core::ffi::c_uint
                == EcsTokAnd as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                EcsIrJumpIfFalse as ::core::ffi::c_int
            } else {
                EcsIrJumpIfTrue as ::core::ffi::c_int
            }) as ecs_script_ir_op_kind_t,
            left,
            0 as int32_t,
            dst,
            node as *const ::core::ffi::c_void,
        );
        (*flecs_irc_op(c, skip)).flags = place;
    }
    let mut right: int32_t = flecs_irc_compile_tmp(c, (*node).right);
    let mut op: int32_t = flecs_irc_emit(
        c,
        EcsIrBinary,
        dst,
        left,
        right,
        node as *const ::core::ffi::c_void,
    );
    (*flecs_irc_op(c, op)).flags = ((*node).operator as uint32_t
        | (if in_place as ::core::ffi::c_int != 0 {
            EcsIrBinaryInPlace as uint32_t
        } else {
            0 as uint32_t
        })) as uint16_t;
    let mut size: int32_t = 0;
    let mut class: flecs_expr_num_class_t = flecs_expr_num_class(
        (*(*node).left).type_0,
        &raw mut size,
    );
    if (*node).vector_count == 0 && class as ::core::ffi::c_uint != 0
        && ((*node).node.type_0 == (*(*node).left).type_0
            || (*node).node.type_0 == FLECS_IDecs_bool_tID_)
    {
        static mut kinds: [[uint16_t; 9]; 4] = [
            [0; 9],
            [
                0,
                EcsIrBinaryI8 as ::core::ffi::c_int as uint16_t,
                EcsIrBinaryI16 as ::core::ffi::c_int as uint16_t,
                0,
                EcsIrBinaryI32 as ::core::ffi::c_int as uint16_t,
                0,
                0,
                0,
                EcsIrBinaryI64 as ::core::ffi::c_int as uint16_t,
            ],
            [
                0,
                EcsIrBinaryU8 as ::core::ffi::c_int as uint16_t,
                EcsIrBinaryU16 as ::core::ffi::c_int as uint16_t,
                0,
                EcsIrBinaryU32 as ::core::ffi::c_int as uint16_t,
                0,
                0,
                0,
                EcsIrBinaryU64 as ::core::ffi::c_int as uint16_t,
            ],
            [
                0,
                0,
                0,
                0,
                EcsIrBinaryF32 as ::core::ffi::c_int as uint16_t,
                0,
                0,
                0,
                EcsIrBinaryF64 as ::core::ffi::c_int as uint16_t,
            ],
        ];
        (*flecs_irc_op(c, op)).kind = kinds[class as usize][size as usize];
    }
    if skip != -(1 as int32_t) {
        (*flecs_irc_op(c, skip)).b = flecs_irc_pc(c);
    }
}
unsafe extern "C" fn flecs_irc_compile_expr(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_expr_node_t,
    mut dst: int32_t,
    mut in_place: bool,
) {
    if node.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"node != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            488 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !node.is_null() {} else {
            __assert_fail(
                b"node != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                488 as ::core::ffi::c_uint,
                b"void flecs_irc_compile_expr(ecs_script_ir_compiler_t *, ecs_expr_node_t *, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut place: uint16_t = (if in_place as ::core::ffi::c_int != 0 {
        EcsIrInPlace
    } else {
        0 as ::core::ffi::c_uint
    }) as uint16_t;
    let mut op: int32_t = 0;
    match (*node).kind as ::core::ffi::c_uint {
        0 => {
            op = flecs_irc_emit(
                c,
                EcsIrLoadConst,
                dst,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            let ref mut fresh3 = (*flecs_irc_op(c, op)).imm.ptr;
            *fresh3 = (*(node as *mut ecs_expr_value_node_t)).ptr;
            return;
        }
        1 => {
            flecs_irc_compile_interpolated_string(
                c,
                node as *mut ecs_expr_interpolated_string_t,
                dst,
            );
            return;
        }
        2 | 3 => {
            if !in_place {
                flecs_irc_emit(
                    c,
                    EcsIrInitAlloc,
                    dst,
                    0 as int32_t,
                    0 as int32_t,
                    node as *const ::core::ffi::c_void,
                );
            }
            flecs_irc_compile_initializer(c, node as *mut ecs_expr_initializer_t, dst);
            return;
        }
        4 => {
            let mut src: int32_t = flecs_irc_compile_tmp(
                c,
                (*(node as *mut ecs_expr_unary_t)).expr,
            );
            op = flecs_irc_emit(
                c,
                EcsIrUnary,
                dst,
                src,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).flags = place;
            return;
        }
        5 => {
            flecs_irc_compile_binary(c, node as *mut ecs_expr_binary_t, dst, in_place);
            return;
        }
        6 => {
            let mut n: *mut ecs_expr_identifier_t = node as *mut ecs_expr_identifier_t;
            if !(*n).expr.is_null() {
                flecs_irc_compile_expr(c, (*n).expr, dst, in_place);
                return;
            }
            op = flecs_irc_emit(
                c,
                (if (*n).symbol != -(1 as int32_t) {
                    EcsIrLoadSymbol as ::core::ffi::c_int
                } else {
                    EcsIrLookup as ::core::ffi::c_int
                }) as ecs_script_ir_op_kind_t,
                dst,
                (*n).symbol,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            let ref mut fresh4 = (*flecs_irc_op(c, op)).imm.str_0;
            *fresh4 = (*n).value;
            (*flecs_irc_op(c, op)).flags = (place as ::core::ffi::c_uint
                | (if (*node).type_0 == FLECS_IDecs_entity_tID_ {
                    EcsIrIdDirect
                } else {
                    0 as ::core::ffi::c_uint
                })) as uint16_t;
            return;
        }
        7 => {
            flecs_irc_emit(
                c,
                EcsIrLoadVar,
                dst,
                (*(node as *mut ecs_expr_variable_t)).sp,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            return;
        }
        8 => {
            let mut n_0: *mut ecs_expr_variable_t = node as *mut ecs_expr_variable_t;
            op = flecs_irc_emit(
                c,
                EcsIrLoadGlobal,
                dst,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).imm.entity = (*n_0).global;
            (*flecs_irc_op(c, op)).flags = (if (*n_0).global_component
                == FLECS_IDEcsScriptMutVarID_
            {
                EcsIrGlobalMut
            } else {
                0 as ::core::ffi::c_uint
            }) as uint16_t;
            return;
        }
        9 | 10 => {
            flecs_irc_compile_call(c, node as *mut ecs_expr_function_t, dst, in_place);
            return;
        }
        11 => {
            let mut n_1: *mut ecs_expr_function_t = node as *mut ecs_expr_function_t;
            let mut args: *mut ecs_expr_node_t = (*n_1).args as *mut ecs_expr_node_t;
            let mut has_type: bool = !(*n_1).args.is_null()
                && !(*(*n_1).args).node.type_info.is_null();
            let mut has_args: bool = !(*n_1).args.is_null()
                && ecs_vec_count(&raw mut (*(*n_1).args).elements) != 0 as int32_t;
            let mut from_var: bool = !flecs_expr_template_ref_var((*n_1).left).is_null();
            if !from_var && (*node).type_0 != FLECS_IDecs_script_template_ref_tID_ {
                flecs_irc_compile_expr(c, args, dst, in_place);
                return;
            }
            let mut src_0: int32_t = flecs_irc_compile_tmp(
                c,
                if from_var as ::core::ffi::c_int != 0 {
                    (*n_1).left
                } else if has_type as ::core::ffi::c_int != 0 {
                    args
                } else {
                    ::core::ptr::null_mut::<ecs_expr_node_t>()
                },
            );
            op = flecs_irc_emit(
                c,
                EcsIrTemplateRef,
                dst,
                src_0,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).flags = (place as ::core::ffi::c_uint
                | (if from_var as ::core::ffi::c_int != 0 {
                    EcsIrTemplateRefVar
                } else {
                    0 as ::core::ffi::c_uint
                })) as uint16_t;
            (*flecs_irc_op(c, op)).imm.entity = (*n_1).calldata.function;
            if from_var as ::core::ffi::c_int != 0 && has_args as ::core::ffi::c_int != 0
            {
                let mut value: int32_t = flecs_irc_reg(c);
                flecs_irc_emit(
                    c,
                    EcsIrTemplateRefValue,
                    value,
                    dst,
                    0 as int32_t,
                    args as *const ::core::ffi::c_void,
                );
                flecs_irc_compile_expr(c, args, value, true_0 != 0);
            }
            return;
        }
        12 => {
            let mut n_2: *mut ecs_expr_member_t = node as *mut ecs_expr_member_t;
            let mut src_1: int32_t = flecs_irc_compile_tmp(c, (*n_2).left);
            flecs_irc_emit(
                c,
                EcsIrMember,
                dst,
                src_1,
                flecs_ito_(
                    ::core::mem::size_of::<int32_t>() as size_t,
                    flecs_signed_int32_t__ != 0,
                    false_0 != 0,
                    (*n_2).offset as uint64_t,
                    b"illegal conversion from value (n->offset) to type int32_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int32_t,
                node as *const ::core::ffi::c_void,
            );
            return;
        }
        13 => {
            let mut src_2: int32_t = flecs_irc_compile_tmp(
                c,
                (*(node as *mut ecs_expr_swizzle_t)).left,
            );
            op = flecs_irc_emit(
                c,
                EcsIrSwizzle,
                dst,
                src_2,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).flags = place;
            return;
        }
        14 => {
            let mut n_3: *mut ecs_expr_element_t = node as *mut ecs_expr_element_t;
            let mut left: int32_t = flecs_irc_compile_tmp(c, (*n_3).left);
            let mut index: int32_t = flecs_irc_compile_tmp(c, (*n_3).index);
            op = flecs_irc_emit(
                c,
                EcsIrElement,
                dst,
                left,
                index,
                node as *const ::core::ffi::c_void,
            );
            let mut type_0: *const EcsType = ecs_get_id(
                (*c).world,
                (*(*n_3).left).type_0,
                FLECS_IDEcsTypeID_ as ecs_id_t,
            ) as *const EcsType;
            if !type_0.is_null()
                && (*type_0).kind as ::core::ffi::c_uint
                    == EcsMapType as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*flecs_irc_op(c, op)).flags = EcsIrElementMap as uint16_t;
            } else if !type_0.is_null()
                && (*type_0).kind as ::core::ffi::c_uint
                    == EcsVectorType as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*flecs_irc_op(c, op)).flags = EcsIrElementVector as uint16_t;
            }
            return;
        }
        15 => {
            let mut n_4: *mut ecs_expr_element_t = node as *mut ecs_expr_element_t;
            let mut left_0: int32_t = flecs_irc_compile_tmp(c, (*n_4).left);
            let mut index_0: *mut ecs_expr_node_t = (*n_4).index;
            if !index_0.is_null()
                && (*index_0).kind as ::core::ffi::c_uint
                    == EcsExprIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                index_0 = (*(index_0 as *mut ecs_expr_identifier_t)).expr;
            }
            let mut component: ecs_entity_t = 0;
            if !index_0.is_null() {
                if !((*index_0).kind as ::core::ffi::c_uint
                    == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"index->kind == EcsExprValue\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        614 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if (*index_0).kind as ::core::ffi::c_uint
                        == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
                    {} else {
                        __assert_fail(
                            b"index->kind == EcsExprValue\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            614 as ::core::ffi::c_uint,
                            b"void flecs_irc_compile_expr(ecs_script_ir_compiler_t *, ecs_expr_node_t *, int32_t, _Bool)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                component = (*(index_0 as *mut ecs_expr_value_node_t)).storage.entity;
            } else {
                component = (*node).type_0;
            }
            op = flecs_irc_emit(
                c,
                EcsIrComponentGet,
                dst,
                left_0,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).imm.entity = component;
            return;
        }
        16 => {
            let mut n_5: *mut ecs_expr_has_t = node as *mut ecs_expr_has_t;
            let mut left_1: int32_t = flecs_irc_compile_tmp(c, (*n_5).left);
            op = flecs_irc_emit(
                c,
                EcsIrHas,
                dst,
                left_1,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).imm.id = (*n_5).id;
            (*flecs_irc_op(c, op)).flags = place;
            return;
        }
        17 | 18 => {
            let mut n_6: *mut ecs_expr_cast_t = node as *mut ecs_expr_cast_t;
            let mut src_3: int32_t = flecs_irc_compile_tmp(c, (*n_6).expr);
            let mut size: int32_t = 0;
            let mut number: bool = (*node).kind as ::core::ffi::c_uint
                == EcsExprCastNumber as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*(*n_6).expr).type_0 == FLECS_IDecs_bool_tID_
                    && flecs_expr_num_class((*node).type_0, &raw mut size)
                        as ::core::ffi::c_uint
                        != EcsExprNumNone as ::core::ffi::c_int as ::core::ffi::c_uint;
            op = flecs_irc_emit(
                c,
                (if number as ::core::ffi::c_int != 0 {
                    EcsIrCastNumber as ::core::ffi::c_int
                } else {
                    EcsIrCast as ::core::ffi::c_int
                }) as ecs_script_ir_op_kind_t,
                dst,
                src_3,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).flags = place;
            if number {
                let ref mut fresh5 = (*flecs_irc_op(c, op)).imm.cast;
                *fresh5 = flecs_expr_cast_handler((*(*n_6).expr).type_0, (*node).type_0);
            }
            return;
        }
        19 => {
            flecs_irc_compile_match(c, node as *mut ecs_expr_match_t, dst, in_place);
            return;
        }
        20 => {
            let mut n_7: *mut ecs_expr_range_t = node as *mut ecs_expr_range_t;
            let mut from: int32_t = flecs_irc_compile_tmp(c, (*n_7).from);
            let mut to: int32_t = flecs_irc_compile_tmp(c, (*n_7).to);
            op = flecs_irc_emit(
                c,
                EcsIrRange,
                dst,
                from,
                to,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).flags = place;
            return;
        }
        21 => {
            let mut entry: int32_t = flecs_irc_entry_add(
                c,
                (*(node as *mut ecs_expr_new_t)).entity as *const ::core::ffi::c_void,
                EcsIrEntryEntity,
            );
            op = flecs_irc_emit(
                c,
                EcsIrNew,
                dst,
                entry,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            (*flecs_irc_op(c, op)).flags = place;
            return;
        }
        22 => {
            op = flecs_irc_emit(
                c,
                EcsIrScript,
                dst,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            let ref mut fresh6 = (*flecs_irc_op(c, op)).imm.ptr;
            *fresh6 = (*(node as *mut ecs_expr_script_t)).script
                as *mut ::core::ffi::c_void;
            (*flecs_irc_op(c, op)).flags = place;
            return;
        }
        _ => {}
    }
    ecs_abort_(
        7 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0" as *const u8
            as *const ::core::ffi::c_char,
        675 as int32_t,
        b"corrupt expression node kind\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_irc_expr_borrows(mut expr: *mut ecs_expr_node_t) -> bool {
    match (*expr).kind as ::core::ffi::c_uint {
        0 | 7 | 8 | 12 | 14 | 15 => return true_0 != 0,
        6 => {
            let mut id: *mut ecs_expr_identifier_t = expr as *mut ecs_expr_identifier_t;
            return if !(*id).expr.is_null() {
                flecs_irc_expr_borrows((*id).expr) as ::core::ffi::c_int
            } else {
                false_0
            } != 0;
        }
        19 => {
            let mut m: *mut ecs_expr_match_t = expr as *mut ecs_expr_match_t;
            let mut i: int32_t = 0;
            let mut count: int32_t = ecs_vec_count(&raw mut (*m).elements);
            let mut elems: *mut ecs_expr_match_element_t = ecs_vec_first(
                &raw mut (*m).elements,
            ) as *mut ecs_expr_match_element_t;
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                if flecs_irc_expr_borrows((*elems.offset(i as isize)).expr) {
                    return true_0 != 0;
                }
                i += 1;
            }
            return if !(*m).any.expr.is_null() {
                flecs_irc_expr_borrows((*m).any.expr) as ::core::ffi::c_int
            } else {
                false_0
            } != 0;
        }
        _ => return false_0 != 0,
    };
}
unsafe extern "C" fn flecs_irc_type_matches(
    mut c: *mut ecs_script_ir_compiler_t,
    mut expr: *mut ecs_expr_node_t,
    mut type_0: ecs_entity_t,
) -> bool {
    if type_0 == 0 {
        return false_0 != 0;
    }
    if flecs_irc_expr_borrows(expr) {
        return false_0 != 0;
    }
    if (*expr).type_0 == type_0 {
        return true_0 != 0;
    }
    if (*expr).kind as ::core::ffi::c_uint
        == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*expr).kind as ::core::ffi::c_uint
            == EcsExprEmptyInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return flecs_struct_is_derived_from((*c).world, type_0, (*expr).type_0);
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_irc_expr_begin(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *const ::core::ffi::c_void,
) -> int32_t {
    return flecs_irc_emit(
        c,
        EcsIrExprBegin,
        (*c).reg_count,
        0 as int32_t,
        0 as int32_t,
        node,
    );
}
unsafe extern "C" fn flecs_irc_expr_end(
    mut c: *mut ecs_script_ir_compiler_t,
    mut begin: int32_t,
    mut emit: bool,
) {
    let mut op: *mut ecs_script_ir_op_t = flecs_irc_op(c, begin);
    (*op).b = (*c).reg_count - (*op).a;
    if emit {
        flecs_irc_emit(
            c,
            EcsIrExprEnd,
            0 as int32_t,
            0 as int32_t,
            0 as int32_t,
            ::core::ptr::null::<::core::ffi::c_void>(),
        );
    }
}
unsafe extern "C" fn flecs_irc_compile_body(
    mut c: *mut ecs_script_ir_compiler_t,
    mut scope: *mut ecs_script_scope_t,
    mut flags: uint16_t,
) {
    let mut floor: int32_t = (*c).reg_floor;
    let mut count: int32_t = (*c).reg_count;
    (*c).reg_floor = count;
    flecs_irc_compile_scope(c, scope, flags);
    (*c).reg_floor = floor;
    (*c).reg_count = count;
}
unsafe extern "C" fn flecs_irc_compile_id_op(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *const ::core::ffi::c_void,
    mut id: *mut ecs_script_id_t,
    mut component_slot: int32_t,
    mut kind: ecs_script_ir_op_kind_t,
) {
    let mut expr: bool = flecs_irc_id_needs_expr(id);
    let mut begin: int32_t = if expr as ::core::ffi::c_int != 0 {
        flecs_irc_expr_begin(c, node)
    } else {
        -(1 as int32_t)
    };
    let mut index: int32_t = flecs_irc_id(c, id, false_0 != 0, component_slot);
    let mut op: int32_t = flecs_irc_emit(
        c,
        kind,
        index,
        0 as int32_t,
        0 as int32_t,
        node,
    );
    if expr {
        let mut scope: bool = kind as ::core::ffi::c_uint
            == EcsIrPairScopeEnter as ::core::ffi::c_int as ::core::ffi::c_uint;
        flecs_irc_expr_end(c, begin, !scope);
        (*flecs_irc_op(c, op)).flags = (if scope as ::core::ffi::c_int != 0 {
            EcsIrEndsExpr
        } else {
            0 as ::core::ffi::c_uint
        }) as uint16_t;
    }
}
unsafe extern "C" fn flecs_irc_compile_tag(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_tag_t,
    mut with: bool,
) {
    flecs_irc_compile_id_op(
        c,
        node as *const ::core::ffi::c_void,
        &raw mut (*node).id,
        (*node).component_slot,
        (if with as ::core::ffi::c_int != 0 {
            EcsIrWithTag as ::core::ffi::c_int
        } else {
            EcsIrTag as ::core::ffi::c_int
        }) as ecs_script_ir_op_kind_t,
    );
}
unsafe extern "C" fn flecs_irc_compile_component(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_component_t,
    mut with: bool,
) {
    let mut expr: bool = !(*node).expr.is_null()
        || flecs_irc_id_needs_expr(&raw mut (*node).id) as ::core::ffi::c_int != 0;
    let mut begin: int32_t = if expr as ::core::ffi::c_int != 0 {
        flecs_irc_expr_begin(c, node as *const ::core::ffi::c_void)
    } else {
        -(1 as int32_t)
    };
    let mut id: int32_t = flecs_irc_id(
        c,
        &raw mut (*node).id,
        true_0 != 0,
        (*node).component_slot,
    );
    let mut desc: *const ecs_script_ir_id_t = ecs_vec_get(
        &raw mut (*(*c).ir).ids,
        ::core::mem::size_of::<ecs_script_ir_id_t>() as ecs_size_t,
        id,
    ) as *mut ecs_script_ir_id_t;
    let mut visitor: int32_t = -(1 as int32_t);
    if !with && !(*desc).has_second
        && ((*desc).visitor as ::core::ffi::c_int != 0
            || (*desc).dynamic as ::core::ffi::c_int != 0)
    {
        visitor = flecs_irc_emit(
            c,
            EcsIrComponentVisitor,
            id,
            0 as int32_t,
            0 as int32_t,
            node as *const ::core::ffi::c_void,
        );
        if (*desc).visitor {
            (*flecs_irc_op(c, visitor)).flags = EcsIrVisitorStatic as uint16_t;
        }
    }
    let mut static_visitor: bool = visitor != -(1 as int32_t)
        && (*desc).visitor as ::core::ffi::c_int != 0;
    if !static_visitor && !(*node).expr.is_null() {
        let mut tmp: int32_t = flecs_irc_reg(c);
        let mut op: int32_t = flecs_irc_emit(
            c,
            (if with as ::core::ffi::c_int != 0 {
                EcsIrWithComponentBegin as ::core::ffi::c_int
            } else {
                EcsIrComponentBegin as ::core::ffi::c_int
            }) as ecs_script_ir_op_kind_t,
            id,
            tmp,
            0 as int32_t,
            node as *const ::core::ffi::c_void,
        );
        (*flecs_irc_op(c, op)).flags = (if (*node).is_partial as ::core::ffi::c_int != 0
        {
            EcsIrComponentPartial
        } else {
            0 as ::core::ffi::c_uint
        }) as uint16_t;
        let mut in_place: bool = false;
        if !(*desc).ti.is_null() {
            in_place = flecs_irc_type_matches(c, (*node).expr, (*(*desc).ti).component);
        } else {
            in_place = (*(*node).expr).kind as ::core::ffi::c_uint
                == EcsExprInitializer as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*(*node).expr).kind as ::core::ffi::c_uint
                    == EcsExprEmptyInitializer as ::core::ffi::c_int
                        as ::core::ffi::c_uint;
        }
        let mut value: int32_t = if in_place as ::core::ffi::c_int != 0 {
            tmp
        } else {
            flecs_irc_reg(c)
        };
        flecs_irc_compile_expr(c, (*node).expr, value, in_place);
        flecs_irc_emit(
            c,
            (if with as ::core::ffi::c_int != 0 {
                EcsIrWithComponentEnd as ::core::ffi::c_int
            } else {
                EcsIrComponentEnd as ::core::ffi::c_int
            }) as ecs_script_ir_op_kind_t,
            id,
            value,
            tmp,
            node as *const ::core::ffi::c_void,
        );
    } else if !static_visitor && with as ::core::ffi::c_int != 0 {
        flecs_irc_emit(
            c,
            EcsIrWithComponentBegin,
            id,
            -(1 as int32_t),
            0 as int32_t,
            node as *const ::core::ffi::c_void,
        );
    } else if !static_visitor {
        flecs_irc_emit(
            c,
            EcsIrComponentEnd,
            id,
            -(1 as int32_t),
            -(1 as int32_t),
            node as *const ::core::ffi::c_void,
        );
    }
    if visitor != -(1 as int32_t) {
        (*flecs_irc_op(c, visitor)).b = flecs_irc_pc(c);
    }
    if expr {
        flecs_irc_expr_end(c, begin, true_0 != 0);
    }
}
unsafe extern "C" fn flecs_irc_compile_const(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_var_node_t,
) {
    let mut begin: int32_t = flecs_irc_expr_begin(c, node as *const ::core::ffi::c_void);
    let mut value: int32_t = flecs_irc_compile_tmp(c, (*node).expr);
    let mut op: int32_t = flecs_irc_emit(
        c,
        EcsIrConstEnd,
        value,
        (*node).computed - 1 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    let ref mut fresh16 = (*flecs_irc_op(c, op)).imm.ptr;
    *fresh16 = if (*node).eval_type != 0 {
        ecs_get_type_info((*c).world, (*node).eval_type as ecs_id_t) as uintptr_t
            as *mut ::core::ffi::c_void
    } else {
        NULL
    };
    flecs_irc_expr_end(c, begin, true_0 != 0);
}
unsafe extern "C" fn flecs_irc_compile_await(
    mut c: *mut ecs_script_ir_compiler_t,
    mut stmt: *mut ecs_script_node_t,
) {
    let mut expr: *mut ecs_expr_node_t = ::core::ptr::null_mut::<ecs_expr_node_t>();
    let mut flags: uint16_t = 0 as uint16_t;
    if (*stmt).kind as ::core::ffi::c_uint
        == EcsAstAwait as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        expr = (*(stmt as *mut ecs_script_await_t)).expr;
    } else {
        expr = (*(stmt as *mut ecs_script_var_node_t)).expr;
        flags = (flags as ::core::ffi::c_uint | EcsIrAwaitVar) as uint16_t;
    }
    let mut check: int32_t = flecs_irc_emit(
        c,
        EcsIrAwaitStart,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        stmt as *const ::core::ffi::c_void,
    );
    (*flecs_irc_op(c, check)).flags = flags;
    if expr.is_null()
        || (*expr).kind as ::core::ffi::c_uint
            != EcsExprFunction as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*expr).kind as ::core::ffi::c_uint
                != EcsExprMethod as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut op: int32_t = flecs_irc_emit(
            c,
            EcsIrAwaitLaunch,
            -(1 as int32_t),
            0 as int32_t,
            0 as int32_t,
            stmt as *const ::core::ffi::c_void,
        );
        (*flecs_irc_op(c, op)).flags = flags;
    } else {
        let mut call: *mut ecs_expr_function_t = expr as *mut ecs_expr_function_t;
        let mut begin: int32_t = flecs_irc_expr_begin(
            c,
            stmt as *const ::core::ffi::c_void,
        );
        let mut count: int32_t = 0;
        let mut first: int32_t = flecs_irc_compile_args(c, call, &raw mut count);
        let mut launch: int32_t = flecs_irc_emit(
            c,
            EcsIrAwaitLaunch,
            first,
            count,
            0 as int32_t,
            stmt as *const ::core::ffi::c_void,
        );
        (*flecs_irc_op(c, launch)).flags = flags;
        let ref mut fresh15 = (*flecs_irc_op(c, launch)).imm.ptr;
        *fresh15 = call as *mut ::core::ffi::c_void;
        flecs_irc_expr_end(c, begin, true_0 != 0);
    }
    (*flecs_irc_op(c, check)).b = flecs_irc_pc(c);
    let mut poll: int32_t = flecs_irc_emit(
        c,
        EcsIrAwaitPoll,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        stmt as *const ::core::ffi::c_void,
    );
    (*flecs_irc_op(c, poll)).flags = flags;
}
unsafe extern "C" fn flecs_irc_compile_entity(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_entity_t,
) {
    let mut begin: int32_t = if !(*node).name_expr.is_null() {
        flecs_irc_expr_begin(c, node as *const ::core::ffi::c_void)
    } else {
        -(1 as int32_t)
    };
    let mut name: int32_t = flecs_irc_compile_tmp(c, (*node).name_expr);
    let mut op: int32_t = flecs_irc_emit(
        c,
        EcsIrEntityEnter,
        name,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    if name != -(1 as int32_t) {
        flecs_irc_expr_end(c, begin, false_0 != 0);
        (*flecs_irc_op(c, op)).flags = EcsIrEndsExpr as uint16_t;
    }
    flecs_irc_compile_body(c, (*node).scope, EcsIrScopeEntity as uint16_t);
    flecs_irc_emit(
        c,
        EcsIrLeave,
        EcsIrFrameEntity as ::core::ffi::c_int as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_pair_scope(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_pair_scope_t,
) {
    flecs_irc_compile_id_op(
        c,
        node as *const ::core::ffi::c_void,
        &raw mut (*node).id,
        -(1 as int32_t),
        EcsIrPairScopeEnter,
    );
    flecs_irc_compile_body(c, (*node).scope, 0 as uint16_t);
    flecs_irc_emit(
        c,
        EcsIrLeave,
        EcsIrFramePairScope as ::core::ffi::c_int as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_with(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_with_t,
) {
    flecs_irc_emit(
        c,
        EcsIrWithEnter,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
        &raw mut (*(*node).expressions).stmts,
    ) as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*node).expressions).stmts);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut stmt: *mut ecs_script_node_t = *stmts.offset(i as isize);
        (*c).reg_count = (*c).reg_floor;
        if !(*stmt).skip {
            if (*stmt).kind as ::core::ffi::c_uint
                == EcsAstWithTag as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                flecs_irc_compile_tag(c, stmt as *mut ecs_script_tag_t, true_0 != 0);
            } else {
                if !((*stmt).kind as ::core::ffi::c_uint
                    == EcsAstWithComponent as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"stmt->kind == EcsAstWithComponent\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        945 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if (*stmt).kind as ::core::ffi::c_uint
                        == EcsAstWithComponent as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {} else {
                        __assert_fail(
                            b"stmt->kind == EcsAstWithComponent\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            945 as ::core::ffi::c_uint,
                            b"void flecs_irc_compile_with(ecs_script_ir_compiler_t *, ecs_script_with_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                flecs_irc_compile_component(
                    c,
                    stmt as *mut ecs_script_component_t,
                    true_0 != 0,
                );
            }
        }
        i += 1;
    }
    flecs_irc_emit(
        c,
        EcsIrWithBody,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    flecs_irc_compile_body(c, (*node).scope, 0 as uint16_t);
    flecs_irc_emit(
        c,
        EcsIrLeave,
        EcsIrFrameWith as ::core::ffi::c_int as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_if(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_if_t,
) {
    let mut begin: int32_t = flecs_irc_expr_begin(c, node as *const ::core::ffi::c_void);
    let mut cond: int32_t = flecs_irc_compile_tmp(c, (*node).expr);
    flecs_irc_emit(
        c,
        EcsIrToBool,
        cond,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    flecs_irc_expr_end(c, begin, true_0 != 0);
    let mut enter: int32_t = flecs_irc_emit(
        c,
        EcsIrIfEnter,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    flecs_irc_compile_body(c, (*node).if_true, 0 as uint16_t);
    let mut jump: int32_t = flecs_irc_emit(
        c,
        EcsIrJump,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    (*flecs_irc_op(c, enter)).b = flecs_irc_pc(c);
    flecs_irc_compile_body(c, (*node).if_false, 0 as uint16_t);
    (*flecs_irc_op(c, jump)).a = flecs_irc_pc(c);
    flecs_irc_emit(
        c,
        EcsIrLeave,
        EcsIrFrameIf as ::core::ffi::c_int as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_for(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_for_t,
) {
    let mut begin: int32_t = flecs_irc_expr_begin(c, node as *const ::core::ffi::c_void);
    let mut from: int32_t = flecs_irc_compile_tmp(
        c,
        if !(*node).expr.is_null() { (*node).expr } else { (*node).from },
    );
    let mut to: int32_t = flecs_irc_compile_tmp(
        c,
        if !(*node).expr.is_null() {
            ::core::ptr::null_mut::<ecs_expr_node_t>()
        } else {
            (*node).to
        },
    );
    flecs_irc_expr_end(c, begin, false_0 != 0);
    flecs_irc_emit(
        c,
        EcsIrForEnter,
        from,
        to,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    let mut next: int32_t = flecs_irc_emit(
        c,
        EcsIrForNext,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    (*c).force_depth += 1;
    flecs_irc_compile_body(c, (*node).scope, 0 as uint16_t);
    (*c).force_depth -= 1;
    flecs_irc_emit(
        c,
        EcsIrJump,
        next,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    (*flecs_irc_op(c, next)).a = flecs_irc_pc(c);
    flecs_irc_emit(
        c,
        EcsIrLeave,
        EcsIrFrameFor as ::core::ffi::c_int as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    flecs_irc_emit(
        c,
        EcsIrExprEnd,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_try(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_try_t,
) {
    let mut catch_count: int32_t = ecs_vec_count(&raw mut (*node).catches);
    let mut catch_first: int32_t = ecs_vec_count(&raw mut (*(*c).ir).catches);
    let mut i: int32_t = 0;
    ecs_vec_set_count(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*(*c).ir).catches,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        catch_first + catch_count,
    );
    let mut enter: int32_t = flecs_irc_emit(
        c,
        EcsIrTryEnter,
        catch_first,
        catch_count,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    let mut jumps: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut jumps,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<int32_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_irc_compile_body(c, (*node).try_scope, 0 as uint16_t);
    *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut jumps,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    ) as *mut int32_t)
        .offset(0 as ::core::ffi::c_int as isize) = flecs_irc_emit(
        c,
        EcsIrJump,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < catch_count {
        let mut catch_: *mut ecs_script_catch_t = ecs_vec_get(
            &raw mut (*node).catches,
            ::core::mem::size_of::<ecs_script_catch_t>() as ecs_size_t,
            i,
        ) as *mut ecs_script_catch_t;
        *(ecs_vec_get(
            &raw mut (*(*c).ir).catches,
            ::core::mem::size_of::<int32_t>() as ecs_size_t,
            catch_first + i,
        ) as *mut int32_t)
            .offset(0 as ::core::ffi::c_int as isize) = flecs_irc_pc(c);
        flecs_irc_compile_body(c, (*catch_).scope, 0 as uint16_t);
        *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut jumps,
            ::core::mem::size_of::<int32_t>() as ecs_size_t,
        ) as *mut int32_t)
            .offset(0 as ::core::ffi::c_int as isize) = flecs_irc_emit(
            c,
            EcsIrJump,
            0 as int32_t,
            0 as int32_t,
            0 as int32_t,
            node as *const ::core::ffi::c_void,
        );
        i += 1;
    }
    flecs_irc_patch_jumps(c, &raw mut jumps);
    (*flecs_irc_op(c, enter)).c = flecs_irc_pc(c);
    flecs_irc_emit(
        c,
        EcsIrLeave,
        EcsIrFrameTry as ::core::ffi::c_int as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_while(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_while_t,
) {
    flecs_irc_emit(
        c,
        EcsIrWhileEnter,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    let mut cond_pc: int32_t = flecs_irc_pc(c);
    let mut begin: int32_t = flecs_irc_expr_begin(c, node as *const ::core::ffi::c_void);
    let mut cond: int32_t = flecs_irc_compile_tmp(c, (*node).expr);
    flecs_irc_emit(
        c,
        EcsIrToBool,
        cond,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    flecs_irc_expr_end(c, begin, true_0 != 0);
    let mut next: int32_t = flecs_irc_emit(
        c,
        EcsIrWhileNext,
        0 as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    (*c).force_depth += 1;
    flecs_irc_compile_body(c, (*node).scope, 0 as uint16_t);
    (*c).force_depth -= 1;
    flecs_irc_emit(
        c,
        EcsIrJump,
        cond_pc,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    (*flecs_irc_op(c, next)).a = flecs_irc_pc(c);
    flecs_irc_emit(
        c,
        EcsIrLeave,
        EcsIrFrameWhile as ::core::ffi::c_int as int32_t,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_assign(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_assign_t,
) {
    let mut begin: int32_t = flecs_irc_expr_begin(c, node as *const ::core::ffi::c_void);
    let mut value: int32_t = flecs_irc_compile_tmp(c, (*node).expr);
    flecs_irc_emit(
        c,
        EcsIrAssign,
        value,
        0 as int32_t,
        0 as int32_t,
        node as *const ::core::ffi::c_void,
    );
    flecs_irc_expr_end(c, begin, true_0 != 0);
}
unsafe extern "C" fn flecs_irc_compile_stmt(
    mut c: *mut ecs_script_ir_compiler_t,
    mut scope: *mut ecs_script_scope_t,
    mut index: int32_t,
) {
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(&raw mut (*scope).stmts)
        as *mut *mut ecs_script_node_t;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    let mut node: *mut ecs_script_node_t = *stmts.offset(index as isize);
    (*c).reg_count = (*c).reg_floor;
    let mut marks: int32_t = (*node).region - 1 as int32_t;
    let mut stmt: int32_t = -(1 as int32_t);
    if (*c).force_depth == 0 || (*node).skip as ::core::ffi::c_int != 0 {
        stmt = flecs_irc_emit(
            c,
            EcsIrStmt,
            0 as int32_t,
            0 as int32_t,
            marks,
            node as *const ::core::ffi::c_void,
        );
        let mut op: *mut ecs_script_ir_op_t = flecs_irc_op(c, stmt);
        (*op).imm.u64_0 = (*node).input;
        (*op).flags = ((if flecs_script_stmt_support(node) as ::core::ffi::c_int != 0 {
            EcsIrStmtAlways
        } else {
            0 as ::core::ffi::c_uint
        })
            | (if (*node).skip as ::core::ffi::c_int != 0 {
                EcsIrStmtSkip
            } else {
                0 as ::core::ffi::c_uint
            })) as uint16_t;
    }
    if (*node).skip {
        (*flecs_irc_op(c, stmt)).b = flecs_irc_pc(c);
        return;
    }
    match (*node).kind as ::core::ffi::c_uint {
        0 => {
            flecs_irc_compile_scope(c, node as *mut ecs_script_scope_t, 0 as uint16_t);
        }
        1 => {
            flecs_irc_compile_tag(c, node as *mut ecs_script_tag_t, false_0 != 0);
        }
        2 => {
            flecs_irc_compile_component(
                c,
                node as *mut ecs_script_component_t,
                false_0 != 0,
            );
        }
        3 | 4 => {
            ecs_abort_(
                7 as int32_t,
                b"/home/runner/work/flecs/flecs/src/addons/script/ir/compile.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1104 as int32_t,
                b"invalid context for with expression\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
        5 => {
            flecs_irc_compile_with(c, node as *mut ecs_script_with_t);
        }
        6 => {
            flecs_irc_emit(
                c,
                EcsIrUsing,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
        }
        7 => {
            flecs_irc_emit(
                c,
                EcsIrModule,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
        }
        8 => {
            let mut op_0: int32_t = flecs_irc_emit(
                c,
                EcsIrAnnot,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
            let mut next: *mut ecs_script_node_t = if (index + 1 as int32_t) < count {
                *stmts.offset((index + 1 as int32_t) as isize)
            } else {
                ::core::ptr::null_mut::<ecs_script_node_t>()
            };
            if next.is_null() {
                (*flecs_irc_op(c, op_0)).flags = EcsIrAnnotNoTarget as uint16_t;
            } else if (*next).kind as ::core::ffi::c_uint
                != EcsAstEntity as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*next).kind as ::core::ffi::c_uint
                    != EcsAstTemplate as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*next).kind as ::core::ffi::c_uint
                    != EcsAstAnnotation as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*flecs_irc_op(c, op_0)).flags = EcsIrAnnotBadTarget as uint16_t;
            }
        }
        9 => {
            flecs_irc_entry_add(
                c,
                node as *const ::core::ffi::c_void,
                EcsIrEntryTemplate,
            );
            flecs_irc_emit(
                c,
                EcsIrTemplate,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
        }
        11 => {
            flecs_irc_emit(
                c,
                EcsIrMutCheck,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
        }
        12 => {
            let mut n: *mut ecs_script_var_node_t = node as *mut ecs_script_var_node_t;
            if (*n).is_await {
                flecs_irc_compile_await(c, node);
            } else {
                flecs_irc_compile_const(c, n);
                if (*n).computed != 0 && stmt != -(1 as int32_t) {
                    let mut jump: int32_t = flecs_irc_emit(
                        c,
                        EcsIrJump,
                        0 as int32_t,
                        0 as int32_t,
                        0 as int32_t,
                        node as *const ::core::ffi::c_void,
                    );
                    (*flecs_irc_op(c, stmt)).b = flecs_irc_pc(c);
                    let ref mut fresh1 = (*flecs_irc_op(c, stmt)).flags;
                    *fresh1 = (*fresh1 as ::core::ffi::c_uint | EcsIrStmtCached)
                        as uint16_t;
                    flecs_irc_emit(
                        c,
                        EcsIrConstCached,
                        (*n).computed - 1 as int32_t,
                        stmt + 1 as int32_t,
                        0 as int32_t,
                        node as *const ::core::ffi::c_void,
                    );
                    (*flecs_irc_op(c, jump)).a = flecs_irc_pc(c);
                    stmt = -(1 as ::core::ffi::c_int) as int32_t;
                }
            }
        }
        15 => {
            let mut n_0: *mut ecs_script_entity_t = node as *mut ecs_script_entity_t;
            if !(*n_0).is_type {
                flecs_irc_compile_entity(c, n_0);
            } else {
                flecs_irc_emit(
                    c,
                    EcsIrAnnotClear,
                    0 as int32_t,
                    0 as int32_t,
                    0 as int32_t,
                    node as *const ::core::ffi::c_void,
                );
                if marks != -(1 as int32_t) {
                    flecs_irc_emit(
                        c,
                        EcsIrMark,
                        0 as int32_t,
                        0 as int32_t,
                        marks,
                        node as *const ::core::ffi::c_void,
                    );
                }
            }
        }
        16 => {
            flecs_irc_compile_pair_scope(c, node as *mut ecs_script_pair_scope_t);
        }
        17 => {
            flecs_irc_compile_if(c, node as *mut ecs_script_if_t);
        }
        18 => {
            flecs_irc_compile_for(c, node as *mut ecs_script_for_t);
        }
        20 => {
            flecs_irc_entry_add(
                c,
                node as *const ::core::ffi::c_void,
                EcsIrEntryFunction,
            );
        }
        21 => {
            flecs_irc_compile_await(c, node);
        }
        22 => {
            flecs_irc_compile_try(c, node as *mut ecs_script_try_t);
        }
        23 => {
            flecs_irc_emit(
                c,
                EcsIrContinue,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
        }
        24 => {
            flecs_irc_entry_add(c, node as *const ::core::ffi::c_void, EcsIrEntryAsync);
            flecs_irc_emit(
                c,
                EcsIrAsync,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                node as *const ::core::ffi::c_void,
            );
        }
        25 => {
            flecs_irc_compile_while(c, node as *mut ecs_script_while_t);
        }
        26 => {
            flecs_irc_compile_assign(c, node as *mut ecs_script_assign_t);
        }
        10 | 13 | 14 | 19 | _ => {}
    }
    if stmt != -(1 as int32_t) {
        (*flecs_irc_op(c, stmt)).b = flecs_irc_pc(c);
    }
}
unsafe extern "C" fn flecs_irc_scope_var_count(
    mut scope: *mut ecs_script_scope_t,
) -> int32_t {
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(&raw mut (*scope).stmts)
        as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    let mut result: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (**stmts.offset(i as isize)).kind as ::core::ffi::c_uint
            == EcsAstConst as ::core::ffi::c_int as ::core::ffi::c_uint
            && !(**stmts.offset(i as isize)).skip
        {
            result += 1;
        }
        i += 1;
    }
    return result;
}
unsafe extern "C" fn flecs_irc_compile_scope(
    mut c: *mut ecs_script_ir_compiler_t,
    mut scope: *mut ecs_script_scope_t,
    mut flags: uint16_t,
) {
    let mut enter: int32_t = flecs_irc_emit(
        c,
        EcsIrScopeEnter,
        (*scope).scope_slot,
        flecs_irc_scope_var_count(scope),
        ecs_vec_count(&raw mut (*scope).components),
        scope as *const ::core::ffi::c_void,
    );
    (*flecs_irc_op(c, enter)).flags = flags;
    let ref mut fresh0 = (*flecs_irc_op(c, enter)).imm.ptr;
    *fresh0 = ecs_vec_first(&raw mut (*scope).components);
    (*scope).parent = (*c).scope;
    let mut prev: *mut ecs_script_scope_t = (*c).scope;
    (*c).scope = scope;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    let mut block: int32_t = -(1 as int32_t);
    let mut blocks: bool = count >= 32 as int32_t && (*c).force_depth == 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
            &raw mut (*scope).stmts,
        ) as *mut *mut ecs_script_node_t;
        if blocks as ::core::ffi::c_int != 0 && i % 32 as int32_t == 0 {
            if block != -(1 as int32_t) {
                (*flecs_irc_op(c, block)).b = flecs_irc_pc(c);
            }
            block = flecs_irc_emit(
                c,
                EcsIrStmtBlock,
                0 as int32_t,
                0 as int32_t,
                0 as int32_t,
                scope as *const ::core::ffi::c_void,
            );
        }
        let mut stmt: int32_t = flecs_irc_pc(c);
        flecs_irc_compile_stmt(c, scope, i);
        if block != -(1 as int32_t) {
            let mut stmt_op: *const ecs_script_ir_op_t = flecs_irc_op(c, stmt);
            let mut always: bool = (*stmt_op).flags as ::core::ffi::c_uint
                & (EcsIrStmtAlways | EcsIrStmtCached) != 0;
            if (*stmt_op).c != -(1 as int32_t) {
                let mut region: *const ecs_script_region_t = ecs_vec_get(
                    &raw mut (*(*c).script).regions,
                    ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t,
                    (*stmt_op).c,
                ) as *mut ecs_script_region_t;
                always = (always as ::core::ffi::c_int
                    | ((*region).for_count != 0 as int32_t) as ::core::ffi::c_int)
                    as bool;
            }
            let mut block_op: *mut ecs_script_ir_op_t = flecs_irc_op(c, block);
            (*block_op).imm.u64_0 |= (**stmts.offset(i as isize)).input;
            (*block_op).c += 1;
            if always {
                (*block_op).flags = ((*block_op).flags as ::core::ffi::c_uint
                    | EcsIrStmtAlways) as uint16_t;
            }
        }
        i += 1;
    }
    if block != -(1 as int32_t) {
        (*flecs_irc_op(c, block)).b = flecs_irc_pc(c);
    }
    (*c).scope = prev;
    flecs_irc_emit(
        c,
        EcsIrLeave,
        EcsIrFrameScope as ::core::ffi::c_int as int32_t,
        0 as int32_t,
        0 as int32_t,
        scope as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_irc_compile_function(
    mut c: *mut ecs_script_ir_compiler_t,
    mut node: *mut ecs_script_function_node_t,
) {
    let mut body: *mut ecs_script_scope_t = (*node).body;
    (*body).parent = ::core::ptr::null_mut::<ecs_script_scope_t>();
    (*c).scope = body;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*body).stmts);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_irc_compile_stmt(c, body, i);
        i += 1;
    }
    (*c).scope = ::core::ptr::null_mut::<ecs_script_scope_t>();
    (*c).reg_count = (*c).reg_floor;
    if !(*node).return_expr.is_null() {
        let mut begin: int32_t = flecs_irc_expr_begin(
            c,
            node as *const ::core::ffi::c_void,
        );
        let mut value: int32_t = flecs_irc_compile_tmp(c, (*node).return_expr);
        flecs_irc_expr_end(c, begin, false_0 != 0);
        flecs_irc_emit(
            c,
            EcsIrReturn,
            value,
            0 as int32_t,
            0 as int32_t,
            node as *const ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn flecs_irc_compile_entry(
    mut c: *mut ecs_script_ir_compiler_t,
    mut index: int32_t,
) {
    let mut entry: *mut ecs_script_ir_entry_t = ecs_vec_get(
        &raw mut (*(*c).ir).entries,
        ::core::mem::size_of::<ecs_script_ir_entry_t>() as ecs_size_t,
        index,
    ) as *mut ecs_script_ir_entry_t;
    (*entry).pc = flecs_irc_pc(c);
    let mut kind: ecs_script_ir_entry_kind_t = (*entry).kind;
    let mut node: *const ::core::ffi::c_void = (*entry).node;
    (*c).entry = index;
    (*c).reg_count = 0 as ::core::ffi::c_int as int32_t;
    (*c).reg_floor = 0 as ::core::ffi::c_int as int32_t;
    (*c).reg_max = 0 as ::core::ffi::c_int as int32_t;
    (*c).scope = ::core::ptr::null_mut::<ecs_script_scope_t>();
    (*c).force_depth = 0 as ::core::ffi::c_int as int32_t;
    match kind as ::core::ffi::c_uint {
        0 => {
            flecs_irc_compile_scope(
                c,
                node as uintptr_t as *mut ecs_script_scope_t,
                0 as uint16_t,
            );
        }
        1 => {
            flecs_irc_compile_scope(
                c,
                (*(node as *const ecs_script_template_node_t)).scope,
                0 as uint16_t,
            );
        }
        2 => {
            flecs_irc_compile_entity(c, node as uintptr_t as *mut ecs_script_entity_t);
        }
        3 => {
            flecs_irc_compile_function(
                c,
                node as uintptr_t as *mut ecs_script_function_node_t,
            );
        }
        4 => {
            flecs_irc_compile_scope(
                c,
                (*(node as *const ecs_script_async_t)).scope,
                0 as uint16_t,
            );
        }
        _ => {}
    }
    flecs_irc_emit(c, EcsIrEnd, 0 as int32_t, 0 as int32_t, 0 as int32_t, node);
    entry = ecs_vec_get(
        &raw mut (*(*c).ir).entries,
        ::core::mem::size_of::<ecs_script_ir_entry_t>() as ecs_size_t,
        index,
    ) as *mut ecs_script_ir_entry_t;
    (*entry).reg_count = (*c).reg_max;
}
unsafe extern "C" fn flecs_irc_init(mut ir: *mut ecs_script_ir_t) {
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ir).ops,
        ::core::mem::size_of::<ecs_script_ir_op_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ir_op_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ir).ids,
        ::core::mem::size_of::<ecs_script_ir_id_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ir_id_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ir).catches,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<int32_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ir).entries,
        ::core::mem::size_of::<ecs_script_ir_entry_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ir_entry_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_map_init(&raw mut (*ir).entry_index, ::core::ptr::null_mut::<ecs_allocator_t>());
    (*ir).root_entry = -(1 as ::core::ffi::c_int) as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_free(mut ir: *mut ecs_script_ir_t) {
    if ir.is_null() {
        return;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ir).ops,
        ::core::mem::size_of::<ecs_script_ir_op_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ir).ids,
        ::core::mem::size_of::<ecs_script_ir_id_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ir).catches,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ir).entries,
        ::core::mem::size_of::<ecs_script_ir_entry_t>() as ecs_size_t,
    );
    ecs_map_fini(&raw mut (*ir).entry_index);
    ecs_os_api.free_.expect("non-null function pointer")(ir as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_compile(
    mut script: *mut ecs_script_impl_t,
) -> *mut ecs_script_ir_t {
    let mut ir: *mut ecs_script_ir_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_script_ir_t>() as ecs_size_t)
        as *mut ecs_script_ir_t;
    flecs_irc_init(ir);
    let mut c: ecs_script_ir_compiler_t = ecs_script_ir_compiler_t {
        script: script,
        world: (*script).pub_0.world,
        ir: ir,
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        entry: 0,
        reg_count: 0,
        reg_floor: 0,
        reg_max: 0,
        force_depth: 0,
    };
    (*ir).root_entry = flecs_irc_entry_add(
        &raw mut c,
        (*script).root as *const ::core::ffi::c_void,
        EcsIrEntryRoot,
    );
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < ecs_vec_count(&raw mut (*ir).entries) {
        flecs_irc_compile_entry(&raw mut c, i);
        i += 1;
    }
    return ir;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_ensure(
    mut script: *mut ecs_script_impl_t,
) -> *mut ecs_script_ir_t {
    if (*script).ir.is_null() {
        (*script).ir = flecs_script_ir_compile(script);
    }
    return (*script).ir;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_ir_entry(
    mut ir: *const ecs_script_ir_t,
    mut node: *const ::core::ffi::c_void,
) -> *const ecs_script_ir_entry_t {
    let mut index: *const uint64_t = ecs_map_get(
        &raw const (*ir).entry_index,
        node as ecs_map_key_t,
    );
    return if !index.is_null() {
        ecs_vec_get(
            &raw const (*ir).entries,
            ::core::mem::size_of::<ecs_script_ir_entry_t>() as ecs_size_t,
            *index as int32_t,
        ) as *mut ecs_script_ir_entry_t
    } else {
        ::core::ptr::null_mut::<ecs_script_ir_entry_t>()
    };
}

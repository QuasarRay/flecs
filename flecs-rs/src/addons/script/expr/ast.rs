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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn ecs_vec_init_w_dbg_info(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
        type_name: *const ::core::ffi::c_char,
    );
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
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
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_chrparse(
        in_0: *const ::core::ffi::c_char,
        out: *mut ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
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
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    static mut FLECS_IDecs_script_template_ref_tID_: ecs_entity_t;
    static FLECS_IDEcsTypeID_: ecs_entity_t;
    static FLECS_IDEcsStructID_: ecs_entity_t;
    static FLECS_IDEcsOpaqueID_: ecs_entity_t;
    static FLECS_IDecs_bool_tID_: ecs_entity_t;
    static FLECS_IDecs_char_tID_: ecs_entity_t;
    static FLECS_IDecs_u64_tID_: ecs_entity_t;
    static FLECS_IDecs_i64_tID_: ecs_entity_t;
    static FLECS_IDecs_f64_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    static FLECS_IDecs_value_tID_: ecs_entity_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_1(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_expr_visit_error_(
        script: *const ecs_script_t,
        node: *const ::core::ffi::c_void,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_string_escape(str: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_expr_is_type_integer(type_0: ecs_entity_t) -> bool;
    fn flecs_expr_is_type_number(type_0: ecs_entity_t) -> bool;
    fn flecs_expr_cast_handler(
        from: ecs_entity_t,
        to: ecs_entity_t,
    ) -> flecs_expr_cast_t;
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
pub type flecs_expr_visit_action_t = Option<
    unsafe extern "C" fn(
        *mut *mut ecs_expr_node_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn flecs_expr_ast_new_(
    mut parser: *mut ecs_parser_t,
    mut size: ecs_size_t,
    mut kind: ecs_expr_node_kind_t,
) -> *mut ::core::ffi::c_void {
    if (*parser).script.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"parser->script != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0" as *const u8
                as *const ::core::ffi::c_char,
            20 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*parser).script.is_null() {} else {
            __assert_fail(
                b"parser->script != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                20 as ::core::ffi::c_uint,
                b"void *flecs_expr_ast_new_(ecs_parser_t *, ecs_size_t, ecs_expr_node_kind_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut a: *mut ecs_allocator_t = &raw mut (*(*parser).script).allocator;
    let mut result: *mut ecs_expr_node_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(a, size),
        b"ecs_expr_node_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_expr_node_t;
    (*result).kind = kind;
    (*result).alloc_size = size;
    (*result).pos = (*parser).pos;
    return result as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_value_from(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_node_t,
    mut type_0: ecs_entity_t,
) -> *mut ecs_expr_value_node_t {
    let mut result: *mut ecs_expr_value_node_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*(script as *mut ecs_script_impl_t)).allocator,
            ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
        ),
        b"ecs_expr_value_node_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_expr_value_node_t;
    (*result).ptr = &raw mut (*result).storage.u64_0 as *mut ::core::ffi::c_void;
    (*result).node.kind = EcsExprValue;
    (*result).node.alloc_size = ::core::mem::size_of::<ecs_expr_value_node_t>()
        as ecs_size_t;
    (*result).node.pos = if !node.is_null() {
        (*node).pos
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
    (*result).node.end = if !node.is_null() {
        (*node).end
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
    (*result).node.type_0 = type_0;
    (*result).node.type_info = ecs_get_type_info((*script).world, type_0 as ecs_id_t);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_variable_from(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_node_t,
    mut name: *const ::core::ffi::c_char,
) -> *mut ecs_expr_variable_t {
    let mut result: *mut ecs_expr_variable_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*(script as *mut ecs_script_impl_t)).allocator,
            ::core::mem::size_of::<ecs_expr_variable_t>() as ecs_size_t,
        ),
        b"ecs_expr_variable_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_expr_variable_t;
    (*result).name = name;
    (*result).sp = -(1 as ::core::ffi::c_int) as int32_t;
    (*result).node.kind = EcsExprVariable;
    (*result).node.alloc_size = ::core::mem::size_of::<ecs_expr_variable_t>()
        as ecs_size_t;
    (*result).node.pos = if !node.is_null() {
        (*node).pos
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
    (*result).node.end = if !node.is_null() {
        (*node).end
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_member_from(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_node_t,
    mut name: *const ::core::ffi::c_char,
) -> *mut ecs_expr_member_t {
    let mut result: *mut ecs_expr_member_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*(script as *mut ecs_script_impl_t)).allocator,
            ::core::mem::size_of::<ecs_expr_member_t>() as ecs_size_t,
        ),
        b"ecs_expr_member_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_expr_member_t;
    (*result).node.kind = EcsExprMember;
    (*result).node.alloc_size = ::core::mem::size_of::<ecs_expr_member_t>()
        as ecs_size_t;
    (*result).node.pos = (*node).pos;
    (*result).node.end = (*node).end;
    (*result).left = node;
    (*result).member_name = name;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_swizzle_from(
    mut script: *mut ecs_script_t,
    mut node: *mut ecs_expr_node_t,
    mut left: *mut ecs_expr_node_t,
    mut name: *const ::core::ffi::c_char,
) -> *mut ecs_expr_swizzle_t {
    let mut result: *mut ecs_expr_swizzle_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*(script as *mut ecs_script_impl_t)).allocator,
            ::core::mem::size_of::<ecs_expr_swizzle_t>() as ecs_size_t,
        ),
        b"ecs_expr_swizzle_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_expr_swizzle_t;
    (*result).node.kind = EcsExprSwizzle;
    (*result).node.alloc_size = ::core::mem::size_of::<ecs_expr_swizzle_t>()
        as ecs_size_t;
    (*result).node.pos = (*node).pos;
    (*result).node.end = (*node).end;
    (*result).left = left;
    (*result).name = name;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_bool(
    mut parser: *mut ecs_parser_t,
    mut value: bool,
) -> *mut ecs_expr_value_node_t {
    let mut result: *mut ecs_expr_value_node_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
        EcsExprValue,
    ) as *mut ecs_expr_value_node_t;
    (*result).storage.bool_ = value;
    (*result).ptr = &raw mut (*result).storage.bool_ as *mut ::core::ffi::c_void;
    (*result).node.type_0 = FLECS_IDecs_bool_tID_;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_char(
    mut parser: *mut ecs_parser_t,
    mut value: *const ::core::ffi::c_char,
) -> *mut ecs_expr_value_node_t {
    let mut result: *mut ecs_expr_value_node_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
        EcsExprValue,
    ) as *mut ecs_expr_value_node_t;
    if *value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '\\' as i32
        && *value.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\'' as i32
    {
        (*result).storage.char_ = '\'' as i32 as ::core::ffi::c_char;
    } else {
        let mut ch: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
        let mut ptr: *const ::core::ffi::c_char = flecs_chrparse(value, &raw mut ch);
        if ptr.is_null() {
            flecs_bfree_w_dbg_info(
                if !result.is_null() {
                    flecs_allocator_get(
                        &raw mut (*(*parser).script).allocator,
                        ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
                    )
                } else {
                    ::core::ptr::null_mut::<ecs_block_allocator_t>()
                },
                result as *mut ::core::ffi::c_void,
                b"ecs_expr_value_node_t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<ecs_expr_value_node_t>();
        }
        (*result).storage.char_ = ch;
    }
    (*result).ptr = &raw mut (*result).storage.char_ as *mut ::core::ffi::c_void;
    (*result).node.type_0 = FLECS_IDecs_char_tID_;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_int(
    mut parser: *mut ecs_parser_t,
    mut value: int64_t,
) -> *mut ecs_expr_value_node_t {
    let mut result: *mut ecs_expr_value_node_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
        EcsExprValue,
    ) as *mut ecs_expr_value_node_t;
    (*result).storage.i64_0 = value;
    (*result).ptr = &raw mut (*result).storage.i64_0 as *mut ::core::ffi::c_void;
    (*result).node.type_0 = FLECS_IDecs_i64_tID_;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_uint(
    mut parser: *mut ecs_parser_t,
    mut value: uint64_t,
) -> *mut ecs_expr_value_node_t {
    let mut result: *mut ecs_expr_value_node_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
        EcsExprValue,
    ) as *mut ecs_expr_value_node_t;
    (*result).storage.u64_0 = value;
    (*result).ptr = &raw mut (*result).storage.u64_0 as *mut ::core::ffi::c_void;
    if value > INT64_MAX as uint64_t {
        (*result).node.type_0 = FLECS_IDecs_u64_tID_;
    } else {
        (*result).node.type_0 = FLECS_IDecs_i64_tID_;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_float(
    mut parser: *mut ecs_parser_t,
    mut value: ::core::ffi::c_double,
) -> *mut ecs_expr_value_node_t {
    let mut result: *mut ecs_expr_value_node_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
        EcsExprValue,
    ) as *mut ecs_expr_value_node_t;
    (*result).storage.f64_0 = value;
    (*result).ptr = &raw mut (*result).storage.f64_0 as *mut ::core::ffi::c_void;
    (*result).node.type_0 = FLECS_IDecs_f64_tID_;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_string(
    mut parser: *mut ecs_parser_t,
    mut value: *const ::core::ffi::c_char,
) -> *mut ecs_expr_value_node_t {
    let mut str: *mut ::core::ffi::c_char = value as uintptr_t
        as *mut ::core::ffi::c_char;
    let mut result: *mut ecs_expr_value_node_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
        EcsExprValue,
    ) as *mut ecs_expr_value_node_t;
    (*result).storage.string = str;
    (*result).ptr = &raw mut (*result).storage.string as *mut ::core::ffi::c_void;
    (*result).node.type_0 = FLECS_IDecs_string_tID_;
    if flecs_string_escape(str).is_null() {
        flecs_bfree_w_dbg_info(
            if !result.is_null() {
                flecs_allocator_get(
                    &raw mut (*(*parser).script).allocator,
                    ::core::mem::size_of::<ecs_expr_value_node_t>() as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            result as *mut ::core::ffi::c_void,
            b"ecs_expr_value_node_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<ecs_expr_value_node_t>();
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_interpolated_string(
    mut parser: *mut ecs_parser_t,
    mut value: *const ::core::ffi::c_char,
) -> *mut ecs_expr_interpolated_string_t {
    let mut result: *mut ecs_expr_interpolated_string_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_interpolated_string_t>() as ecs_size_t,
        EcsExprInterpolatedString,
    ) as *mut ecs_expr_interpolated_string_t;
    (*result).value = flecs_strdup(&raw mut (*(*parser).script).allocator, value);
    (*result).buffer = flecs_strdup(&raw mut (*(*parser).script).allocator, value);
    (*result).buffer_size = strlen((*result).buffer) as ecs_size_t + 1 as ecs_size_t;
    (*result).node.type_0 = FLECS_IDecs_string_tID_;
    ecs_vec_init_w_dbg_info(
        &raw mut (*(*parser).script).allocator,
        &raw mut (*result).fragments,
        ::core::mem::size_of::<ecs_expr_fragment_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_expr_fragment_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_initializer(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_initializer_t {
    let mut result: *mut ecs_expr_initializer_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_initializer_t>() as ecs_size_t,
        EcsExprInitializer,
    ) as *mut ecs_expr_initializer_t;
    ecs_vec_init_w_dbg_info(
        &raw mut (*(*parser).script).allocator,
        &raw mut (*result).elements,
        ::core::mem::size_of::<ecs_expr_initializer_element_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_expr_initializer_element_t>\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_identifier(
    mut parser: *mut ecs_parser_t,
    mut value: *const ::core::ffi::c_char,
) -> *mut ecs_expr_identifier_t {
    let mut result: *mut ecs_expr_identifier_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_identifier_t>() as ecs_size_t,
        EcsExprIdentifier,
    ) as *mut ecs_expr_identifier_t;
    (*result).value = value;
    (*result).symbol = -(1 as ::core::ffi::c_int) as int32_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_variable(
    mut parser: *mut ecs_parser_t,
    mut value: *const ::core::ffi::c_char,
) -> *mut ecs_expr_variable_t {
    let mut result: *mut ecs_expr_variable_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_variable_t>() as ecs_size_t,
        EcsExprVariable,
    ) as *mut ecs_expr_variable_t;
    (*result).name = value;
    (*result).sp = -(1 as ::core::ffi::c_int) as int32_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_unary(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_unary_t {
    let mut result: *mut ecs_expr_unary_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_unary_t>() as ecs_size_t,
        EcsExprUnary,
    ) as *mut ecs_expr_unary_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_binary(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_binary_t {
    let mut result: *mut ecs_expr_binary_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_binary_t>() as ecs_size_t,
        EcsExprBinary,
    ) as *mut ecs_expr_binary_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_member(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_member_t {
    let mut result: *mut ecs_expr_member_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_member_t>() as ecs_size_t,
        EcsExprMember,
    ) as *mut ecs_expr_member_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_function(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_function_t {
    let mut result: *mut ecs_expr_function_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_function_t>() as ecs_size_t,
        EcsExprFunction,
    ) as *mut ecs_expr_function_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_element(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_element_t {
    let mut result: *mut ecs_expr_element_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_element_t>() as ecs_size_t,
        EcsExprElement,
    ) as *mut ecs_expr_element_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_has(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_has_t {
    let mut result: *mut ecs_expr_has_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_has_t>() as ecs_size_t,
        EcsExprHas,
    ) as *mut ecs_expr_has_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_match(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_match_t {
    let mut result: *mut ecs_expr_match_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_match_t>() as ecs_size_t,
        EcsExprMatch,
    ) as *mut ecs_expr_match_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_range(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_range_t {
    let mut result: *mut ecs_expr_range_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_range_t>() as ecs_size_t,
        EcsExprRange,
    ) as *mut ecs_expr_range_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_new(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_new_t {
    let mut result: *mut ecs_expr_new_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_new_t>() as ecs_size_t,
        EcsExprNew,
    ) as *mut ecs_expr_new_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_script(
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_expr_script_t {
    let mut result: *mut ecs_expr_script_t = flecs_expr_ast_new_(
        parser,
        ::core::mem::size_of::<ecs_expr_script_t>() as ecs_size_t,
        EcsExprScript,
    ) as *mut ecs_expr_script_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_explicit_cast_allowed(
    mut world: *mut ecs_world_t,
    mut from: ecs_entity_t,
    mut to: ecs_entity_t,
) -> bool {
    if from == to {
        return true_0 != 0;
    }
    if from == FLECS_IDecs_script_template_ref_tID_
        && ecs_has_id(world, to, FLECS_IDEcsStructID_ as ecs_id_t) as ::core::ffi::c_int
            != 0
    {
        return true_0 != 0;
    }
    if to == FLECS_IDecs_value_tID_ || from == FLECS_IDecs_value_tID_ {
        return true_0 != 0;
    }
    if to == FLECS_IDecs_script_template_ref_tID_ {
        return from == FLECS_IDecs_entity_tID_ || from == FLECS_IDecs_string_tID_;
    }
    let mut from_type: *const EcsType = ecs_get_id(
        world,
        from,
        FLECS_IDEcsTypeID_ as ecs_id_t,
    ) as *const EcsType;
    let mut to_type: *const EcsType = ecs_get_id(
        world,
        to,
        FLECS_IDEcsTypeID_ as ecs_id_t,
    ) as *const EcsType;
    if from_type.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"from_type != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0" as *const u8
                as *const ::core::ffi::c_char,
            347 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !from_type.is_null() {} else {
            __assert_fail(
                b"from_type != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                347 as ::core::ffi::c_uint,
                b"_Bool flecs_expr_explicit_cast_allowed(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if to_type.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"to_type != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0" as *const u8
                as *const ::core::ffi::c_char,
            348 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !to_type.is_null() {} else {
            __assert_fail(
                b"to_type != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                348 as ::core::ffi::c_uint,
                b"_Bool flecs_expr_explicit_cast_allowed(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*from_type).kind as ::core::ffi::c_uint
        == EcsOpaqueType as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut o: *const EcsOpaque = ecs_get_id(
            world,
            from,
            FLECS_IDEcsOpaqueID_ as ecs_id_t,
        ) as *const EcsOpaque;
        if o.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                353 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !o.is_null() {} else {
                __assert_fail(
                    b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    353 as ::core::ffi::c_uint,
                    b"_Bool flecs_expr_explicit_cast_allowed(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        from_type = ecs_get_id(world, (*o).as_type, FLECS_IDEcsTypeID_ as ecs_id_t)
            as *const EcsType;
        if from_type.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"from_type != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                355 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !from_type.is_null() {} else {
                __assert_fail(
                    b"from_type != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    355 as ::core::ffi::c_uint,
                    b"_Bool flecs_expr_explicit_cast_allowed(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    if (*to_type).kind as ::core::ffi::c_uint
        == EcsOpaqueType as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut o_0: *const EcsOpaque = ecs_get_id(
            world,
            to,
            FLECS_IDEcsOpaqueID_ as ecs_id_t,
        ) as *const EcsOpaque;
        if o_0.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                360 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if !o_0.is_null() {} else {
                __assert_fail(
                    b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    360 as ::core::ffi::c_uint,
                    b"_Bool flecs_expr_explicit_cast_allowed(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        to_type = ecs_get_id(world, (*o_0).as_type, FLECS_IDEcsTypeID_ as ecs_id_t)
            as *const EcsType;
        if to_type.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"to_type != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                362 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if !to_type.is_null() {} else {
                __assert_fail(
                    b"to_type != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    362 as ::core::ffi::c_uint,
                    b"_Bool flecs_expr_explicit_cast_allowed(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    if (*from_type).kind as ::core::ffi::c_uint
        != EcsPrimitiveType as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*to_type).kind as ::core::ffi::c_uint
            != EcsPrimitiveType as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*from_type).kind as ::core::ffi::c_uint
            == EcsEnumType as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*from_type).kind as ::core::ffi::c_uint
                == EcsBitmaskType as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if flecs_expr_is_type_integer(to) {
                return true_0 != 0;
            }
        }
        if flecs_expr_is_type_integer(from) {
            if (*to_type).kind as ::core::ffi::c_uint
                == EcsEnumType as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*to_type).kind as ::core::ffi::c_uint
                    == EcsBitmaskType as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return true_0 != 0;
            }
        }
        if (*from_type).kind as ::core::ffi::c_uint
            == EcsStructType as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*to_type).kind as ::core::ffi::c_uint
                == EcsStructType as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return flecs_struct_is_derived_from(world, from, to);
        }
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_cast(
    mut script: *mut ecs_script_t,
    mut expr: *mut ecs_expr_node_t,
    mut type_0: ecs_entity_t,
) -> *mut ecs_expr_cast_t {
    if !flecs_expr_explicit_cast_allowed((*script).world, (*expr).type_0, type_0) {
        if type_0 == FLECS_IDecs_script_template_ref_tID_ {
            flecs_expr_visit_error_(
                script,
                expr as *const ::core::ffi::c_void,
                b"expected template or struct, got value of type %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                flecs_errstr(ecs_id_str((*script).world, (*expr).type_0 as ecs_id_t)),
            );
            return ::core::ptr::null_mut::<ecs_expr_cast_t>();
        }
        flecs_expr_visit_error_(
            script,
            expr as *const ::core::ffi::c_void,
            b"invalid cast from %s to %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str((*script).world, (*expr).type_0 as ecs_id_t)),
            flecs_errstr_1(ecs_id_str((*script).world, type_0 as ecs_id_t)),
        );
        return ::core::ptr::null_mut::<ecs_expr_cast_t>();
    }
    let mut a: *mut ecs_allocator_t = &raw mut (*(script as *mut ecs_script_impl_t))
        .allocator;
    let mut result: *mut ecs_expr_cast_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(a, ::core::mem::size_of::<ecs_expr_cast_t>() as ecs_size_t),
        b"ecs_expr_cast_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_expr_cast_t;
    (*result).node.kind = EcsExprCast;
    (*result).node.alloc_size = ::core::mem::size_of::<ecs_expr_cast_t>() as ecs_size_t;
    if flecs_expr_is_type_number((*expr).type_0) as ::core::ffi::c_int != 0
        && flecs_expr_is_type_number(type_0) as ::core::ffi::c_int != 0
    {
        (*result).node.kind = EcsExprCastNumber;
        (*result).cast = flecs_expr_cast_handler((*expr).type_0, type_0);
    }
    (*result).node.pos = (*expr).pos;
    (*result).node.end = (*expr).end;
    (*result).node.type_0 = type_0;
    (*result).node.type_info = ecs_get_type_info((*script).world, type_0 as ecs_id_t);
    if (*result).node.type_info.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"result->node.type_info != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0" as *const u8
                as *const ::core::ffi::c_char,
            432 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*result).node.type_info.is_null() {} else {
            __assert_fail(
                b"result->node.type_info != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/expr/ast.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                432 as ::core::ffi::c_uint,
                b"ecs_expr_cast_t *flecs_expr_cast(ecs_script_t *, ecs_expr_node_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*result).expr = expr;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_expr_visit_children(
    mut node: *mut ecs_expr_node_t,
    mut action: flecs_expr_visit_action_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    match (*node).kind as ::core::ffi::c_uint {
        1 => {
            let mut n: *mut ecs_expr_interpolated_string_t = node
                as *mut ecs_expr_interpolated_string_t;
            let mut fragments: *mut ecs_expr_fragment_t = ecs_vec_first(
                &raw mut (*n).fragments,
            ) as *mut ecs_expr_fragment_t;
            let mut i: int32_t = 0;
            let mut count: int32_t = ecs_vec_count(&raw mut (*n).fragments);
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                if action
                    .expect(
                        "non-null function pointer",
                    )(&raw mut (*fragments.offset(i as isize)).expr, ctx) != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
                i += 1;
            }
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                if action
                    .expect(
                        "non-null function pointer",
                    )(&raw mut (*fragments.offset(i as isize)).format.width, ctx) != 0
                    || action
                        .expect(
                            "non-null function pointer",
                        )(&raw mut (*fragments.offset(i as isize)).format.precision, ctx)
                        != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
                i += 1;
            }
        }
        2 | 3 => {
            let mut n_0: *mut ecs_expr_initializer_t = node
                as *mut ecs_expr_initializer_t;
            let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
                &raw mut (*n_0).elements,
            ) as *mut ecs_expr_initializer_element_t;
            let mut i_0: int32_t = 0;
            let mut count_0: int32_t = ecs_vec_count(&raw mut (*n_0).elements);
            i_0 = 0 as ::core::ffi::c_int as int32_t;
            while i_0 < count_0 {
                if action
                    .expect(
                        "non-null function pointer",
                    )(&raw mut (*elems.offset(i_0 as isize)).key, ctx) != 0
                    || action
                        .expect(
                            "non-null function pointer",
                        )(&raw mut (*elems.offset(i_0 as isize)).value, ctx) != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
                i_0 += 1;
            }
        }
        4 => {
            return action
                .expect(
                    "non-null function pointer",
                )(&raw mut (*(node as *mut ecs_expr_unary_t)).expr, ctx);
        }
        5 => {
            let mut n_1: *mut ecs_expr_binary_t = node as *mut ecs_expr_binary_t;
            if action.expect("non-null function pointer")(&raw mut (*n_1).left, ctx) != 0
                || action.expect("non-null function pointer")(&raw mut (*n_1).right, ctx)
                    != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        6 => {
            return action
                .expect(
                    "non-null function pointer",
                )(&raw mut (*(node as *mut ecs_expr_identifier_t)).expr, ctx);
        }
        9 | 10 | 11 => {
            let mut n_2: *mut ecs_expr_function_t = node as *mut ecs_expr_function_t;
            let mut args: *mut ecs_expr_node_t = (*n_2).args as *mut ecs_expr_node_t;
            if action.expect("non-null function pointer")(&raw mut (*n_2).left, ctx) != 0
                || action.expect("non-null function pointer")(&raw mut args, ctx) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            (*n_2).args = args as *mut ecs_expr_initializer_t;
        }
        12 => {
            return action
                .expect(
                    "non-null function pointer",
                )(&raw mut (*(node as *mut ecs_expr_member_t)).left, ctx);
        }
        13 => {
            return action
                .expect(
                    "non-null function pointer",
                )(&raw mut (*(node as *mut ecs_expr_swizzle_t)).left, ctx);
        }
        15 | 14 => {
            let mut n_3: *mut ecs_expr_element_t = node as *mut ecs_expr_element_t;
            if action.expect("non-null function pointer")(&raw mut (*n_3).left, ctx) != 0
                || action.expect("non-null function pointer")(&raw mut (*n_3).index, ctx)
                    != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        16 => {
            let mut n_4: *mut ecs_expr_has_t = node as *mut ecs_expr_has_t;
            if action.expect("non-null function pointer")(&raw mut (*n_4).left, ctx) != 0
                || action.expect("non-null function pointer")(&raw mut (*n_4).first, ctx)
                    != 0
                || action
                    .expect("non-null function pointer")(&raw mut (*n_4).second, ctx)
                    != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        17 | 18 => {
            return action
                .expect(
                    "non-null function pointer",
                )(&raw mut (*(node as *mut ecs_expr_cast_t)).expr, ctx);
        }
        19 => {
            let mut n_5: *mut ecs_expr_match_t = node as *mut ecs_expr_match_t;
            if action.expect("non-null function pointer")(&raw mut (*n_5).expr, ctx) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            let mut elems_0: *mut ecs_expr_match_element_t = ecs_vec_first(
                &raw mut (*n_5).elements,
            ) as *mut ecs_expr_match_element_t;
            let mut i_1: int32_t = 0;
            let mut count_1: int32_t = ecs_vec_count(&raw mut (*n_5).elements);
            i_1 = 0 as ::core::ffi::c_int as int32_t;
            while i_1 < count_1 {
                if action
                    .expect(
                        "non-null function pointer",
                    )(&raw mut (*elems_0.offset(i_1 as isize)).compare, ctx) != 0
                    || action
                        .expect(
                            "non-null function pointer",
                        )(&raw mut (*elems_0.offset(i_1 as isize)).expr, ctx) != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
                i_1 += 1;
            }
            if action
                .expect("non-null function pointer")(&raw mut (*n_5).any.compare, ctx)
                != 0
                || action
                    .expect("non-null function pointer")(&raw mut (*n_5).any.expr, ctx)
                    != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        20 => {
            let mut n_6: *mut ecs_expr_range_t = node as *mut ecs_expr_range_t;
            if action.expect("non-null function pointer")(&raw mut (*n_6).from, ctx) != 0
                || action.expect("non-null function pointer")(&raw mut (*n_6).to, ctx)
                    != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        0 | 8 | 7 | 21 | 22 | _ => {}
    }
    return 0 as ::core::ffi::c_int;
}

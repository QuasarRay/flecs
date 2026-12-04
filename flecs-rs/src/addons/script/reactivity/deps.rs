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
    fn ecs_vec_set_min_count_zeromem(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    );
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
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_ensure(map: *mut ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    static mut FLECS_IDEcsScriptID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    fn flecs_script_state_resize(
        state: *mut ecs_script_state_t,
        scope_count: int32_t,
        component_count: int32_t,
        for_count: int32_t,
        computed_count: int32_t,
    );
    fn flecs_expr_visit_children(
        node: *mut ecs_expr_node_t,
        action: flecs_expr_visit_action_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_visit_refs(
        script: *const ecs_script_t,
        node: *mut ecs_expr_node_t,
        action: flecs_expr_ref_action_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_expr_is_type_integer(type_0: ecs_entity_t) -> bool;
    fn flecs_script_eval_error_(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_node_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_script_symbol_entity(
        v: *const ecs_script_eval_visitor_t,
        slot: int32_t,
    ) -> ecs_entity_t;
    fn flecs_script_ref_ensure(
        refs: *mut ecs_vec_t,
        value: *const ecs_script_ref_t,
    ) -> *mut ecs_script_ref_t;
    fn flecs_script_name_leaf(
        name: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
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
pub struct ecs_script_region_t {
    pub scope_first: int32_t,
    pub scope_count: int32_t,
    pub for_first: int32_t,
    pub for_count: int32_t,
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
pub struct ecs_script_module_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub eval: ecs_entity_t,
    pub symbol: int32_t,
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
pub struct ecs_expr_new_t {
    pub node: ecs_expr_node_t,
    pub entity: *mut ecs_script_entity_t,
}
pub type flecs_expr_visit_action_t = Option<
    unsafe extern "C" fn(
        *mut *mut ecs_expr_node_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
pub struct ecs_script_template_capture_t {
    pub outer_input: uint64_t,
    pub outer_internal: uint64_t,
    pub input: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_dep_ctx_t {
    pub v: *mut ecs_script_eval_visitor_t,
    pub template: *mut ecs_script_template_t,
    pub refs: *mut ecs_vec_t,
    pub dyn_refs: ecs_vec_t,
    pub vars: ecs_vec_t,
    pub component_owners: ecs_vec_t,
    pub owner_index: ecs_map_t,
    pub owner_fuzzy_first: int32_t,
    pub owner_fuzzy_last: int32_t,
    pub input_count: *mut int32_t,
    pub scope_count: int32_t,
    pub component_count: int32_t,
    pub for_count: int32_t,
    pub computed_count: int32_t,
    pub member: int32_t,
    pub entity_symbol: int32_t,
    pub parent_muts: ecs_entity_t,
    pub reactive: bool,
    pub no_deps: bool,
    pub conditional: int32_t,
    pub enclosing_input: uint64_t,
    pub enclosing_internal: uint64_t,
    pub entity: *mut ecs_script_entity_t,
    pub scope: *mut ecs_script_scope_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_dep_var_t {
    pub input: uint64_t,
    pub internal: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_component_owner_t {
    pub entity: *mut ecs_script_entity_t,
    pub id: *mut ecs_script_id_t,
    pub scope: *mut ecs_script_scope_t,
    pub input: uint64_t,
    pub internal: uint64_t,
    pub entity_symbol: int32_t,
    pub next: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_dep_expr_ctx_t {
    pub deps: *mut flecs_script_dep_ctx_t,
    pub input: *mut uint64_t,
    pub internal: *mut uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_dep_name_char_t {
    pub value: int16_t,
    pub fill: ::core::ffi::c_char,
}
pub const FlecsScriptDepNameAny: C2RustUnnamed_6 = -1;
pub const FlecsScriptDepNameInteger: C2RustUnnamed_6 = -2;
pub type C2RustUnnamed_6 = ::core::ffi::c_int;
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn flecs_script_dep_scope_contains(
    mut scope: *mut ecs_script_scope_t,
    mut contains: *mut ecs_script_scope_t,
) -> bool {
    while !scope.is_null() {
        if scope == contains {
            return true_0 != 0;
        }
        scope = (*scope).parent;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_dep_scopes_exclusive(
    mut first: *mut ecs_script_scope_t,
    mut second: *mut ecs_script_scope_t,
) -> bool {
    while !first.is_null() {
        if !(*first).alternative.is_null()
            && flecs_script_dep_scope_contains(second, (*first).alternative)
                as ::core::ffi::c_int != 0
        {
            return true_0 != 0;
        }
        first = (*first).parent;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_dep_id_elem_static(
    mut expr: *mut ecs_expr_node_t,
    mut sp: int32_t,
) -> bool {
    return expr.is_null() && sp == -(1 as int32_t);
}
unsafe extern "C" fn flecs_script_dep_static_elems_differ(
    mut first_name: *const ::core::ffi::c_char,
    mut first_eval: ecs_entity_t,
    mut first_symbol: int32_t,
    mut second_name: *const ::core::ffi::c_char,
    mut second_eval: ecs_entity_t,
    mut second_symbol: int32_t,
) -> bool {
    if first_symbol != -(1 as int32_t) && second_symbol != -(1 as int32_t) {
        return first_symbol != second_symbol;
    }
    if first_eval != 0 && second_eval != 0 {
        return first_eval != second_eval;
    }
    if first_name.is_null() || second_name.is_null() {
        return false_0 != 0;
    }
    return strcmp(
        flecs_script_name_leaf(first_name),
        flecs_script_name_leaf(second_name),
    ) != 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_ids_may_match(
    mut first: *const ecs_script_id_t,
    mut second: *const ecs_script_id_t,
) -> bool {
    if (*first).flag != (*second).flag
        || ((*first).second != NULL as *const ::core::ffi::c_char) as ::core::ffi::c_int
            != ((*second).second != NULL as *const ::core::ffi::c_char)
                as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if !(*first).dynamic && !(*second).dynamic && (*first).eval != 0
        && (*second).eval != 0
    {
        return (*first).eval == (*second).eval;
    }
    if flecs_script_dep_id_elem_static((*first).first_expr, (*first).first_sp)
        as ::core::ffi::c_int != 0
        && flecs_script_dep_id_elem_static((*second).first_expr, (*second).first_sp)
            as ::core::ffi::c_int != 0
        && flecs_script_dep_static_elems_differ(
            (*first).first,
            (*first).first_eval,
            (*first).first_symbol,
            (*second).first,
            (*second).first_eval,
            (*second).first_symbol,
        ) as ::core::ffi::c_int != 0
    {
        return false_0 != 0;
    }
    if !(*first).second.is_null()
        && flecs_script_dep_id_elem_static((*first).second_expr, (*first).second_sp)
            as ::core::ffi::c_int != 0
        && flecs_script_dep_id_elem_static((*second).second_expr, (*second).second_sp)
            as ::core::ffi::c_int != 0
        && flecs_script_dep_static_elems_differ(
            (*first).second,
            (*first).second_eval,
            (*first).second_symbol,
            (*second).second,
            (*second).second_eval,
            (*second).second_symbol,
        ) as ::core::ffi::c_int != 0
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_dep_name_text(
    mut pattern: *mut ecs_vec_t,
    mut text: *const ::core::ffi::c_char,
) {
    if !text.is_null() {
        while *text.offset(0 as ::core::ffi::c_int as isize) != 0 {
            let fresh8 = text;
            text = text.offset(1);
            *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                pattern,
                ::core::mem::size_of::<flecs_script_dep_name_char_t>() as ecs_size_t,
            ) as *mut flecs_script_dep_name_char_t)
                .offset(0 as ::core::ffi::c_int as isize) = flecs_script_dep_name_char_t {
                value: *fresh8 as ::core::ffi::c_uchar as int16_t,
                fill: 0,
            };
        }
    }
}
unsafe extern "C" fn flecs_script_dep_name_expr(
    mut pattern: *mut ecs_vec_t,
    mut expr: *const ecs_expr_node_t,
    mut format: *const ecs_expr_format_t,
) {
    let mut formatted: bool = !format.is_null()
        && (*format).is_present as ::core::ffi::c_int != 0;
    if !formatted
        && (*expr).kind as ::core::ffi::c_uint
            == EcsExprValue as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*expr).type_0 == FLECS_IDecs_string_tID_
    {
        flecs_script_dep_name_text(
            pattern,
            *((*(expr as *const ecs_expr_value_node_t)).ptr
                as *mut *mut ::core::ffi::c_char),
        );
        return;
    }
    if (*expr).kind as ::core::ffi::c_uint
        == EcsExprCast as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        expr = (*(expr as *const ecs_expr_cast_t)).expr;
    }
    *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        pattern,
        ::core::mem::size_of::<flecs_script_dep_name_char_t>() as ecs_size_t,
    ) as *mut flecs_script_dep_name_char_t)
        .offset(0 as ::core::ffi::c_int as isize) = flecs_script_dep_name_char_t {
        value: (if flecs_expr_is_type_integer((*expr).type_0) as ::core::ffi::c_int != 0
        {
            FlecsScriptDepNameInteger as ::core::ffi::c_int
        } else {
            FlecsScriptDepNameAny as ::core::ffi::c_int
        }) as int16_t,
        fill: (if formatted as ::core::ffi::c_int != 0 {
            (*format).fill as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_char,
    };
}
unsafe extern "C" fn flecs_script_dep_name_pattern(
    mut pattern: *mut ecs_vec_t,
    mut entity: *const ecs_script_entity_t,
) {
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        pattern,
        ::core::mem::size_of::<flecs_script_dep_name_char_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_script_dep_name_char_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut expr: *const ecs_expr_node_t = (*entity).name_expr;
    if expr.is_null() {
        flecs_script_dep_name_text(pattern, (*entity).name);
    } else if (*expr).kind as ::core::ffi::c_uint
        == EcsExprInterpolatedString as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut str: *const ecs_expr_interpolated_string_t = expr
            as *const ecs_expr_interpolated_string_t;
        let mut fragments: *const ecs_expr_fragment_t = ecs_vec_first(
            &raw const (*str).fragments,
        ) as *const ecs_expr_fragment_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw const (*str).fragments);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            flecs_script_dep_name_text(pattern, (*fragments.offset(i as isize)).text);
            if !(*fragments.offset(i as isize)).expr.is_null() {
                flecs_script_dep_name_expr(
                    pattern,
                    (*fragments.offset(i as isize)).expr,
                    &raw const (*fragments.offset(i as isize)).format,
                );
            }
            i += 1;
        }
    } else {
        flecs_script_dep_name_expr(
            pattern,
            expr,
            ::core::ptr::null::<ecs_expr_format_t>(),
        );
    };
}
unsafe extern "C" fn flecs_script_dep_name_accepts(
    mut pattern: *const flecs_script_dep_name_char_t,
    mut ch: int16_t,
) -> bool {
    return (*pattern).value as ::core::ffi::c_int
        == FlecsScriptDepNameAny as ::core::ffi::c_int
        || ch as ::core::ffi::c_int
            == (*pattern).fill as ::core::ffi::c_uchar as ::core::ffi::c_int
        || ch as ::core::ffi::c_int == '-' as i32
        || ch as ::core::ffi::c_int == '+' as i32
        || ch as ::core::ffi::c_int >= '0' as i32
            && ch as ::core::ffi::c_int <= '9' as i32;
}
unsafe extern "C" fn flecs_script_dep_names_may_match(
    mut first: *const ecs_script_entity_t,
    mut second: *const ecs_script_entity_t,
) -> bool {
    if (*first).name_expr.is_null() && (*second).name_expr.is_null() {
        return false_0 != 0;
    }
    let mut first_pattern: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    let mut second_pattern: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    flecs_script_dep_name_pattern(&raw mut first_pattern, first);
    flecs_script_dep_name_pattern(&raw mut second_pattern, second);
    let mut a: *const flecs_script_dep_name_char_t = ecs_vec_first(
        &raw mut first_pattern,
    ) as *const flecs_script_dep_name_char_t;
    let mut b: *const flecs_script_dep_name_char_t = ecs_vec_first(
        &raw mut second_pattern,
    ) as *const flecs_script_dep_name_char_t;
    let mut a_count: int32_t = ecs_vec_count(&raw mut first_pattern);
    let mut b_count: int32_t = ecs_vec_count(&raw mut second_pattern);
    let mut matches: *mut bool = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(
        ::core::mem::size_of::<bool>() as ecs_size_t
            * (b_count as ecs_size_t + 1 as ecs_size_t),
    ) as *mut bool;
    let mut i: int32_t = 0;
    let mut j: int32_t = 0;
    i = a_count;
    while i >= 0 as int32_t {
        let mut diagonal: bool = false_0 != 0;
        j = b_count;
        while j >= 0 as int32_t {
            let mut below: bool = *matches.offset(j as isize);
            let mut a_ch: int16_t = (if i < a_count {
                (*a.offset(i as isize)).value as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as int16_t;
            let mut b_ch: int16_t = (if j < b_count {
                (*b.offset(j as isize)).value as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as int16_t;
            let mut match_0: bool = i == a_count && j == b_count
                || (a_ch as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
                    && below as ::core::ffi::c_int != 0
                || (b_ch as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
                    && *matches.offset((j + 1 as int32_t) as isize) as ::core::ffi::c_int
                        != 0;
            if a_ch as ::core::ffi::c_int != 0 && b_ch as ::core::ffi::c_int != 0 {
                if (a_ch as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
                    && b_ch as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    match_0 = (match_0 as ::core::ffi::c_int
                        | (flecs_script_dep_name_accepts(
                            a.offset(i as isize) as *const flecs_script_dep_name_char_t,
                            b_ch,
                        ) as ::core::ffi::c_int != 0
                            && *matches.offset((j + 1 as int32_t) as isize)
                                as ::core::ffi::c_int != 0) as ::core::ffi::c_int) as bool;
                } else if (b_ch as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
                    && a_ch as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    match_0 = (match_0 as ::core::ffi::c_int
                        | (flecs_script_dep_name_accepts(
                            b.offset(j as isize) as *const flecs_script_dep_name_char_t,
                            a_ch,
                        ) as ::core::ffi::c_int != 0 && below as ::core::ffi::c_int != 0)
                            as ::core::ffi::c_int) as bool;
                } else if a_ch as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                    && b_ch as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    match_0 = (match_0 as ::core::ffi::c_int
                        | (a_ch as ::core::ffi::c_int == b_ch as ::core::ffi::c_int
                            && diagonal as ::core::ffi::c_int != 0)
                            as ::core::ffi::c_int) as bool;
                }
            }
            *matches.offset(j as isize) = match_0;
            diagonal = below;
            j -= 1;
        }
        i -= 1;
    }
    let mut result: bool = *matches.offset(0 as ::core::ffi::c_int as isize);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(matches as *mut ::core::ffi::c_void);
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut first_pattern,
        ::core::mem::size_of::<flecs_script_dep_name_char_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut second_pattern,
        ::core::mem::size_of::<flecs_script_dep_name_char_t>() as ecs_size_t,
    );
    return result;
}
unsafe extern "C" fn flecs_script_dep_entity_matches(
    mut first: *mut ecs_script_entity_t,
    mut second: *mut ecs_script_entity_t,
    mut fuzzy: bool,
) -> bool {
    if first == second {
        return true_0 != 0;
    }
    if first.is_null() || second.is_null() {
        return false_0 != 0;
    }
    if (*first).symbol != -(1 as int32_t) && (*first).symbol == (*second).symbol {
        return true_0 != 0;
    }
    if (*first).name.is_null() || (*second).name.is_null()
        || !fuzzy && (!(*first).name_expr.is_null() || !(*second).name_expr.is_null())
    {
        return false_0 != 0;
    }
    if strcmp((*first).name, (*second).name) != 0
        && (!fuzzy || !flecs_script_dep_names_may_match(first, second))
    {
        return false_0 != 0;
    }
    return flecs_script_dep_entity_matches((*first).parent, (*second).parent, fuzzy);
}
unsafe extern "C" fn flecs_script_dep_same_entity(
    mut owner: *const flecs_script_component_owner_t,
    mut ctx: *const flecs_script_dep_ctx_t,
) -> bool {
    if !(*owner).entity.is_null() || !(*ctx).entity.is_null() {
        return flecs_script_dep_entity_matches(
            (*owner).entity,
            (*ctx).entity,
            true_0 != 0,
        );
    }
    return (*owner).entity_symbol == (*ctx).entity_symbol;
}
unsafe extern "C" fn flecs_script_dep_component_already_owned(
    mut owner: *const flecs_script_component_owner_t,
    mut ctx: *const flecs_script_dep_ctx_t,
) -> bool {
    let mut first_entity: *mut ecs_script_entity_t = (*owner).entity;
    let mut second_entity: *mut ecs_script_entity_t = (*ctx).entity;
    if !flecs_script_dep_entity_matches(first_entity, second_entity, false_0 != 0) {
        return false_0 != 0;
    }
    let mut first_scope: *mut ecs_script_scope_t = (*owner).scope;
    let mut second_scope: *mut ecs_script_scope_t = (*ctx).scope;
    while !first_entity.is_null() && !second_entity.is_null()
        && first_scope == (*first_entity).scope && second_scope == (*second_entity).scope
    {
        first_scope = (*first_scope).parent;
        second_scope = (*second_scope).parent;
        first_entity = (*first_entity).parent;
        second_entity = (*second_entity).parent;
    }
    return first_scope == second_scope;
}
unsafe extern "C" fn flecs_script_dep_owner_key(
    mut entity: *const ecs_script_entity_t,
    mut entity_symbol: int32_t,
    mut key_out: *mut uint64_t,
) -> bool {
    let mut key: uint64_t = (if !entity.is_null() {
        14695981039346656037 as ::core::ffi::c_ulonglong
    } else {
        entity_symbol as uint32_t as ::core::ffi::c_ulonglong
    }) as uint64_t;
    while !entity.is_null() {
        if (*entity).name.is_null() || !(*entity).name_expr.is_null() {
            return false_0 != 0;
        }
        let mut name: *const ::core::ffi::c_char = (*entity).name;
        loop {
            key = ((key
                ^ *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as uint64_t) as ::core::ffi::c_ulonglong)
                .wrapping_mul(1099511628211 as ::core::ffi::c_ulonglong) as uint64_t;
            name = name.offset(1);
            if !(*name != 0) {
                break;
            }
        }
        entity = (*entity).parent;
    }
    *key_out = key;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_dep_owner_append(
    mut owners: *mut flecs_script_component_owner_t,
    mut first: *mut int32_t,
    mut last: *mut int32_t,
    mut index: int32_t,
) {
    if *first == -(1 as int32_t) {
        *first = index;
    } else {
        (*owners.offset(*last as isize)).next = index;
    }
    *last = index;
}
unsafe extern "C" fn flecs_script_dep_owner_next(
    mut owners: *const flecs_script_component_owner_t,
    mut count: int32_t,
    mut cur: *mut int32_t,
    mut scan_all: bool,
) -> int32_t {
    if scan_all {
        return if *cur.offset(0 as ::core::ffi::c_int as isize) < count {
            let ref mut fresh9 = *cur.offset(0 as ::core::ffi::c_int as isize);
            let fresh10 = *fresh9;
            *fresh9 = *fresh9 + 1;
            fresh10
        } else {
            -(1 as int32_t)
        };
    }
    let mut i: int32_t = (*cur.offset(1 as ::core::ffi::c_int as isize)
        != -(1 as int32_t)
        && (*cur.offset(0 as ::core::ffi::c_int as isize) == -(1 as int32_t)
            || *cur.offset(1 as ::core::ffi::c_int as isize)
                < *cur.offset(0 as ::core::ffi::c_int as isize))) as ::core::ffi::c_int;
    let mut result: int32_t = *cur.offset(i as isize);
    if result != -(1 as int32_t) {
        *cur.offset(i as isize) = (*owners.offset(result as isize)).next;
    }
    return result;
}
unsafe extern "C" fn flecs_script_dep_component_owner(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut node: *mut ecs_script_node_t,
    mut id: *mut ecs_script_id_t,
    mut already_owned: *mut bool,
) -> ::core::ffi::c_int {
    *already_owned = false_0 != 0;
    if (*(*(*ctx).v).base.script).entity == 0 {
        return 0 as ::core::ffi::c_int;
    }
    let mut owners: *mut flecs_script_component_owner_t = ecs_vec_first(
        &raw mut (*ctx).component_owners,
    ) as *mut flecs_script_component_owner_t;
    let mut count: int32_t = ecs_vec_count(&raw mut (*ctx).component_owners);
    let mut key: uint64_t = 0 as uint64_t;
    let mut scan_all: bool = !flecs_script_dep_owner_key(
        (*ctx).entity,
        (*ctx).entity_symbol,
        &raw mut key,
    );
    let mut cur: [int32_t; 2] = [0 as ::core::ffi::c_int, -(1 as ::core::ffi::c_int)];
    if !scan_all {
        let mut val: *mut ecs_map_val_t = ecs_map_get(
            &raw mut (*ctx).owner_index,
            key as ecs_map_key_t,
        );
        cur[0 as ::core::ffi::c_int as usize] = if !val.is_null() {
            (*val >> 32 as ::core::ffi::c_int) as int32_t - 1 as int32_t
        } else {
            -(1 as int32_t)
        };
        cur[1 as ::core::ffi::c_int as usize] = if !(*ctx).entity.is_null() {
            (*ctx).owner_fuzzy_first
        } else {
            -(1 as int32_t)
        };
    }
    let mut i: int32_t = 0;
    loop {
        i = flecs_script_dep_owner_next(
            owners,
            count,
            &raw mut cur as *mut int32_t,
            scan_all,
        );
        if !(i != -(1 as int32_t)) {
            break;
        }
        let mut owner: *mut flecs_script_component_owner_t = owners.offset(i as isize)
            as *mut flecs_script_component_owner_t;
        if !flecs_script_dep_same_entity(owner, ctx)
            || !flecs_script_dep_ids_may_match((*owner).id, id)
        {
            continue;
        }
        if (*owner).scope == (*ctx).scope
            || flecs_script_dep_component_already_owned(owner, ctx) as ::core::ffi::c_int
                != 0
        {
            (*owner).input |= (*ctx).enclosing_input | (*node).direct_input;
            (*owner).internal |= (*ctx).enclosing_internal | (*node).direct_internal;
            *already_owned = true_0 != 0;
            return 0 as ::core::ffi::c_int;
        }
        if flecs_script_dep_scopes_exclusive((*owner).scope, (*ctx).scope) {
            continue;
        }
        flecs_script_eval_error_(
            (*ctx).v,
            node as *const ecs_script_node_t,
            b"component can only be created in one scope or mutually exclusive scopes (use if/else branches, or assign individual members)\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut owner_0: *mut flecs_script_component_owner_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ctx).component_owners,
        ::core::mem::size_of::<flecs_script_component_owner_t>() as ecs_size_t,
    ) as *mut flecs_script_component_owner_t;
    (*owner_0).entity = (*ctx).entity;
    (*owner_0).entity_symbol = (*ctx).entity_symbol;
    (*owner_0).id = id;
    (*owner_0).scope = (*ctx).scope;
    (*owner_0).input = (*ctx).enclosing_input | (*node).direct_input;
    (*owner_0).internal = (*ctx).enclosing_internal | (*node).direct_internal;
    (*owner_0).next = -(1 as ::core::ffi::c_int) as int32_t;
    owners = ecs_vec_first(&raw mut (*ctx).component_owners)
        as *mut flecs_script_component_owner_t;
    if scan_all {
        flecs_script_dep_owner_append(
            owners,
            &raw mut (*ctx).owner_fuzzy_first,
            &raw mut (*ctx).owner_fuzzy_last,
            count,
        );
    } else {
        let mut val_0: *mut ecs_map_val_t = ecs_map_ensure(
            &raw mut (*ctx).owner_index,
            key as ecs_map_key_t,
        );
        let mut first: int32_t = (*val_0 >> 32 as ::core::ffi::c_int) as int32_t
            - 1 as int32_t;
        let mut last: int32_t = (*val_0 & 0xffffffff as ecs_map_val_t) as int32_t
            - 1 as int32_t;
        flecs_script_dep_owner_append(owners, &raw mut first, &raw mut last, count);
        *val_0 = (((first + 1 as int32_t) as uint32_t as uint64_t)
            << 32 as ::core::ffi::c_int | (last + 1 as int32_t) as uint32_t as uint64_t)
            as ecs_map_val_t;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_component_partial(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut node: *mut ecs_script_node_t,
    mut id: *mut ecs_script_id_t,
) {
    if (*(*(*ctx).v).base.script).entity == 0 {
        return;
    }
    let mut owners: *mut flecs_script_component_owner_t = ecs_vec_first(
        &raw mut (*ctx).component_owners,
    ) as *mut flecs_script_component_owner_t;
    let mut count: int32_t = ecs_vec_count(&raw mut (*ctx).component_owners);
    let mut key: uint64_t = 0 as uint64_t;
    let mut scan_all: bool = !flecs_script_dep_owner_key(
        (*ctx).entity,
        (*ctx).entity_symbol,
        &raw mut key,
    );
    let mut cur: [int32_t; 2] = [0 as ::core::ffi::c_int, -(1 as ::core::ffi::c_int)];
    if !scan_all {
        let mut val: *mut ecs_map_val_t = ecs_map_get(
            &raw mut (*ctx).owner_index,
            key as ecs_map_key_t,
        );
        cur[0 as ::core::ffi::c_int as usize] = if !val.is_null() {
            (*val >> 32 as ::core::ffi::c_int) as int32_t - 1 as int32_t
        } else {
            -(1 as int32_t)
        };
        cur[1 as ::core::ffi::c_int as usize] = if !(*ctx).entity.is_null() {
            (*ctx).owner_fuzzy_first
        } else {
            -(1 as int32_t)
        };
    }
    let mut i: int32_t = 0;
    loop {
        i = flecs_script_dep_owner_next(
            owners,
            count,
            &raw mut cur as *mut int32_t,
            scan_all,
        );
        if !(i != -(1 as int32_t)) {
            break;
        }
        let mut owner: *mut flecs_script_component_owner_t = owners.offset(i as isize)
            as *mut flecs_script_component_owner_t;
        if flecs_script_dep_same_entity(owner, ctx) as ::core::ffi::c_int != 0
            && flecs_script_dep_ids_may_match((*owner).id, id) as ::core::ffi::c_int != 0
        {
            (*node).direct_input |= (*owner).input;
            (*node).direct_internal |= (*owner).internal;
        }
    };
}
unsafe extern "C" fn flecs_script_dep_input_new(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut input: *mut uint64_t,
) -> ::core::ffi::c_int {
    if *(*ctx).input_count >= 64 as int32_t {
        flecs_script_eval_error_(
            (*ctx).v,
            (*(*(*ctx).v).base.script).root as *const ecs_script_node_t,
            b"script cannot have more than 64 reactive inputs\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let fresh0 = *(*ctx).input_count;
    *(*ctx).input_count = *(*ctx).input_count + 1;
    *input = (1 as ::core::ffi::c_int as uint64_t) << fresh0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_var_get(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut sp: int32_t,
    mut input: *mut uint64_t,
    mut internal: *mut uint64_t,
) {
    if sp < 0 as int32_t || sp >= ecs_vec_count(&raw mut (*ctx).vars) {
        return;
    }
    let mut var: *mut flecs_script_dep_var_t = ecs_vec_get(
        &raw mut (*ctx).vars,
        ::core::mem::size_of::<flecs_script_dep_var_t>() as ecs_size_t,
        sp,
    ) as *mut flecs_script_dep_var_t;
    *input |= (*var).input;
    *internal |= (*var).internal;
}
unsafe extern "C" fn flecs_script_dep_var_set(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut sp: int32_t,
    mut input: uint64_t,
    mut internal: uint64_t,
) {
    if sp < 0 as int32_t {
        return;
    }
    ecs_vec_set_min_count_zeromem(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ctx).vars,
        ::core::mem::size_of::<flecs_script_dep_var_t>() as ecs_size_t,
        sp + 1 as int32_t,
    );
    *(ecs_vec_get(
        &raw mut (*ctx).vars,
        ::core::mem::size_of::<flecs_script_dep_var_t>() as ecs_size_t,
        sp,
    ) as *mut flecs_script_dep_var_t)
        .offset(0 as ::core::ffi::c_int as isize) = flecs_script_dep_var_t {
        input: input,
        internal: internal,
    };
}
unsafe extern "C" fn flecs_script_dep_expr_var(
    mut node_ptr: *mut *mut ecs_expr_node_t,
    mut ptr: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut node: *mut ecs_expr_node_t = *node_ptr;
    if node.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    let mut ctx: *mut flecs_script_dep_expr_ctx_t = ptr
        as *mut flecs_script_dep_expr_ctx_t;
    if (*node).kind as ::core::ffi::c_uint
        == EcsExprVariable as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_dep_var_get(
            (*ctx).deps,
            (*(node as *mut ecs_expr_variable_t)).sp,
            (*ctx).input,
            (*ctx).internal,
        );
    } else if (*node).kind as ::core::ffi::c_uint
        == EcsExprNew as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut entity: *mut ecs_script_entity_t = (*(node as *mut ecs_expr_new_t))
            .entity;
        if flecs_script_dep_node((*ctx).deps, entity as *mut ecs_script_node_t) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        *(*ctx).input |= (*entity).node.input;
        *(*ctx).internal |= (*entity).node.internal;
    }
    return flecs_expr_visit_children(
        node,
        Some(
            flecs_script_dep_expr_var
                as unsafe extern "C" fn(
                    *mut *mut ecs_expr_node_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        ctx as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_script_dep_expr_ref(
    mut value: *const ecs_script_ref_t,
    mut dynamic: *mut ecs_expr_node_t,
    mut ptr: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut expr: *mut flecs_script_dep_expr_ctx_t = ptr
        as *mut flecs_script_dep_expr_ctx_t;
    let mut ctx: *mut flecs_script_dep_ctx_t = (*expr).deps;
    if (*value).entity != 0 {
        let mut ref_0: *mut ecs_script_ref_t = flecs_script_ref_ensure(
            (*ctx).refs,
            value,
        );
        if (*ref_0).input == 0
            && flecs_script_dep_input_new(ctx, &raw mut (*ref_0).input) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        *(*expr).input |= (*ref_0).input;
    }
    if !dynamic.is_null() && (*ctx).reactive as ::core::ffi::c_int != 0 {
        let mut ref_1: *mut ecs_script_ref_t = if !(*value).name.is_null() {
            flecs_script_ref_ensure(&raw mut (*ctx).dyn_refs, value)
        } else {
            let mut fresh7: ecs_script_ref_t = ecs_script_ref_t {
                entity: 0 as ecs_entity_t,
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                component: 0,
                observer: 0,
                input: 0,
                is_has: false,
                is_resolve: false,
            };
            &raw mut fresh7
        };
        if (*ref_1).input == 0
            && flecs_script_dep_input_new(ctx, &raw mut (*ref_1).input) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        let mut input: uint64_t = (*ref_1).input;
        if !(*value).name.is_null() && (*value).component == (*ctx).parent_muts
            && strcmp(
                (*value).name,
                b"#parent\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
        {
            (*(*ctx).template).async_input &= !input;
        }
        if (*dynamic).kind as ::core::ffi::c_uint
            == EcsExprHas as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*(dynamic as *mut ecs_expr_has_t)).dyn_input = input;
        } else {
            (*(dynamic as *mut ecs_expr_element_t)).dyn_input = input;
        }
        *(*expr).input |= input;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_expr(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut node: *mut ecs_expr_node_t,
    mut stmt: *mut ecs_script_node_t,
) -> ::core::ffi::c_int {
    if node.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    let mut discard: uint64_t = 0 as uint64_t;
    let mut discard_internal: uint64_t = 0 as uint64_t;
    let mut expr: flecs_script_dep_expr_ctx_t = flecs_script_dep_expr_ctx_t {
        deps: ctx,
        input: &raw mut (*stmt).direct_input,
        internal: &raw mut (*stmt).direct_internal,
    };
    if (*ctx).no_deps {
        expr.input = &raw mut discard;
        expr.internal = &raw mut discard_internal;
    } else if flecs_expr_visit_refs(
        &raw mut (*(*(*ctx).v).base.script).pub_0,
        node,
        Some(
            flecs_script_dep_expr_ref
                as unsafe extern "C" fn(
                    *const ecs_script_ref_t,
                    *mut ecs_expr_node_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        &raw mut expr as *mut ::core::ffi::c_void,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int)
    }
    return flecs_script_dep_expr_var(
        &raw mut node,
        &raw mut expr as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_script_dep_id(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut id: *mut ecs_script_id_t,
    mut stmt: *mut ecs_script_node_t,
) -> ::core::ffi::c_int {
    if flecs_script_dep_expr(ctx, (*id).first_expr, stmt) != 0
        || flecs_script_dep_expr(ctx, (*id).second_expr, stmt) != 0
        || flecs_script_dep_expr(ctx, (*id).index_expr, stmt) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    flecs_script_dep_var_get(
        ctx,
        (*id).first_sp,
        &raw mut (*stmt).direct_input,
        &raw mut (*stmt).direct_internal,
    );
    flecs_script_dep_var_get(
        ctx,
        (*id).second_sp,
        &raw mut (*stmt).direct_input,
        &raw mut (*stmt).direct_internal,
    );
    flecs_script_dep_var_get(
        ctx,
        (*id).index_sp,
        &raw mut (*stmt).direct_input,
        &raw mut (*stmt).direct_internal,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_symbol_scope(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut symbol: int32_t,
    mut scope_slot: int32_t,
) {
    if symbol < 0 as int32_t {
        return;
    }
    let mut slots: *mut ecs_vec_t = &raw mut (*(*(*ctx).v).base.script)
        .state
        .symbol_slots;
    if symbol >= ecs_vec_count(slots) {
        return;
    }
    (*(ecs_vec_get(
        slots,
        ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
        symbol,
    ) as *mut ecs_script_symbol_slot_t))
        .scope_slot = scope_slot;
}
unsafe extern "C" fn flecs_script_dep_region(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut node: *mut ecs_script_node_t,
    mut scope_first: int32_t,
    mut for_first: int32_t,
) {
    (*node).region = 0 as ::core::ffi::c_int as int32_t;
    let mut region: ecs_script_region_t = ecs_script_region_t {
        scope_first: scope_first,
        scope_count: (*ctx).scope_count - scope_first,
        for_first: for_first,
        for_count: (*ctx).for_count - for_first,
    };
    if region.scope_count == 0 && region.for_count == 0 {
        return;
    }
    let mut regions: *mut ecs_vec_t = &raw mut (*(*(*ctx).v).base.script).regions;
    let mut count: int32_t = ecs_vec_count(regions);
    if count == 0
        || memcmp(
            ecs_vec_last(
                regions,
                ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t,
            ) as *mut ecs_script_region_t as *const ::core::ffi::c_void,
            &raw mut region as *const ::core::ffi::c_void,
            ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t as size_t,
        ) != 0
    {
        *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            regions,
            ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t,
        ) as *mut ecs_script_region_t)
            .offset(0 as ::core::ffi::c_int as isize) = region;
        count += 1;
    }
    (*node).region = count;
}
unsafe extern "C" fn flecs_script_dep_child(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut node: *mut ecs_script_node_t,
    mut scope: *mut ecs_script_scope_t,
    mut conditional: bool,
) -> ::core::ffi::c_int {
    let mut enclosing_input: uint64_t = (*ctx).enclosing_input;
    let mut enclosing_internal: uint64_t = (*ctx).enclosing_internal;
    (*ctx).enclosing_input |= (*node).direct_input;
    (*ctx).enclosing_internal |= (*node).direct_internal;
    (*ctx).conditional = ((*ctx).conditional as ::core::ffi::c_int
        + conditional as ::core::ffi::c_int) as int32_t;
    let mut result: ::core::ffi::c_int = flecs_script_dep_scope(ctx, scope);
    (*ctx).conditional = ((*ctx).conditional as ::core::ffi::c_int
        - conditional as ::core::ffi::c_int) as int32_t;
    (*ctx).enclosing_input = enclosing_input;
    (*ctx).enclosing_internal = enclosing_internal;
    (*node).input |= (*scope).node.input;
    (*node).internal |= (*scope).node.internal;
    return result;
}
unsafe extern "C" fn flecs_script_dep_node_impl(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut node: *mut ecs_script_node_t,
) -> ::core::ffi::c_int {
    (*node).input = 0 as uint64_t;
    (*node).direct_input = 0 as uint64_t;
    (*node).internal = 0 as uint64_t;
    (*node).direct_internal = 0 as uint64_t;
    let mut scope_slot: int32_t = if !(*ctx).scope.is_null() {
        (*(*ctx).scope).scope_slot
    } else {
        -(1 as int32_t)
    };
    match (*node).kind as ::core::ffi::c_uint {
        0 => return flecs_script_dep_scope(ctx, node as *mut ecs_script_scope_t),
        1 | 3 => {
            let mut n: *mut ecs_script_tag_t = node as *mut ecs_script_tag_t;
            if flecs_script_dep_id(ctx, &raw mut (*n).id, node) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
            if (*node).kind as ::core::ffi::c_uint
                == EcsAstTag as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut already_owned: bool = false;
                if flecs_script_dep_component_owner(
                    ctx,
                    node,
                    &raw mut (*n).id,
                    &raw mut already_owned,
                ) != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*n).component_slot = if already_owned as ::core::ffi::c_int != 0 {
                    -(1 as int32_t)
                } else {
                    let fresh2 = (*ctx).component_count;
                    (*ctx).component_count = (*ctx).component_count + 1;
                    fresh2
                };
            }
        }
        2 | 4 => {
            let mut n_0: *mut ecs_script_component_t = node
                as *mut ecs_script_component_t;
            if flecs_script_dep_id(ctx, &raw mut (*n_0).id, node) != 0
                || flecs_script_dep_expr(ctx, (*n_0).expr, node) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            if (*node).kind as ::core::ffi::c_uint
                == EcsAstComponent as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if (*n_0).is_partial {
                    flecs_script_dep_component_partial(ctx, node, &raw mut (*n_0).id);
                    (*n_0).component_slot = -(1 as ::core::ffi::c_int) as int32_t;
                } else {
                    let mut already_owned_0: bool = false_0 != 0;
                    if flecs_script_dep_component_owner(
                        ctx,
                        node,
                        &raw mut (*n_0).id,
                        &raw mut already_owned_0,
                    ) != 0
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    (*n_0).component_slot = if already_owned_0 as ::core::ffi::c_int != 0
                    {
                        -(1 as int32_t)
                    } else {
                        let fresh3 = (*ctx).component_count;
                        (*ctx).component_count = (*ctx).component_count + 1;
                        fresh3
                    };
                }
            }
        }
        5 => {
            let mut n_1: *mut ecs_script_with_t = node as *mut ecs_script_with_t;
            if flecs_script_dep_scope(ctx, (*n_1).expressions) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
            (*node).direct_input = (*(*n_1).expressions).node.input;
            (*node).direct_internal = (*(*n_1).expressions).node.internal;
            if flecs_script_dep_child(ctx, node, (*n_1).scope, false_0 != 0) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
        }
        7 => {
            flecs_script_dep_symbol_scope(
                ctx,
                (*(node as *mut ecs_script_module_t)).symbol,
                scope_slot,
            );
        }
        20 => {
            flecs_script_dep_symbol_scope(
                ctx,
                (*(node as *mut ecs_script_function_node_t)).symbol,
                scope_slot,
            );
        }
        9 => {
            let mut n_2: *mut ecs_script_template_node_t = node
                as *mut ecs_script_template_node_t;
            flecs_script_dep_symbol_scope(ctx, (*n_2).symbol, scope_slot);
            if flecs_script_dep_template(ctx, n_2) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
        }
        10 | 11 => {
            let mut n_3: *mut ecs_script_var_node_t = node as *mut ecs_script_var_node_t;
            if !(*node).skip {
                let mut member: *mut ecs_script_template_member_t = ::core::ptr::null_mut::<
                    ecs_script_template_member_t,
                >();
                if (*n_3).base_member != 0 {
                    if (*ctx).template.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"ctx->template != NULL\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/deps.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            879 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label: {
                        if !(*ctx).template.is_null() {} else {
                            __assert_fail(
                                b"ctx->template != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/deps.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                879 as ::core::ffi::c_uint,
                                b"int flecs_script_dep_node_impl(flecs_script_dep_ctx_t *, ecs_script_node_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    member = ecs_vec_get(
                        &raw mut (*(*ctx).template).members,
                        ::core::mem::size_of::<ecs_script_template_member_t>()
                            as ecs_size_t,
                        (*n_3).base_member - 1 as int32_t,
                    ) as *mut ecs_script_template_member_t;
                } else {
                    if (*ctx).template.is_null()
                        || (*ctx).member
                            >= ecs_vec_count(&raw mut (*(*ctx).template).members)
                    {
                        flecs_script_eval_error_(
                            (*ctx).v,
                            node as *const ecs_script_node_t,
                            b"variable '%s' is not a template member\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*n_3).name,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                    let fresh4 = (*ctx).member;
                    (*ctx).member = (*ctx).member + 1;
                    member = ecs_vec_get(
                        &raw mut (*(*ctx).template).members,
                        ::core::mem::size_of::<ecs_script_template_member_t>()
                            as ecs_size_t,
                        fresh4,
                    ) as *mut ecs_script_template_member_t;
                    flecs_script_dep_var_set(
                        ctx,
                        (*n_3).sp,
                        (*member).input,
                        0 as uint64_t,
                    );
                }
                if flecs_script_dep_expr(ctx, (*n_3).expr, node) != 0 {
                    return -(1 as ::core::ffi::c_int);
                }
                (*node).input = (*node).direct_input | (*member).input;
                return 0 as ::core::ffi::c_int;
            }
        }
        12 | 13 | 14 => {
            let mut n_4: *mut ecs_script_var_node_t = node as *mut ecs_script_var_node_t;
            (*n_4).computed = 0 as ::core::ffi::c_int as int32_t;
            if !(*node).skip {
                let mut no_deps: bool = (*ctx).no_deps;
                (*ctx).no_deps = no_deps as ::core::ffi::c_int != 0
                    || (*node).kind as ::core::ffi::c_uint
                        == EcsAstExportMut as ::core::ffi::c_int as ::core::ffi::c_uint;
                let mut dep_result: ::core::ffi::c_int = flecs_script_dep_expr(
                    ctx,
                    (*n_4).expr,
                    node,
                );
                (*ctx).no_deps = no_deps;
                if dep_result != 0 {
                    return -(1 as ::core::ffi::c_int);
                }
                if (*node).kind as ::core::ffi::c_uint
                    == EcsAstConst as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let mut computed: bool = (*ctx).reactive as ::core::ffi::c_int != 0
                        && (*ctx).conditional == 0 && !(*n_4).is_await
                        && (*ctx).computed_count < 64 as int32_t;
                    if computed {
                        let fresh5 = (*ctx).computed_count;
                        (*ctx).computed_count = (*ctx).computed_count + 1;
                        let mut slot: int32_t = fresh5;
                        (*n_4).computed = slot + 1 as int32_t;
                        flecs_script_dep_var_set(
                            ctx,
                            (*n_4).sp,
                            0 as uint64_t,
                            (1 as ::core::ffi::c_int as uint64_t) << slot,
                        );
                    } else {
                        flecs_script_dep_var_set(
                            ctx,
                            (*n_4).sp,
                            (*node).direct_input,
                            (*node).direct_internal,
                        );
                    }
                } else {
                    flecs_script_dep_symbol_scope(ctx, (*n_4).symbol, scope_slot);
                }
            }
        }
        15 => {
            let mut n_5: *mut ecs_script_entity_t = node as *mut ecs_script_entity_t;
            flecs_script_dep_symbol_scope(ctx, (*n_5).symbol, scope_slot);
            if flecs_script_dep_expr(ctx, (*n_5).name_expr, node) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
            flecs_script_dep_var_get(
                ctx,
                (*n_5).kind_sp,
                &raw mut (*node).direct_input,
                &raw mut (*node).direct_internal,
            );
            let mut entity_symbol: int32_t = (*ctx).entity_symbol;
            let mut entity: *mut ecs_script_entity_t = (*ctx).entity;
            (*n_5).parent = entity;
            (*ctx).entity_symbol = (*n_5).symbol;
            (*ctx).entity = n_5;
            let mut result: ::core::ffi::c_int = flecs_script_dep_child(
                ctx,
                node,
                (*n_5).scope,
                false_0 != 0,
            );
            (*ctx).entity_symbol = entity_symbol;
            (*ctx).entity = entity;
            if result != 0 {
                return -(1 as ::core::ffi::c_int);
            }
        }
        16 => {
            let mut n_6: *mut ecs_script_pair_scope_t = node
                as *mut ecs_script_pair_scope_t;
            flecs_script_dep_symbol_scope(ctx, (*n_6).id.first_symbol, scope_slot);
            flecs_script_dep_symbol_scope(ctx, (*n_6).id.second_symbol, scope_slot);
            if flecs_script_dep_id(ctx, &raw mut (*n_6).id, node) != 0
                || flecs_script_dep_child(ctx, node, (*n_6).scope, false_0 != 0) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        17 => {
            let mut n_7: *mut ecs_script_if_t = node as *mut ecs_script_if_t;
            (*(*n_7).if_true).alternative = (*n_7).if_false;
            (*(*n_7).if_false).alternative = (*n_7).if_true;
            if flecs_script_dep_expr(ctx, (*n_7).expr, node) != 0
                || flecs_script_dep_child(ctx, node, (*n_7).if_true, true_0 != 0) != 0
                || flecs_script_dep_child(ctx, node, (*n_7).if_false, true_0 != 0) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        18 => {
            let mut n_8: *mut ecs_script_for_t = node as *mut ecs_script_for_t;
            if flecs_script_dep_expr(ctx, (*n_8).from, node) != 0
                || flecs_script_dep_expr(ctx, (*n_8).to, node) != 0
                || flecs_script_dep_expr(ctx, (*n_8).expr, node) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            let fresh6 = (*ctx).for_count;
            (*ctx).for_count = (*ctx).for_count + 1;
            (*n_8).for_slot = fresh6;
            let mut i: int32_t = 0;
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < (*n_8).loop_var_count {
                flecs_script_dep_var_set(
                    ctx,
                    (*n_8).loop_var_sp[i as usize],
                    (*node).direct_input,
                    (*node).direct_internal,
                );
                i += 1;
            }
            if flecs_script_dep_child(ctx, node, (*n_8).scope, true_0 != 0) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
        }
        21 => {
            if flecs_script_dep_expr(
                ctx,
                (*(node as *mut ecs_script_await_t)).expr,
                node,
            ) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        24 => {
            if flecs_script_dep_child(
                ctx,
                node,
                (*(node as *mut ecs_script_async_t)).scope,
                true_0 != 0,
            ) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            (*node).input = if !(*ctx).template.is_null() {
                (*(*ctx).template).async_input
            } else {
                0 as uint64_t
            };
            (*node).internal = 0 as uint64_t;
        }
        25 => {
            let mut n_9: *mut ecs_script_while_t = node as *mut ecs_script_while_t;
            if flecs_script_dep_expr(ctx, (*n_9).expr, node) != 0
                || flecs_script_dep_child(ctx, node, (*n_9).scope, true_0 != 0) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        26 => {
            if flecs_script_dep_expr(
                ctx,
                (*(node as *mut ecs_script_assign_t)).expr,
                node,
            ) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        22 => {
            let mut n_10: *mut ecs_script_try_t = node as *mut ecs_script_try_t;
            if flecs_script_dep_child(ctx, node, (*n_10).try_scope, true_0 != 0) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
            let mut catches: *mut ecs_script_catch_t = ecs_vec_first(
                &raw mut (*n_10).catches,
            ) as *mut ecs_script_catch_t;
            let mut i_0: int32_t = 0;
            let mut count: int32_t = ecs_vec_count(&raw mut (*n_10).catches);
            i_0 = 0 as ::core::ffi::c_int as int32_t;
            while i_0 < count {
                if flecs_script_dep_child(
                    ctx,
                    node,
                    (*catches.offset(i_0 as isize)).scope,
                    true_0 != 0,
                ) != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
                i_0 += 1;
            }
        }
        6 | 8 | 19 | 23 | _ => {}
    }
    (*node).input |= (*node).direct_input;
    (*node).internal |= (*node).direct_internal;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_node(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut node: *mut ecs_script_node_t,
) -> ::core::ffi::c_int {
    let mut scope_first: int32_t = (*ctx).scope_count;
    let mut for_first: int32_t = (*ctx).for_count;
    let mut result: ::core::ffi::c_int = flecs_script_dep_node_impl(ctx, node);
    if result == 0 {
        flecs_script_dep_region(ctx, node, scope_first, for_first);
    }
    return result;
}
unsafe extern "C" fn flecs_script_dep_scope(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut scope: *mut ecs_script_scope_t,
) -> ::core::ffi::c_int {
    let mut for_first: int32_t = (*ctx).for_count;
    let mut prev_scope: *mut ecs_script_scope_t = (*ctx).scope;
    (*ctx).scope = scope;
    let fresh1 = (*ctx).scope_count;
    (*ctx).scope_count = (*ctx).scope_count + 1;
    (*scope).scope_slot = fresh1;
    (*scope).node.input = 0 as uint64_t;
    (*scope).node.direct_input = 0 as uint64_t;
    (*scope).node.internal = 0 as uint64_t;
    (*scope).node.direct_internal = 0 as uint64_t;
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(&raw mut (*scope).stmts)
        as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if flecs_script_dep_node(ctx, *stmts.offset(i as isize)) != 0 {
            (*ctx).scope = prev_scope;
            return -(1 as ::core::ffi::c_int);
        }
        (*scope).node.input |= (**stmts.offset(i as isize)).input;
        (*scope).node.internal |= (**stmts.offset(i as isize)).internal;
        i += 1;
    }
    let mut next_input: uint64_t = 0 as uint64_t;
    let mut next_internal: uint64_t = 0 as uint64_t;
    i = count - 1 as int32_t;
    while i >= 0 as int32_t {
        if (**stmts.offset(i as isize)).kind as ::core::ffi::c_uint
            == EcsAstAnnotation as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (**stmts.offset(i as isize)).input = next_input;
            (**stmts.offset(i as isize)).internal = next_internal;
            (*scope).node.input |= next_input;
            (*scope).node.internal |= next_internal;
        } else {
            next_input = (**stmts.offset(i as isize)).input;
            next_internal = (**stmts.offset(i as isize)).internal;
        }
        i -= 1;
    }
    (*ctx).scope = prev_scope;
    flecs_script_dep_region(ctx, &raw mut (*scope).node, (*scope).scope_slot, for_first);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_assign_refs(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut refs: *mut ecs_vec_t,
) -> ::core::ffi::c_int {
    let mut array: *mut ecs_script_ref_t = ecs_vec_first(refs) as *mut ecs_script_ref_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(refs);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if flecs_script_dep_input_new(ctx, &raw mut (*array.offset(i as isize)).input)
            != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_template_init(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut outer: *mut flecs_script_dep_ctx_t,
) -> ::core::ffi::c_int {
    let mut template: *mut ecs_script_template_t = (*ctx).template;
    (*template).input_count = 0 as ::core::ffi::c_int as int32_t;
    (*template).async_input = UINT64_MAX as uint64_t;
    let mut members: *mut ecs_script_template_member_t = ecs_vec_first(
        &raw mut (*template).members,
    ) as *mut ecs_script_template_member_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*template).members);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if flecs_script_dep_input_new(ctx, &raw mut (*members.offset(i as isize)).input)
            != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        if (*members.offset(i as isize)).is_mut {
            (*template).async_input &= !(*members.offset(i as isize)).input;
        }
        i += 1;
    }
    if flecs_script_dep_assign_refs(ctx, &raw mut (*template).refs) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if (*template).parent_type != 0 {
        let mut parent: *const EcsScript = ecs_get_id(
            (*(*ctx).v).world,
            (*template).parent_type,
            FLECS_IDEcsScriptID_ as ecs_id_t,
        ) as *const EcsScript;
        if !(!parent.is_null() && !(*parent).template_.is_null()) {
            ecs_assert_log_(
                7 as int32_t,
                b"parent != NULL && parent->template_ != NULL\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/deps.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1157 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !parent.is_null() && !(*parent).template_.is_null() {} else {
                __assert_fail(
                    b"parent != ((void*)0) && parent->template_ != ((void*)0)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/deps.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1157 as ::core::ffi::c_uint,
                    b"int flecs_script_dep_template_init(flecs_script_dep_ctx_t *, flecs_script_dep_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*ctx).parent_muts = (*(*parent).template_).muts.type_0;
    }
    let mut capture_sp: *mut int32_t = ecs_vec_first(&raw mut (*template).capture_sp)
        as *mut int32_t;
    count = ecs_vec_count(&raw mut (*template).capture_sp);
    ecs_vec_set_count(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*template).capture_input,
        ::core::mem::size_of::<ecs_script_template_capture_t>() as ecs_size_t,
        count,
    );
    let mut captures: *mut ecs_script_template_capture_t = ecs_vec_first(
        &raw mut (*template).capture_input,
    ) as *mut ecs_script_template_capture_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut outer_input: uint64_t = 0 as uint64_t;
        let mut outer_internal: uint64_t = 0 as uint64_t;
        let mut input: uint64_t = 0 as uint64_t;
        flecs_script_dep_var_get(
            outer,
            *capture_sp.offset(i as isize),
            &raw mut outer_input,
            &raw mut outer_internal,
        );
        if (outer_input != 0 || outer_internal != 0)
            && flecs_script_dep_input_new(ctx, &raw mut input) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        (*captures.offset(i as isize)).outer_input = outer_input;
        (*captures.offset(i as isize)).outer_internal = outer_internal;
        (*captures.offset(i as isize)).input = input;
        flecs_script_dep_var_set(ctx, i, input, 0 as uint64_t);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*template).inherited_count {
        flecs_script_dep_var_set(
            ctx,
            (*members.offset(i as isize)).sp,
            (*members.offset(i as isize)).input,
            0 as uint64_t,
        );
        i += 1;
    }
    (*ctx).member = (*template).inherited_count;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_dep_analyze(
    mut ctx: *mut flecs_script_dep_ctx_t,
    mut scope: *mut ecs_script_scope_t,
    mut outer: *mut flecs_script_dep_ctx_t,
) -> ::core::ffi::c_int {
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ctx).vars,
        ::core::mem::size_of::<flecs_script_dep_var_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_script_dep_var_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ctx).dyn_refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ref_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ctx).component_owners,
        ::core::mem::size_of::<flecs_script_component_owner_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_script_component_owner_t>\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    ecs_map_init(
        &raw mut (*ctx).owner_index,
        ::core::ptr::null_mut::<ecs_allocator_t>(),
    );
    (*ctx).owner_fuzzy_first = -(1 as ::core::ffi::c_int) as int32_t;
    (*ctx).owner_fuzzy_last = -(1 as ::core::ffi::c_int) as int32_t;
    let mut result: ::core::ffi::c_int = if !(*ctx).template.is_null() {
        flecs_script_dep_template_init(ctx, outer)
    } else {
        flecs_script_dep_assign_refs(ctx, (*ctx).refs)
    };
    if result == 0 {
        result = flecs_script_dep_scope(ctx, scope);
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ctx).vars,
        ::core::mem::size_of::<flecs_script_dep_var_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ctx).dyn_refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ctx).component_owners,
        ::core::mem::size_of::<flecs_script_component_owner_t>() as ecs_size_t,
    );
    ecs_map_fini(&raw mut (*ctx).owner_index);
    return result;
}
unsafe extern "C" fn flecs_script_dep_template(
    mut outer: *mut flecs_script_dep_ctx_t,
    mut node: *mut ecs_script_template_node_t,
) -> ::core::ffi::c_int {
    let mut entity: ecs_entity_t = flecs_script_symbol_entity(
        (*outer).v,
        (*node).symbol,
    );
    let mut script: *const EcsScript = ecs_get_id(
        (*(*outer).v).world,
        entity,
        FLECS_IDEcsScriptID_ as ecs_id_t,
    ) as *const EcsScript;
    if script.is_null() || (*script).template_.is_null() {
        flecs_script_eval_error_(
            (*outer).v,
            node as *const ecs_script_node_t,
            b"'%s' is not a template\0" as *const u8 as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut template: *mut ecs_script_template_t = (*script).template_;
    let mut capture_sp: *mut int32_t = ecs_vec_first(&raw mut (*template).capture_sp)
        as *mut int32_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*template).capture_sp);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_script_dep_var_get(
            outer,
            *capture_sp.offset(i as isize),
            &raw mut (*node).node.direct_input,
            &raw mut (*node).node.direct_internal,
        );
        i += 1;
    }
    let mut ctx: flecs_script_dep_ctx_t = flecs_script_dep_ctx_t {
        v: (*outer).v,
        template: template,
        refs: &raw mut (*template).refs,
        dyn_refs: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        vars: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        component_owners: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        owner_index: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        owner_fuzzy_first: 0,
        owner_fuzzy_last: 0,
        input_count: &raw mut (*template).input_count,
        scope_count: 0,
        component_count: 0,
        for_count: 0,
        computed_count: 0,
        member: 0,
        entity_symbol: (*template).root_symbol,
        parent_muts: 0,
        reactive: true_0 != 0,
        no_deps: false,
        conditional: 0,
        enclosing_input: 0,
        enclosing_internal: 0,
        entity: ::core::ptr::null_mut::<ecs_script_entity_t>(),
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
    };
    if flecs_script_dep_analyze(&raw mut ctx, (*(*template).node).scope, outer) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*template).scope_count = ctx.scope_count;
    (*template).component_count = ctx.component_count;
    (*template).for_count = ctx.for_count;
    (*template).computed_count = ctx.computed_count;
    flecs_script_dep_symbol_scope(
        &raw mut ctx,
        (*template).root_symbol,
        (*(*(*template).node).scope).scope_slot,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_analyze_dependencies(
    mut v: *mut ecs_script_eval_visitor_t,
    mut scope: *mut ecs_script_scope_t,
) -> ::core::ffi::c_int {
    let mut impl_0: *mut ecs_script_impl_t = (*v).base.script;
    (*impl_0).input_count = 0 as ::core::ffi::c_int as int32_t;
    ecs_vec_clear(&raw mut (*impl_0).regions);
    let mut ctx: flecs_script_dep_ctx_t = flecs_script_dep_ctx_t {
        v: v,
        template: ::core::ptr::null_mut::<ecs_script_template_t>(),
        refs: &raw mut (*impl_0).refs,
        dyn_refs: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        vars: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        component_owners: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        owner_index: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        owner_fuzzy_first: 0,
        owner_fuzzy_last: 0,
        input_count: &raw mut (*impl_0).input_count,
        scope_count: 0,
        component_count: 0,
        for_count: 0,
        computed_count: 0,
        member: 0,
        entity_symbol: -(1 as int32_t),
        parent_muts: 0,
        reactive: (*impl_0).entity != 0 as ecs_entity_t,
        no_deps: false,
        conditional: 0,
        enclosing_input: 0,
        enclosing_internal: 0,
        entity: ::core::ptr::null_mut::<ecs_script_entity_t>(),
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
    };
    if flecs_script_dep_analyze(
        &raw mut ctx,
        scope,
        ::core::ptr::null_mut::<flecs_script_dep_ctx_t>(),
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    flecs_script_state_resize(
        &raw mut (*impl_0).state,
        ctx.scope_count,
        ctx.component_count,
        ctx.for_count,
        ctx.computed_count,
    );
    return 0 as ::core::ffi::c_int;
}

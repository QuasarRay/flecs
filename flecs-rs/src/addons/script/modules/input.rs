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
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_remove_ordered(v: *mut ecs_vec_t, size: ecs_size_t, index: int32_t);
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut ecs_os_api: ecs_os_api_t;
    static EcsChildOf: ecs_entity_t;
    fn ecs_is_fini(world: *const ecs_world_t) -> bool;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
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
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_target(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        rel: ecs_entity_t,
        index: int32_t,
    ) -> ecs_entity_t;
    fn ecs_lookup(
        world: *const ecs_world_t,
        path: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_set_scope(world: *mut ecs_world_t, scope: ecs_entity_t) -> ecs_entity_t;
    fn ecs_set_name_prefix(
        world: *mut ecs_world_t,
        prefix: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn ecs_component_init(
        world: *mut ecs_world_t,
        desc: *const ecs_component_desc_t,
    ) -> ecs_entity_t;
    fn ecs_set_hooks_id(
        world: *mut ecs_world_t,
        component: ecs_entity_t,
        hooks: *const ecs_type_hooks_t,
    );
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_script_tasks_progress(world: *mut ecs_world_t) -> int32_t;
    fn ecs_script_future_resolve(
        future: *mut ecs_script_future_t,
        value: *const ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn ecs_script_future_reject(
        future: *mut ecs_script_future_t,
        error: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ecs_script_future_release(future: *mut ecs_script_future_t);
    fn ecs_async_function_init(
        world: *mut ecs_world_t,
        desc: *const ecs_async_function_desc_t,
    ) -> ecs_entity_t;
    fn ecs_async_method_init(
        world: *mut ecs_world_t,
        desc: *const ecs_async_function_desc_t,
    ) -> ecs_entity_t;
    fn FlecsScriptImport(world: *mut ecs_world_t);
    static FLECS_IDecs_bool_tID_: ecs_entity_t;
    static FLECS_IDecs_u32_tID_: ecs_entity_t;
    static FLECS_IDecs_u64_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_f32_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    fn ecs_struct_init(
        world: *mut ecs_world_t,
        desc: *const ecs_struct_desc_t,
    ) -> ecs_entity_t;
    fn ecs_import_c(
        world: *mut ecs_world_t,
        module: ecs_module_action_t,
        module_name_c: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_module_init(
        world: *mut ecs_world_t,
        c_name: *const ::core::ffi::c_char,
        desc: *const ecs_component_desc_t,
    ) -> ecs_entity_t;
    fn flecs_script_runtime_get(world: *mut ecs_world_t) -> *mut ecs_script_runtime_t;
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
pub type ecs_module_action_t = Option<unsafe extern "C" fn(*mut ecs_world_t) -> ()>;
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
pub struct ecs_component_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub type_0: ecs_type_info_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptMouseEvent {
    pub target: ecs_entity_t,
    pub screen_x: ::core::ffi::c_float,
    pub screen_y: ::core::ffi::c_float,
    pub local_x: ::core::ffi::c_float,
    pub local_y: ::core::ffi::c_float,
    pub delta_x: ::core::ffi::c_float,
    pub delta_y: ::core::ffi::c_float,
    pub button: int32_t,
    pub buttons: uint32_t,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
    pub id: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptKeyboardEvent {
    pub key: *mut ::core::ffi::c_char,
    pub down: bool,
    pub repeat: bool,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
    pub id: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptFocusEvent {
    pub target: ecs_entity_t,
    pub related: ecs_entity_t,
    pub id: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptActivateEvent {
    pub target: ecs_entity_t,
    pub keyboard: bool,
    pub local_x: ::core::ffi::c_float,
    pub local_y: ::core::ffi::c_float,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
    pub id: uint64_t,
}
pub type ecs_script_focus_source_t = ::core::ffi::c_uint;
pub const EcsScriptFocusScript: ecs_script_focus_source_t = 2;
pub const EcsScriptFocusSet: ecs_script_focus_source_t = 1;
pub const EcsScriptFocusPress: ecs_script_focus_source_t = 0;
pub type ecs_script_to_local_t = Option<
    unsafe extern "C" fn(
        *mut ecs_world_t,
        ecs_entity_t,
        ::core::ffi::c_float,
        ::core::ffi::c_float,
        *mut ::core::ffi::c_float,
        *mut ::core::ffi::c_float,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type ecs_script_to_screen_t = Option<
    unsafe extern "C" fn(
        *mut ecs_world_t,
        ecs_entity_t,
        ::core::ffi::c_float,
        ::core::ffi::c_float,
        *mut ::core::ffi::c_float,
        *mut ::core::ffi::c_float,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type ecs_script_to_focus_t = Option<
    unsafe extern "C" fn(
        *mut ecs_world_t,
        ecs_entity_t,
        ecs_entity_t,
        ecs_script_focus_source_t,
        *mut ::core::ffi::c_void,
    ) -> ecs_entity_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_event_hooks_t {
    pub to_local: ecs_script_to_local_t,
    pub to_focus: ecs_script_to_focus_t,
    pub to_screen: ecs_script_to_screen_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_event_result_t {
    pub resolved: int32_t,
    pub stopped: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptInputState {
    pub waiters: ecs_vec_t,
    pub last: EcsScriptMouseEvent,
    pub pressed_mask: uint32_t,
    pub released_mask: uint32_t,
    pub pressed: ecs_entity_t,
    pub focus: ecs_entity_t,
    pub hover: ecs_entity_t,
    pub prev_hover: ecs_entity_t,
    pub space: ecs_entity_t,
    pub hooks: ecs_script_event_hooks_t,
    pub last_id: uint64_t,
    pub current: uint64_t,
    pub resolved: int32_t,
    pub resolved_total: int32_t,
    pub stopped: bool,
}
pub type flecs_script_input_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptInputKindCount: flecs_script_input_kind_t = 12;
pub const FlecsScriptInputActivate: flecs_script_input_kind_t = 11;
pub const FlecsScriptInputBlur: flecs_script_input_kind_t = 10;
pub const FlecsScriptInputFocus: flecs_script_input_kind_t = 9;
pub const FlecsScriptInputKeyUp: flecs_script_input_kind_t = 8;
pub const FlecsScriptInputKeyDown: flecs_script_input_kind_t = 7;
pub const FlecsScriptInputLeave: flecs_script_input_kind_t = 6;
pub const FlecsScriptInputEnter: flecs_script_input_kind_t = 5;
pub const FlecsScriptInputMove: flecs_script_input_kind_t = 4;
pub const FlecsScriptInputClick: flecs_script_input_kind_t = 3;
pub const FlecsScriptInputRelease: flecs_script_input_kind_t = 2;
pub const FlecsScriptInputDrag: flecs_script_input_kind_t = 1;
pub const FlecsScriptInputPress: flecs_script_input_kind_t = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_function_ctx_t {
    pub world: *mut ecs_world_t,
    pub function: ecs_entity_t,
    pub entity: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
}
pub type ecs_async_function_cancel_t = Option<
    unsafe extern "C" fn(*const ecs_function_ctx_t, *mut ecs_script_future_t) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_input_waiter_t {
    pub future: *mut ecs_script_future_t,
    pub target: ecs_entity_t,
    pub kind: flecs_script_input_kind_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_async_function_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub parent: ecs_entity_t,
    pub params: [ecs_script_parameter_t; 16],
    pub return_type: ecs_entity_t,
    pub callback: ecs_async_function_callback_t,
    pub cancel: ecs_async_function_cancel_t,
    pub ctx: *mut ::core::ffi::c_void,
}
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
pub struct ecs_script_parameter_t {
    pub name: *const ::core::ffi::c_char,
    pub type_0: ecs_entity_t,
    pub optional: bool,
    pub brief: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_struct_desc_t {
    pub entity: ecs_entity_t,
    pub members: [ecs_member_t; 32],
    pub create_member_entities: bool,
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
pub struct ecs_member_value_range_t {
    pub min: ::core::ffi::c_double,
    pub max: ::core::ffi::c_double,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub static mut FLECS_IDEcsScriptMouseEventID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptKeyboardEventID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptFocusEventID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptActivateEventID_: ecs_entity_t = 0;
pub const FLECS_SCRIPT_INPUT_PROGRESS_MAX: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
static mut flecs_script_input_names: [*const ::core::ffi::c_char; 12] = [
    b"press\0" as *const u8 as *const ::core::ffi::c_char,
    b"drag\0" as *const u8 as *const ::core::ffi::c_char,
    b"release\0" as *const u8 as *const ::core::ffi::c_char,
    b"click\0" as *const u8 as *const ::core::ffi::c_char,
    b"move\0" as *const u8 as *const ::core::ffi::c_char,
    b"enter\0" as *const u8 as *const ::core::ffi::c_char,
    b"leave\0" as *const u8 as *const ::core::ffi::c_char,
    b"key_down\0" as *const u8 as *const ::core::ffi::c_char,
    b"key_up\0" as *const u8 as *const ::core::ffi::c_char,
    b"focus\0" as *const u8 as *const ::core::ffi::c_char,
    b"blur\0" as *const u8 as *const ::core::ffi::c_char,
    b"activate\0" as *const u8 as *const ::core::ffi::c_char,
];
static mut FLECS_IDEcsScriptInputStateID_: ecs_entity_t = 0;
unsafe extern "C" fn EcsScriptInputState_ctor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut state: *mut EcsScriptInputState = (_ptr as *mut EcsScriptInputState)
            .offset(i as isize) as *mut EcsScriptInputState;
        memset(
            state as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<EcsScriptInputState>() as ecs_size_t as size_t,
        );
        ecs_vec_init_w_dbg_info(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*state).waiters,
            ::core::mem::size_of::<flecs_script_input_waiter_t>() as ecs_size_t,
            0 as int32_t,
            b"vec<flecs_script_input_waiter_t>\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        i += 1;
    }
}
unsafe extern "C" fn EcsScriptInputState_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut state: *mut EcsScriptInputState = (_ptr as *mut EcsScriptInputState)
            .offset(i as isize) as *mut EcsScriptInputState;
        let mut waiters: *mut flecs_script_input_waiter_t = ecs_vec_first(
            &raw mut (*state).waiters,
        ) as *mut flecs_script_input_waiter_t;
        let mut w: int32_t = 0 as int32_t;
        while w < ecs_vec_count(&raw mut (*state).waiters) {
            ecs_script_future_release((*waiters.offset(w as isize)).future);
            w += 1;
        }
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*state).waiters,
            ::core::mem::size_of::<flecs_script_input_waiter_t>() as ecs_size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_input_state(
    mut world: *mut ecs_world_t,
) -> *mut EcsScriptInputState {
    if FLECS_IDEcsScriptInputStateID_ == 0
        || ecs_is_fini(world) as ::core::ffi::c_int != 0
    {
        return ::core::ptr::null_mut::<EcsScriptInputState>();
    }
    return ecs_get_mut_id(
        world,
        FLECS_IDEcsScriptInputStateID_,
        FLECS_IDEcsScriptInputStateID_ as ecs_id_t,
    ) as *mut EcsScriptInputState;
}
unsafe extern "C" fn flecs_script_input_wait(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut future: *mut ecs_script_future_t,
) {
    let mut kind: flecs_script_input_kind_t = (*ctx).ctx as uintptr_t
        as flecs_script_input_kind_t;
    let mut target: ecs_entity_t = *((*argv.offset(0 as ::core::ffi::c_int as isize)).ptr
        as *mut ecs_entity_t);
    let mut state: *mut EcsScriptInputState = flecs_script_input_state((*ctx).world);
    if target == 0 || state.is_null() {
        let mut msg: [::core::ffi::c_char; 64] = [0; 64];
        snprintf(
            &raw mut msg as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 64]>(),
            b"on.%s expects an entity\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_script_input_names[kind as usize],
        );
        ecs_script_future_reject(future, &raw mut msg as *mut ::core::ffi::c_char);
        ecs_script_future_release(future);
        return;
    }
    *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*state).waiters,
        ::core::mem::size_of::<flecs_script_input_waiter_t>() as ecs_size_t,
    ) as *mut flecs_script_input_waiter_t)
        .offset(0 as ::core::ffi::c_int as isize) = flecs_script_input_waiter_t {
        future: future,
        target: target,
        kind: kind,
    };
}
unsafe extern "C" fn flecs_script_input_cancel(
    mut ctx: *const ecs_function_ctx_t,
    mut future: *mut ecs_script_future_t,
) {
    let mut state: *mut EcsScriptInputState = flecs_script_input_state((*ctx).world);
    if state.is_null() {
        return;
    }
    let mut waiters: *mut flecs_script_input_waiter_t = ecs_vec_first(
        &raw mut (*state).waiters,
    ) as *mut flecs_script_input_waiter_t;
    let mut i: int32_t = 0 as int32_t;
    while i < ecs_vec_count(&raw mut (*state).waiters) {
        if (*waiters.offset(i as isize)).future == future {
            ecs_script_future_release(future);
            ecs_vec_remove_ordered(
                &raw mut (*state).waiters,
                ::core::mem::size_of::<flecs_script_input_waiter_t>() as ecs_size_t,
                i,
            );
            return;
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_input_deliver_one(
    mut state: *mut EcsScriptInputState,
    mut kind: flecs_script_input_kind_t,
    mut target: ecs_entity_t,
    mut type_0: ecs_entity_t,
    mut value: *mut ::core::ffi::c_void,
) -> int32_t {
    let mut resolved: int32_t = 0 as int32_t;
    let mut i: int32_t = 0 as int32_t;
    while i < ecs_vec_count(&raw mut (*state).waiters) {
        let mut w: *mut flecs_script_input_waiter_t = ecs_vec_get(
            &raw mut (*state).waiters,
            ::core::mem::size_of::<flecs_script_input_waiter_t>() as ecs_size_t,
            i,
        ) as *mut flecs_script_input_waiter_t;
        if (*w).kind as ::core::ffi::c_uint != kind as ::core::ffi::c_uint
            || (*w).target != target
        {
            i += 1;
        } else {
            let mut future: *mut ecs_script_future_t = (*w).future;
            ecs_vec_remove_ordered(
                &raw mut (*state).waiters,
                ::core::mem::size_of::<flecs_script_input_waiter_t>() as ecs_size_t,
                i,
            );
            let mut fresh2: ecs_value_t = ecs_value_t {
                type_0: type_0,
                ptr: value,
            };
            ecs_script_future_resolve(future, &raw mut fresh2);
            ecs_script_future_release(future);
            resolved += 1;
        }
    }
    (*state).resolved += resolved;
    (*state).resolved_total += resolved;
    return resolved;
}
unsafe extern "C" fn flecs_script_input_progress(
    mut world: *mut ecs_world_t,
) -> *mut EcsScriptInputState {
    let mut state: *mut EcsScriptInputState = flecs_script_input_state(world);
    if (*flecs_script_runtime_get(world)).async_progressing {
        return state;
    }
    let mut i: int32_t = 0 as int32_t;
    while !state.is_null() && (*state).resolved != 0
        && i < FLECS_SCRIPT_INPUT_PROGRESS_MAX as int32_t
    {
        (*state).resolved = 0 as ::core::ffi::c_int as int32_t;
        ecs_script_tasks_progress(world);
        state = flecs_script_input_state(world);
        i += 1;
    }
    return state;
}
unsafe extern "C" fn flecs_script_input_bubble(
    mut world: *mut ecs_world_t,
    mut kind: flecs_script_input_kind_t,
    mut target: ecs_entity_t,
    mut type_0: ecs_entity_t,
    mut value: *mut ::core::ffi::c_void,
    mut id: uint64_t,
    mut activate: *mut EcsScriptActivateEvent,
    mut stopped_out: *mut bool,
) -> *mut EcsScriptInputState {
    let mut state: *mut EcsScriptInputState = flecs_script_input_state(world);
    let mut current: uint64_t = (*state).current;
    let mut stopped: bool = (*state).stopped;
    (*state).current = id;
    (*state).stopped = false_0 != 0;
    let mut cur: ecs_entity_t = target;
    while cur != 0 && ecs_is_alive(world, cur) as ::core::ffi::c_int != 0
        && !(*state).stopped
    {
        let mut parent: ecs_entity_t = ecs_get_target(
            world,
            cur,
            EcsChildOf,
            0 as int32_t,
        );
        let mut resolved: int32_t = flecs_script_input_deliver_one(
            state,
            kind,
            cur,
            type_0,
            value,
        );
        if !activate.is_null() {
            resolved
                += flecs_script_input_deliver_one(
                    state,
                    FlecsScriptInputActivate,
                    cur,
                    FLECS_IDEcsScriptActivateEventID_,
                    activate as *mut ::core::ffi::c_void,
                );
        }
        if resolved != 0 {
            state = flecs_script_input_progress(world);
        }
        cur = parent;
    }
    if !stopped_out.is_null() {
        *stopped_out = (*state).stopped;
    }
    (*state).current = current;
    (*state).stopped = stopped;
    return state;
}
unsafe extern "C" fn flecs_script_input_get_focus(
    mut world: *mut ecs_world_t,
    mut state: *mut EcsScriptInputState,
) -> ecs_entity_t {
    if (*state).focus != 0 && !ecs_is_alive(world, (*state).focus) {
        (*state).focus = 0 as ecs_entity_t;
    }
    return (*state).focus;
}
unsafe extern "C" fn flecs_script_input_set_focus(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut source: ecs_script_focus_source_t,
) -> ecs_entity_t {
    let mut state: *mut EcsScriptInputState = flecs_script_input_state(world);
    let mut from: ecs_entity_t = flecs_script_input_get_focus(world, state);
    if entity == from {
        return from;
    }
    if (*state).hooks.to_focus.is_some() {
        entity = (*state)
            .hooks
            .to_focus
            .expect(
                "non-null function pointer",
            )(world, entity, from, source, (*state).hooks.ctx);
        state = flecs_script_input_state(world);
        from = flecs_script_input_get_focus(world, state);
        if entity == from {
            return from;
        }
    }
    (*state).focus = entity;
    let mut type_0: ecs_entity_t = FLECS_IDEcsScriptFocusEventID_;
    if from != 0 {
        (*state).last_id = (*state).last_id.wrapping_add(1);
        let mut blur: EcsScriptFocusEvent = EcsScriptFocusEvent {
            target: from,
            related: entity,
            id: (*state).last_id,
        };
        state = flecs_script_input_bubble(
            world,
            FlecsScriptInputBlur,
            from,
            type_0,
            &raw mut blur as *mut ::core::ffi::c_void,
            blur.id,
            ::core::ptr::null_mut::<EcsScriptActivateEvent>(),
            ::core::ptr::null_mut::<bool>(),
        );
    }
    if entity != 0 {
        (*state).last_id = (*state).last_id.wrapping_add(1);
        let mut focus: EcsScriptFocusEvent = EcsScriptFocusEvent {
            target: entity,
            related: from,
            id: (*state).last_id,
        };
        flecs_script_input_bubble(
            world,
            FlecsScriptInputFocus,
            entity,
            type_0,
            &raw mut focus as *mut ::core::ffi::c_void,
            focus.id,
            ::core::ptr::null_mut::<EcsScriptActivateEvent>(),
            ::core::ptr::null_mut::<bool>(),
        );
    }
    return entity;
}
unsafe extern "C" fn flecs_script_input_is_ancestor_or_self(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut target: ecs_entity_t,
) -> bool {
    while target != 0 && ecs_is_alive(world, target) as ::core::ffi::c_int != 0 {
        if target == e {
            return true_0 != 0;
        }
        target = ecs_get_target(world, target, EcsChildOf, 0 as int32_t);
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_input_to_local(
    mut world: *mut ecs_world_t,
    mut state: *const EcsScriptInputState,
    mut entity: ecs_entity_t,
    mut e: *mut EcsScriptMouseEvent,
) {
    (*e).local_x = (*e).screen_x;
    (*e).local_y = (*e).screen_y;
    if (*state).hooks.to_local.is_some() {
        (*state)
            .hooks
            .to_local
            .expect(
                "non-null function pointer",
            )(
            world,
            entity,
            (*e).screen_x,
            (*e).screen_y,
            &raw mut (*e).local_x,
            &raw mut (*e).local_y,
            (*state).hooks.ctx,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_input_to_screen(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut local_x: ::core::ffi::c_float,
    mut local_y: ::core::ffi::c_float,
    mut screen_x: *mut ::core::ffi::c_float,
    mut screen_y: *mut ::core::ffi::c_float,
) {
    *screen_x = local_x;
    *screen_y = local_y;
    let mut state: *mut EcsScriptInputState = flecs_script_input_state(world);
    if !state.is_null() && (*state).hooks.to_screen.is_some() {
        (*state)
            .hooks
            .to_screen
            .expect(
                "non-null function pointer",
            )(world, entity, local_x, local_y, screen_x, screen_y, (*state).hooks.ctx);
    }
}
unsafe extern "C" fn flecs_script_input_result(
    mut world: *mut ecs_world_t,
    mut prev_resolved: int32_t,
    mut stopped: bool,
) -> ecs_script_event_result_t {
    let mut state: *mut EcsScriptInputState = flecs_script_input_state(world);
    let mut result: ecs_script_event_result_t = ecs_script_event_result_t {
        resolved: (*state).resolved_total,
        stopped: stopped,
    };
    (*state).resolved_total += prev_resolved;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_mouse_event(
    mut world: *mut ecs_world_t,
    mut evt: *const EcsScriptMouseEvent,
) -> ecs_script_event_result_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            346 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                346 as ::core::ffi::c_uint,
                b"ecs_script_event_result_t ecs_script_mouse_event(ecs_world_t *, const EcsScriptMouseEvent *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if evt.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"evt != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            347 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !evt.is_null() {} else {
            __assert_fail(
                b"evt != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                347 as ::core::ffi::c_uint,
                b"ecs_script_event_result_t ecs_script_mouse_event(ecs_world_t *, const EcsScriptMouseEvent *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void) as uintptr_t
        as *mut ecs_world_t;
    let mut state: *mut EcsScriptInputState = flecs_script_input_state(world);
    if state.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            351 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !state.is_null() {} else {
            __assert_fail(
                b"state != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                351 as ::core::ffi::c_uint,
                b"ecs_script_event_result_t ecs_script_mouse_event(ecs_world_t *, const EcsScriptMouseEvent *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut prev_resolved: int32_t = (*state).resolved_total;
    (*state).resolved_total = 0 as ::core::ffi::c_int as int32_t;
    let mut e: EcsScriptMouseEvent = *evt;
    (*state).last_id = (*state).last_id.wrapping_add(1);
    e.id = (*state).last_id;
    let mut type_0: ecs_entity_t = FLECS_IDEcsScriptMouseEventID_;
    let mut fresh0: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
    if memcmp(
        &raw mut e.delta_x as *const ::core::ffi::c_void,
        &raw mut fresh0 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_float>(),
    ) == 0 as ::core::ffi::c_int
        && {
            let mut fresh1: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
            memcmp(
                &raw mut e.delta_y as *const ::core::ffi::c_void,
                &raw mut fresh1 as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_float>(),
            ) == 0 as ::core::ffi::c_int
        }
    {
        e.delta_x = e.local_x - (*state).last.local_x;
        e.delta_y = e.local_y - (*state).last.local_y;
    }
    (*state).pressed_mask = e.buttons & !(*state).last.buttons;
    (*state).released_mask = (*state).last.buttons & !e.buttons;
    (*state).prev_hover = (*state).hover;
    (*state).hover = e.target;
    if (*state).last.buttons == 0 {
        (*state).pressed = 0 as ecs_entity_t;
    }
    if (*state).pressed_mask != 0 {
        (*state).pressed = e.target;
    }
    (*state).last = e;
    let mut leave: EcsScriptMouseEvent = e;
    leave.id = 0 as uint64_t;
    let mut prev: ecs_entity_t = (*state).prev_hover;
    while prev != 0 && ecs_is_alive(world, prev) as ::core::ffi::c_int != 0 {
        if !flecs_script_input_is_ancestor_or_self(world, prev, e.target) {
            flecs_script_input_deliver_one(
                state,
                FlecsScriptInputLeave,
                prev,
                type_0,
                &raw mut leave as *mut ::core::ffi::c_void,
            );
        }
        prev = ecs_get_target(world, prev, EcsChildOf, 0 as int32_t);
    }
    if (*state).pressed_mask != 0 {
        flecs_script_input_set_focus(world, e.target, EcsScriptFocusPress);
        state = flecs_script_input_state(world);
    }
    let mut pressed_mask: uint32_t = (*state).pressed_mask;
    let mut released_mask: uint32_t = (*state).released_mask;
    let mut pressed: ecs_entity_t = (*state).pressed;
    let mut prev_hover: ecs_entity_t = (*state).prev_hover;
    let mut click: bool = released_mask != 0 && e.target == pressed;
    let mut current: uint64_t = (*state).current;
    let mut stopped: bool = (*state).stopped;
    (*state).current = e.id;
    (*state).stopped = false_0 != 0;
    let mut cur: ecs_entity_t = e.target;
    while cur != 0 && ecs_is_alive(world, cur) as ::core::ffi::c_int != 0 {
        let mut entered: bool = !flecs_script_input_is_ancestor_or_self(
            world,
            cur,
            prev_hover,
        );
        if (*state).stopped as ::core::ffi::c_int != 0 && !entered {
            break;
        }
        let mut parent: ecs_entity_t = ecs_get_target(
            world,
            cur,
            EcsChildOf,
            0 as int32_t,
        );
        let mut level: EcsScriptMouseEvent = e;
        if cur != e.target {
            flecs_script_input_to_local(world, state, cur, &raw mut level);
        }
        let mut enter: EcsScriptMouseEvent = level;
        enter.id = 0 as uint64_t;
        let mut bubble: bool = !(*state).stopped;
        let mut captured: bool = flecs_script_input_is_ancestor_or_self(
            world,
            cur,
            pressed,
        );
        let mut released: bool = released_mask != 0
            && captured as ::core::ffi::c_int != 0;
        let mut deliver: [bool; 6] = [
            bubble as ::core::ffi::c_int != 0 && pressed_mask != 0 as uint32_t,
            bubble as ::core::ffi::c_int != 0
                && (pressed_mask != 0
                    || e.buttons != 0 && released_mask == 0
                        && captured as ::core::ffi::c_int != 0),
            bubble as ::core::ffi::c_int != 0 && released as ::core::ffi::c_int != 0,
            bubble as ::core::ffi::c_int != 0 && released as ::core::ffi::c_int != 0
                && click as ::core::ffi::c_int != 0,
            bubble as ::core::ffi::c_int != 0 && e.buttons == 0 && released_mask == 0,
            entered,
        ];
        let mut k: int32_t = FlecsScriptInputPress as ::core::ffi::c_int as int32_t;
        while k <= FlecsScriptInputEnter as ::core::ffi::c_int as int32_t {
            if deliver[k as usize] {
                flecs_script_input_deliver_one(
                    state,
                    k as flecs_script_input_kind_t,
                    cur,
                    type_0,
                    (if k == FlecsScriptInputEnter as ::core::ffi::c_int as int32_t {
                        &raw mut enter
                    } else {
                        &raw mut level
                    }) as *mut ::core::ffi::c_void,
                );
            }
            k += 1;
        }
        if bubble as ::core::ffi::c_int != 0 && released as ::core::ffi::c_int != 0
            && click as ::core::ffi::c_int != 0
        {
            let mut activate: EcsScriptActivateEvent = EcsScriptActivateEvent {
                target: e.target,
                keyboard: false,
                local_x: level.local_x,
                local_y: level.local_y,
                ctrl: e.ctrl,
                shift: e.shift,
                alt: e.alt,
                meta: e.meta,
                id: e.id,
            };
            flecs_script_input_deliver_one(
                state,
                FlecsScriptInputActivate,
                cur,
                FLECS_IDEcsScriptActivateEventID_,
                &raw mut activate as *mut ::core::ffi::c_void,
            );
        }
        state = flecs_script_input_progress(world);
        cur = parent;
    }
    state = flecs_script_input_progress(world);
    let mut result_stopped: bool = (*state).stopped;
    (*state).current = current;
    (*state).stopped = stopped;
    return flecs_script_input_result(world, prev_resolved, result_stopped);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_keyboard_event(
    mut world: *mut ecs_world_t,
    mut evt: *const EcsScriptKeyboardEvent,
) -> ecs_script_event_result_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            473 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                473 as ::core::ffi::c_uint,
                b"ecs_script_event_result_t ecs_script_keyboard_event(ecs_world_t *, const EcsScriptKeyboardEvent *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if evt.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"evt != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            474 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !evt.is_null() {} else {
            __assert_fail(
                b"evt != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                474 as ::core::ffi::c_uint,
                b"ecs_script_event_result_t ecs_script_keyboard_event(ecs_world_t *, const EcsScriptKeyboardEvent *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void) as uintptr_t
        as *mut ecs_world_t;
    let mut state: *mut EcsScriptInputState = flecs_script_input_state(world);
    if state.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            478 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !state.is_null() {} else {
            __assert_fail(
                b"state != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                478 as ::core::ffi::c_uint,
                b"ecs_script_event_result_t ecs_script_keyboard_event(ecs_world_t *, const EcsScriptKeyboardEvent *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut prev_resolved: int32_t = (*state).resolved_total;
    (*state).resolved_total = 0 as ::core::ffi::c_int as int32_t;
    let mut e: EcsScriptKeyboardEvent = *evt;
    (*state).last_id = (*state).last_id.wrapping_add(1);
    e.id = (*state).last_id;
    let mut kind: flecs_script_input_kind_t = (if e.down as ::core::ffi::c_int != 0 {
        FlecsScriptInputKeyDown as ::core::ffi::c_int
    } else {
        FlecsScriptInputKeyUp as ::core::ffi::c_int
    }) as flecs_script_input_kind_t;
    let mut focus: ecs_entity_t = flecs_script_input_get_focus(world, state);
    let mut activate: bool = false_0 != 0;
    if !e.key.is_null()
        && (strcmp(e.key, b" \0" as *const u8 as *const ::core::ffi::c_char) == 0
            || strcmp(e.key, b"Space\0" as *const u8 as *const ::core::ffi::c_char) == 0)
    {
        if !e.down {
            activate = (*state).space == focus;
            (*state).space = 0 as ecs_entity_t;
        } else if !e.repeat {
            (*state).space = focus;
        }
    } else if !e.key.is_null()
        && strcmp(e.key, b"Enter\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        activate = e.down as ::core::ffi::c_int != 0 && !e.repeat;
    }
    let mut act: EcsScriptActivateEvent = EcsScriptActivateEvent {
        target: focus,
        keyboard: true_0 != 0,
        local_x: 0.,
        local_y: 0.,
        ctrl: e.ctrl,
        shift: e.shift,
        alt: e.alt,
        meta: e.meta,
        id: e.id,
    };
    let mut result_stopped: bool = false_0 != 0;
    flecs_script_input_bubble(
        world,
        kind,
        focus,
        FLECS_IDEcsScriptKeyboardEventID_,
        &raw mut e as *mut ::core::ffi::c_void,
        e.id,
        if activate as ::core::ffi::c_int != 0 && focus != 0 {
            &raw mut act
        } else {
            ::core::ptr::null_mut::<EcsScriptActivateEvent>()
        },
        &raw mut result_stopped,
    );
    return flecs_script_input_result(world, prev_resolved, result_stopped);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_set_event_hooks(
    mut world: *mut ecs_world_t,
    mut hooks: *const ecs_script_event_hooks_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            522 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                522 as ::core::ffi::c_uint,
                b"void ecs_script_set_event_hooks(ecs_world_t *, const ecs_script_event_hooks_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void) as uintptr_t
        as *mut ecs_world_t;
    let mut state: *mut EcsScriptInputState = flecs_script_input_state(world);
    if state.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            526 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !state.is_null() {} else {
            __assert_fail(
                b"state != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                526 as ::core::ffi::c_uint,
                b"void ecs_script_set_event_hooks(ecs_world_t *, const ecs_script_event_hooks_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !hooks.is_null() {
        (*state).hooks = *hooks;
    } else {
        memset(
            &raw mut (*state).hooks as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<ecs_script_event_hooks_t>() as ecs_size_t as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_set_focus(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            540 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                540 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_set_focus(ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void) as uintptr_t
        as *mut ecs_world_t;
    if !(entity == 0 || ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"!entity || ecs_is_alive(world, entity)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            543 as int32_t,
            b"cannot focus an entity that is not alive\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity == 0 || ecs_is_alive(world, entity) as ::core::ffi::c_int != 0
        {} else {
            __assert_fail(
                b"!entity || ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                543 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_set_focus(ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_script_input_state(world).is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"flecs_script_input_state(world) != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            545 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !flecs_script_input_state(world).is_null() {} else {
            __assert_fail(
                b"flecs_script_input_state(world) != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                545 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_set_focus(ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    entity = flecs_script_input_set_focus(world, entity, EcsScriptFocusSet);
    flecs_script_input_progress(world);
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_get_focus(
    mut world: *const ecs_world_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            556 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                556 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_get_focus(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    if !(FLECS_IDEcsScriptInputStateID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"ecs_id(EcsScriptInputState) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            559 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if FLECS_IDEcsScriptInputStateID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptInputStateID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                559 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_get_focus(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut state: *const EcsScriptInputState = ecs_get_id(
        world,
        FLECS_IDEcsScriptInputStateID_,
        FLECS_IDEcsScriptInputStateID_ as ecs_id_t,
    ) as *const EcsScriptInputState;
    if state.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            563 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !state.is_null() {} else {
            __assert_fail(
                b"state != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                563 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_get_focus(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*state).focus != 0
        && ecs_is_alive(world, (*state).focus) as ::core::ffi::c_int != 0
    {
        return (*state).focus;
    }
    return 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_get_mouse_state(
    mut world: *const ecs_world_t,
    mut last_out: *mut EcsScriptMouseEvent,
    mut pressed_out: *mut ecs_entity_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            576 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                576 as ::core::ffi::c_uint,
                b"_Bool ecs_script_get_mouse_state(const ecs_world_t *, EcsScriptMouseEvent *, ecs_entity_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    if !(FLECS_IDEcsScriptInputStateID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"ecs_id(EcsScriptInputState) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            579 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if FLECS_IDEcsScriptInputStateID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptInputStateID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                579 as ::core::ffi::c_uint,
                b"_Bool ecs_script_get_mouse_state(const ecs_world_t *, EcsScriptMouseEvent *, ecs_entity_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut state: *const EcsScriptInputState = ecs_get_id(
        world,
        FLECS_IDEcsScriptInputStateID_,
        FLECS_IDEcsScriptInputStateID_ as ecs_id_t,
    ) as *const EcsScriptInputState;
    if state.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            583 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !state.is_null() {} else {
            __assert_fail(
                b"state != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                583 as ::core::ffi::c_uint,
                b"_Bool ecs_script_get_mouse_state(const ecs_world_t *, EcsScriptMouseEvent *, ecs_entity_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !last_out.is_null() {
        *last_out = (*state).last;
    }
    if !pressed_out.is_null() {
        let mut pressed: ecs_entity_t = if (*state).last.buttons != 0 {
            (*state).pressed
        } else {
            0 as ecs_entity_t
        };
        if pressed != 0 && !ecs_is_alive(world, pressed) {
            pressed = 0 as ecs_entity_t;
        }
        *pressed_out = pressed;
    }
    return (*state).last.id != 0 as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_event_listeners(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut kinds_out: *mut *const ::core::ffi::c_char,
    mut count: int32_t,
) -> int32_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            608 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                608 as ::core::ffi::c_uint,
                b"int32_t ecs_script_event_listeners(const ecs_world_t *, ecs_entity_t, const char **, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(count == 0 || !kinds_out.is_null()) {
        ecs_assert_log_(
            2 as int32_t,
            b"!count || kinds_out != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            609 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if count == 0 || !kinds_out.is_null() {} else {
            __assert_fail(
                b"!count || kinds_out != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                609 as ::core::ffi::c_uint,
                b"int32_t ecs_script_event_listeners(const ecs_world_t *, ecs_entity_t, const char **, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    if !(FLECS_IDEcsScriptInputStateID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"ecs_id(EcsScriptInputState) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            612 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if FLECS_IDEcsScriptInputStateID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptInputStateID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                612 as ::core::ffi::c_uint,
                b"int32_t ecs_script_event_listeners(const ecs_world_t *, ecs_entity_t, const char **, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut state: *const EcsScriptInputState = ecs_get_id(
        world,
        FLECS_IDEcsScriptInputStateID_,
        FLECS_IDEcsScriptInputStateID_ as ecs_id_t,
    ) as *const EcsScriptInputState;
    if state.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            616 as int32_t,
            b"script input module is not imported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !state.is_null() {} else {
            __assert_fail(
                b"state != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                616 as ::core::ffi::c_uint,
                b"int32_t ecs_script_event_listeners(const ecs_world_t *, ecs_entity_t, const char **, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut found: [bool; 12] = [
        0 as ::core::ffi::c_int != 0,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
    ];
    let mut waiters: *const flecs_script_input_waiter_t = ecs_vec_first(
        &raw const (*state).waiters,
    ) as *const flecs_script_input_waiter_t;
    let mut i: int32_t = 0;
    let mut waiter_count: int32_t = ecs_vec_count(&raw const (*state).waiters);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < waiter_count {
        if (*waiters.offset(i as isize)).target == entity {
            found[(*waiters.offset(i as isize)).kind as usize] = true_0 != 0;
        }
        i += 1;
    }
    let mut result: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < FlecsScriptInputKindCount as ::core::ffi::c_int as int32_t {
        if found[i as usize] {
            if result < count {
                let ref mut fresh3 = *kinds_out.offset(result as isize);
                *fresh3 = flecs_script_input_names[i as usize];
            }
            result += 1;
        }
        i += 1;
    }
    return result;
}
unsafe extern "C" fn flecs_script_input_focus_call(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut future: *mut ecs_script_future_t,
) {
    let mut world: *mut ecs_world_t = ecs_get_world(
        (*ctx).world as *const ::core::ffi::c_void,
    ) as uintptr_t as *mut ecs_world_t;
    let mut entity: ecs_entity_t = *((*argv.offset(0 as ::core::ffi::c_int as isize)).ptr
        as *mut ecs_entity_t);
    if entity != 0 && !ecs_is_alive(world, entity)
        || flecs_script_input_state(world).is_null()
    {
        ecs_script_future_reject(
            future,
            b"focus expects an alive entity\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_script_future_release(future);
        return;
    }
    entity = flecs_script_input_set_focus(world, entity, EcsScriptFocusScript);
    let mut fresh16: ecs_value_t = ecs_value_t {
        type_0: FLECS_IDecs_entity_tID_,
        ptr: &raw mut entity as *mut ::core::ffi::c_void,
    };
    ecs_script_future_resolve(future, &raw mut fresh16);
    ecs_script_future_release(future);
}
unsafe extern "C" fn flecs_script_input_stop_propagation(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut future: *mut ecs_script_future_t,
) {
    let mut id: uint64_t = *(((*argv.offset(0 as ::core::ffi::c_int as isize)).ptr
        as uintptr_t)
        .wrapping_add((*ctx).ctx as uintptr_t) as *mut ::core::ffi::c_void
        as *const uint64_t);
    let mut state: *mut EcsScriptInputState = flecs_script_input_state((*ctx).world);
    let mut stopped: bool = !state.is_null() && id != 0 && (*state).current == id;
    if stopped {
        (*state).stopped = true_0 != 0;
    }
    let mut fresh17: ecs_value_t = ecs_value_t {
        type_0: FLECS_IDecs_bool_tID_,
        ptr: &raw mut stopped as *mut ::core::ffi::c_void,
    };
    ecs_script_future_resolve(future, &raw mut fresh17);
    ecs_script_future_release(future);
}
#[no_mangle]
pub unsafe extern "C" fn FlecsScriptInputImport(mut world: *mut ecs_world_t) {
    let mut FLECS_IDFlecsScriptInputID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        type_0: ecs_type_info_t {
            size: 0,
            alignment: 0,
            hooks: ecs_type_hooks_t {
                ctor: None,
                dtor: None,
                copy: None,
                move_0: None,
                copy_ctor: None,
                move_ctor: None,
                ctor_move_dtor: None,
                move_dtor: None,
                cmp: None,
                equals: None,
                flags: 0,
                on_add: None,
                on_set: None,
                on_remove: None,
                on_replace: None,
                on_validate: None,
                ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                ctx_free: None,
                binding_ctx_free: None,
                lifecycle_ctx_free: None,
            },
            component: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            refcount: 0,
        },
    };
    desc.entity = FLECS_IDFlecsScriptInputID_;
    FLECS_IDFlecsScriptInputID_ = ecs_module_init(
        world,
        b"FlecsScriptInput\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut desc,
    );
    ecs_set_scope(world, FLECS_IDFlecsScriptInputID_);
    ecs_import_c(
        world,
        Some(FlecsScriptImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsScript\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_set_name_prefix(
        world,
        b"EcsScript\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut desc_0: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        type_0: ecs_type_info_t {
            size: 0,
            alignment: 0,
            hooks: ecs_type_hooks_t {
                ctor: None,
                dtor: None,
                copy: None,
                move_0: None,
                copy_ctor: None,
                move_ctor: None,
                ctor_move_dtor: None,
                move_dtor: None,
                cmp: None,
                equals: None,
                flags: 0,
                on_add: None,
                on_set: None,
                on_remove: None,
                on_replace: None,
                on_validate: None,
                ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                ctx_free: None,
                binding_ctx_free: None,
                lifecycle_ctx_free: None,
            },
            component: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            refcount: 0,
        },
    };
    let mut edesc: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc.id = FLECS_IDEcsScriptMouseEventID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsScriptMouseEvent\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsScriptMouseEvent\0" as *const u8 as *const ::core::ffi::c_char;
    desc_0.entity = ecs_entity_init(world, &raw mut edesc);
    desc_0.type_0.size = ::core::mem::size_of::<EcsScriptMouseEvent>() as ecs_size_t;
    desc_0.type_0.alignment = ::core::mem::align_of::<EcsScriptMouseEvent>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptMouseEventID_ = ecs_component_init(world, &raw mut desc_0);
    if !(FLECS_IDEcsScriptMouseEventID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptMouseEvent) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            693 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptMouseEvent\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if FLECS_IDEcsScriptMouseEventID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptMouseEventID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                693 as ::core::ffi::c_uint,
                b"void FlecsScriptInputImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_1: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        type_0: ecs_type_info_t {
            size: 0,
            alignment: 0,
            hooks: ecs_type_hooks_t {
                ctor: None,
                dtor: None,
                copy: None,
                move_0: None,
                copy_ctor: None,
                move_ctor: None,
                ctor_move_dtor: None,
                move_dtor: None,
                cmp: None,
                equals: None,
                flags: 0,
                on_add: None,
                on_set: None,
                on_remove: None,
                on_replace: None,
                on_validate: None,
                ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                ctx_free: None,
                binding_ctx_free: None,
                lifecycle_ctx_free: None,
            },
            component: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            refcount: 0,
        },
    };
    let mut edesc_0: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_0.id = FLECS_IDEcsScriptKeyboardEventID_;
    edesc_0.use_low_id = true_0 != 0;
    edesc_0.name = b"EcsScriptKeyboardEvent\0" as *const u8
        as *const ::core::ffi::c_char;
    edesc_0.symbol = b"EcsScriptKeyboardEvent\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_1.entity = ecs_entity_init(world, &raw mut edesc_0);
    desc_1.type_0.size = ::core::mem::size_of::<EcsScriptKeyboardEvent>() as ecs_size_t;
    desc_1.type_0.alignment = ::core::mem::align_of::<EcsScriptKeyboardEvent>()
        as int64_t as ecs_size_t;
    FLECS_IDEcsScriptKeyboardEventID_ = ecs_component_init(world, &raw mut desc_1);
    if !(FLECS_IDEcsScriptKeyboardEventID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptKeyboardEvent) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            694 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptKeyboardEvent\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if FLECS_IDEcsScriptKeyboardEventID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptKeyboardEventID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                694 as ::core::ffi::c_uint,
                b"void FlecsScriptInputImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_2: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        type_0: ecs_type_info_t {
            size: 0,
            alignment: 0,
            hooks: ecs_type_hooks_t {
                ctor: None,
                dtor: None,
                copy: None,
                move_0: None,
                copy_ctor: None,
                move_ctor: None,
                ctor_move_dtor: None,
                move_dtor: None,
                cmp: None,
                equals: None,
                flags: 0,
                on_add: None,
                on_set: None,
                on_remove: None,
                on_replace: None,
                on_validate: None,
                ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                ctx_free: None,
                binding_ctx_free: None,
                lifecycle_ctx_free: None,
            },
            component: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            refcount: 0,
        },
    };
    let mut edesc_1: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_1.id = FLECS_IDEcsScriptFocusEventID_;
    edesc_1.use_low_id = true_0 != 0;
    edesc_1.name = b"EcsScriptFocusEvent\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_1.symbol = b"EcsScriptFocusEvent\0" as *const u8 as *const ::core::ffi::c_char;
    desc_2.entity = ecs_entity_init(world, &raw mut edesc_1);
    desc_2.type_0.size = ::core::mem::size_of::<EcsScriptFocusEvent>() as ecs_size_t;
    desc_2.type_0.alignment = ::core::mem::align_of::<EcsScriptFocusEvent>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptFocusEventID_ = ecs_component_init(world, &raw mut desc_2);
    if !(FLECS_IDEcsScriptFocusEventID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptFocusEvent) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            695 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptFocusEvent\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if FLECS_IDEcsScriptFocusEventID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptFocusEventID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                695 as ::core::ffi::c_uint,
                b"void FlecsScriptInputImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_3: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        type_0: ecs_type_info_t {
            size: 0,
            alignment: 0,
            hooks: ecs_type_hooks_t {
                ctor: None,
                dtor: None,
                copy: None,
                move_0: None,
                copy_ctor: None,
                move_ctor: None,
                ctor_move_dtor: None,
                move_dtor: None,
                cmp: None,
                equals: None,
                flags: 0,
                on_add: None,
                on_set: None,
                on_remove: None,
                on_replace: None,
                on_validate: None,
                ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                ctx_free: None,
                binding_ctx_free: None,
                lifecycle_ctx_free: None,
            },
            component: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            refcount: 0,
        },
    };
    let mut edesc_2: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_2.id = FLECS_IDEcsScriptActivateEventID_;
    edesc_2.use_low_id = true_0 != 0;
    edesc_2.name = b"EcsScriptActivateEvent\0" as *const u8
        as *const ::core::ffi::c_char;
    edesc_2.symbol = b"EcsScriptActivateEvent\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_3.entity = ecs_entity_init(world, &raw mut edesc_2);
    desc_3.type_0.size = ::core::mem::size_of::<EcsScriptActivateEvent>() as ecs_size_t;
    desc_3.type_0.alignment = ::core::mem::align_of::<EcsScriptActivateEvent>()
        as int64_t as ecs_size_t;
    FLECS_IDEcsScriptActivateEventID_ = ecs_component_init(world, &raw mut desc_3);
    if !(FLECS_IDEcsScriptActivateEventID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptActivateEvent) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            696 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptActivateEvent\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if FLECS_IDEcsScriptActivateEventID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptActivateEventID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                696 as ::core::ffi::c_uint,
                b"void FlecsScriptInputImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_4: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        type_0: ecs_type_info_t {
            size: 0,
            alignment: 0,
            hooks: ecs_type_hooks_t {
                ctor: None,
                dtor: None,
                copy: None,
                move_0: None,
                copy_ctor: None,
                move_ctor: None,
                ctor_move_dtor: None,
                move_dtor: None,
                cmp: None,
                equals: None,
                flags: 0,
                on_add: None,
                on_set: None,
                on_remove: None,
                on_replace: None,
                on_validate: None,
                ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                ctx_free: None,
                binding_ctx_free: None,
                lifecycle_ctx_free: None,
            },
            component: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            refcount: 0,
        },
    };
    let mut edesc_3: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_3.id = FLECS_IDEcsScriptInputStateID_;
    edesc_3.use_low_id = true_0 != 0;
    edesc_3.name = b"EcsScriptInputState\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_3.symbol = b"EcsScriptInputState\0" as *const u8 as *const ::core::ffi::c_char;
    desc_4.entity = ecs_entity_init(world, &raw mut edesc_3);
    desc_4.type_0.size = ::core::mem::size_of::<EcsScriptInputState>() as ecs_size_t;
    desc_4.type_0.alignment = ::core::mem::align_of::<EcsScriptInputState>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptInputStateID_ = ecs_component_init(world, &raw mut desc_4);
    if !(FLECS_IDEcsScriptInputStateID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptInputState) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            697 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptInputState\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if FLECS_IDEcsScriptInputStateID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptInputStateID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                697 as ::core::ffi::c_uint,
                b"void FlecsScriptInputImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh4: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            EcsScriptInputState_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScriptInputState_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: None,
        copy_ctor: None,
        move_ctor: None,
        ctor_move_dtor: None,
        move_dtor: None,
        cmp: None,
        equals: None,
        flags: ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as ecs_flags32_t
            | ((1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int) as ecs_flags32_t,
        on_add: None,
        on_set: None,
        on_remove: None,
        on_replace: None,
        on_validate: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        binding_ctx_free: None,
        lifecycle_ctx_free: None,
    };
    ecs_set_hooks_id(world, FLECS_IDEcsScriptInputStateID_, &raw mut fresh4);
    let mut fresh5: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsScriptMouseEventID_,
        members: [
            ecs_member_t {
                name: b"target\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entity_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"screen_x\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"screen_y\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"local_x\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"local_y\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"delta_x\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"delta_y\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"button\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"buttons\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_u32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"ctrl\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"shift\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"alt\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"id\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_u64_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
        ],
        create_member_entities: false,
    };
    ecs_struct_init(world, &raw mut fresh5);
    let mut fresh6: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsScriptKeyboardEventID_,
        members: [
            ecs_member_t {
                name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_string_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"down\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"repeat\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"ctrl\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"shift\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"alt\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"id\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_u64_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
        ],
        create_member_entities: false,
    };
    ecs_struct_init(world, &raw mut fresh6);
    let mut fresh7: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsScriptFocusEventID_,
        members: [
            ecs_member_t {
                name: b"target\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entity_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"related\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entity_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"id\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_u64_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
        ],
        create_member_entities: false,
    };
    ecs_struct_init(world, &raw mut fresh7);
    let mut fresh8: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsScriptActivateEventID_,
        members: [
            ecs_member_t {
                name: b"target\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entity_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"keyboard\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"local_x\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"local_y\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f32_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"ctrl\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"shift\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"alt\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_bool_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"id\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_u64_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
        ],
        create_member_entities: false,
    };
    ecs_struct_init(world, &raw mut fresh8);
    let mut script: ecs_entity_t = ecs_lookup(
        world,
        b"flecs.script\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut fresh9: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: script,
        name: b"on\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut on: ecs_entity_t = ecs_entity_init(world, &raw mut fresh9);
    let mut i: int32_t = 0 as int32_t;
    while i < FlecsScriptInputKindCount as ::core::ffi::c_int as int32_t {
        let mut return_type: ecs_entity_t = FLECS_IDEcsScriptMouseEventID_;
        if i == FlecsScriptInputActivate as ::core::ffi::c_int as int32_t {
            return_type = FLECS_IDEcsScriptActivateEventID_;
        } else if i >= FlecsScriptInputFocus as ::core::ffi::c_int as int32_t {
            return_type = FLECS_IDEcsScriptFocusEventID_;
        } else if i >= FlecsScriptInputKeyDown as ::core::ffi::c_int as int32_t {
            return_type = FLECS_IDEcsScriptKeyboardEventID_;
        }
        let mut fresh10: ecs_async_function_desc_t = ecs_async_function_desc_t {
            name: *(&raw mut flecs_script_input_names as *mut *const ::core::ffi::c_char)
                .offset(i as isize),
            parent: on,
            params: [
                ecs_script_parameter_t {
                    name: b"target\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: FLECS_IDecs_entity_tID_,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
            ],
            return_type: return_type,
            callback: Some(
                flecs_script_input_wait
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_script_future_t,
                    ) -> (),
            ),
            cancel: Some(
                flecs_script_input_cancel
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        *mut ecs_script_future_t,
                    ) -> (),
            ),
            ctx: i as uintptr_t as *mut ::core::ffi::c_void,
        };
        ecs_async_function_init(world, &raw mut fresh10);
        i += 1;
    }
    let mut fresh11: ecs_async_function_desc_t = ecs_async_function_desc_t {
        name: b"stop_propagation\0" as *const u8 as *const ::core::ffi::c_char,
        parent: FLECS_IDEcsScriptMouseEventID_,
        params: [ecs_script_parameter_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: 0,
            optional: false,
            brief: ::core::ptr::null::<::core::ffi::c_char>(),
        }; 16],
        return_type: FLECS_IDecs_bool_tID_,
        callback: Some(
            flecs_script_input_stop_propagation
                as unsafe extern "C" fn(
                    *const ecs_function_ctx_t,
                    int32_t,
                    *const ecs_value_t,
                    *mut ecs_script_future_t,
                ) -> (),
        ),
        cancel: None,
        ctx: 48 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
    };
    ecs_async_method_init(world, &raw mut fresh11);
    let mut fresh12: ecs_async_function_desc_t = ecs_async_function_desc_t {
        name: b"stop_propagation\0" as *const u8 as *const ::core::ffi::c_char,
        parent: FLECS_IDEcsScriptKeyboardEventID_,
        params: [ecs_script_parameter_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: 0,
            optional: false,
            brief: ::core::ptr::null::<::core::ffi::c_char>(),
        }; 16],
        return_type: FLECS_IDecs_bool_tID_,
        callback: Some(
            flecs_script_input_stop_propagation
                as unsafe extern "C" fn(
                    *const ecs_function_ctx_t,
                    int32_t,
                    *const ecs_value_t,
                    *mut ecs_script_future_t,
                ) -> (),
        ),
        cancel: None,
        ctx: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
    };
    ecs_async_method_init(world, &raw mut fresh12);
    let mut fresh13: ecs_async_function_desc_t = ecs_async_function_desc_t {
        name: b"stop_propagation\0" as *const u8 as *const ::core::ffi::c_char,
        parent: FLECS_IDEcsScriptFocusEventID_,
        params: [ecs_script_parameter_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: 0,
            optional: false,
            brief: ::core::ptr::null::<::core::ffi::c_char>(),
        }; 16],
        return_type: FLECS_IDecs_bool_tID_,
        callback: Some(
            flecs_script_input_stop_propagation
                as unsafe extern "C" fn(
                    *const ecs_function_ctx_t,
                    int32_t,
                    *const ecs_value_t,
                    *mut ecs_script_future_t,
                ) -> (),
        ),
        cancel: None,
        ctx: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
    };
    ecs_async_method_init(world, &raw mut fresh13);
    let mut fresh14: ecs_async_function_desc_t = ecs_async_function_desc_t {
        name: b"stop_propagation\0" as *const u8 as *const ::core::ffi::c_char,
        parent: FLECS_IDEcsScriptActivateEventID_,
        params: [ecs_script_parameter_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: 0,
            optional: false,
            brief: ::core::ptr::null::<::core::ffi::c_char>(),
        }; 16],
        return_type: FLECS_IDecs_bool_tID_,
        callback: Some(
            flecs_script_input_stop_propagation
                as unsafe extern "C" fn(
                    *const ecs_function_ctx_t,
                    int32_t,
                    *const ecs_value_t,
                    *mut ecs_script_future_t,
                ) -> (),
        ),
        cancel: None,
        ctx: 24 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
    };
    ecs_async_method_init(world, &raw mut fresh14);
    let mut fresh15: ecs_async_function_desc_t = ecs_async_function_desc_t {
        name: b"focus\0" as *const u8 as *const ::core::ffi::c_char,
        parent: script,
        params: [
            ecs_script_parameter_t {
                name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entity_tID_,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
            ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            },
        ],
        return_type: FLECS_IDecs_entity_tID_,
        callback: Some(
            flecs_script_input_focus_call
                as unsafe extern "C" fn(
                    *const ecs_function_ctx_t,
                    int32_t,
                    *const ecs_value_t,
                    *mut ecs_script_future_t,
                ) -> (),
        ),
        cancel: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ecs_async_function_init(world, &raw mut fresh15);
    ecs_add_id(
        world,
        FLECS_IDEcsScriptInputStateID_,
        FLECS_IDEcsScriptInputStateID_ as ecs_id_t,
    );
}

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
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_default_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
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
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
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
    fn ecs_get_parent(world: *const ecs_world_t, entity: ecs_entity_t) -> ecs_entity_t;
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
    fn ecs_set_name_prefix(
        world: *mut ecs_world_t,
        prefix: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn ecs_component_init(
        world: *mut ecs_world_t,
        desc: *const ecs_component_desc_t,
    ) -> ecs_entity_t;
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn ecs_set_hooks_id(
        world: *mut ecs_world_t,
        component: ecs_entity_t,
        hooks: *const ecs_type_hooks_t,
    );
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
    static mut FLECS_IDEcsScriptFunctionID_: ecs_entity_t;
    static mut FLECS_IDEcsScriptMethodID_: ecs_entity_t;
    static mut EcsScriptVectorType: ecs_entity_t;
    static FLECS_IDEcsTypeID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    static FLECS_IDecs_value_tID_: ecs_entity_t;
    fn ecs_meta_cursor(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ecs_meta_cursor_t;
    fn ecs_meta_set_value(
        cursor: *mut ecs_meta_cursor_t,
        value: *const ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_init(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_copy(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_value_new(world: *const ecs_world_t, type_0: ecs_entity_t) -> ecs_value_t;
    fn ecs_value_fini(world: *const ecs_world_t, v: *mut ecs_value_t);
    fn ecs_struct_init(
        world: *mut ecs_world_t,
        desc: *const ecs_struct_desc_t,
    ) -> ecs_entity_t;
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_script_runtime_get(world: *mut ecs_world_t) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_error_reset(r: *mut ecs_script_runtime_t);
    fn flecs_script_future_launch(
        world: *mut ecs_world_t,
        calldata: *const ecs_function_calldata_t,
        type_0: ecs_entity_t,
        entity: ecs_entity_t,
        argc: int32_t,
        argv: *const ecs_value_t,
    ) -> *mut ecs_script_future_t;
    fn flecs_script_register_builtin_functions(world: *mut ecs_world_t);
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
pub struct ecs_async_function_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub parent: ecs_entity_t,
    pub params: [ecs_script_parameter_t; 16],
    pub return_type: ecs_entity_t,
    pub callback: ecs_async_function_callback_t,
    pub cancel: ecs_async_function_cancel_t,
    pub ctx: *mut ::core::ffi::c_void,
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
pub type EcsScriptFunction = ecs_script_function_t;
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
pub const EcsPrimitiveKindLast: ecs_primitive_kind_t = 18;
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
pub struct EcsScriptConstVar {
    pub value: ecs_value_t,
    pub type_info: *const ecs_type_info_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptMutVar {
    pub value: ecs_value_t,
    pub type_info: *const ecs_type_info_t,
}
pub type EcsScriptMethod = ecs_script_function_t;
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
    pub is: C2RustUnnamed_7,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_mut_var_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub parent: ecs_entity_t,
    pub type_0: ecs_entity_t,
    pub value: *mut ::core::ffi::c_void,
}
pub const EcsMapType: ecs_type_kind_t = 7;
pub type ecs_type_kind_t = ::core::ffi::c_uint;
pub const EcsTypeKindLast: ecs_type_kind_t = 8;
pub const EcsValueType: ecs_type_kind_t = 8;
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
pub struct ecs_struct_desc_t {
    pub entity: ecs_entity_t,
    pub members: [ecs_member_t; 32],
    pub create_member_entities: bool,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FLECS_SCRIPT_FUNCTION_ARGS_MAX: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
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
unsafe extern "C" fn ecs_script_params_free(mut params: *mut ecs_vec_t) {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(params);
    let mut array: *mut ecs_script_parameter_t = ecs_vec_first(params)
        as *mut ecs_script_parameter_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            (*array.offset(i as isize)).name as uintptr_t as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            (*array.offset(i as isize)).brief as uintptr_t as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        params,
        ::core::mem::size_of::<ecs_script_parameter_t>() as ecs_size_t,
    );
    memset(
        params as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_vec_t>() as ecs_size_t as size_t,
    );
}
unsafe extern "C" fn ecs_script_params_copy(
    mut dst: *mut ecs_vec_t,
    mut src: *const ecs_vec_t,
) {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(src);
    if count == 0 {
        memset(
            dst as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<ecs_vec_t>() as ecs_size_t as size_t,
        );
        return;
    }
    let mut src_array: *const ecs_script_parameter_t = ecs_vec_first(src)
        as *const ecs_script_parameter_t;
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        dst,
        ::core::mem::size_of::<ecs_script_parameter_t>() as ecs_size_t,
        count,
        b"vec<ecs_script_parameter_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut p: *mut ecs_script_parameter_t = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            dst,
            ::core::mem::size_of::<ecs_script_parameter_t>() as ecs_size_t,
        ) as *mut ecs_script_parameter_t;
        (*p).type_0 = (*src_array.offset(i as isize)).type_0;
        (*p).name = if !(*src_array.offset(i as isize)).name.is_null() {
            ecs_os_strdup_((*src_array.offset(i as isize)).name)
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        (*p).optional = (*src_array.offset(i as isize)).optional;
        (*p).brief = if !(*src_array.offset(i as isize)).brief.is_null() {
            ecs_os_strdup_((*src_array.offset(i as isize)).brief)
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        i += 1;
    }
}
unsafe extern "C" fn ecs_script_const_var_fini(mut ptr: *mut EcsScriptConstVar) {
    if (*ptr).value.ptr.is_null() {
        return;
    }
    if (*ptr).type_info.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ptr->type_info != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            61 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*ptr).type_info.is_null() {} else {
            __assert_fail(
                b"ptr->type_info != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                61 as ::core::ffi::c_uint,
                b"void ecs_script_const_var_fini(EcsScriptConstVar *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_dtor((*ptr).value.ptr, 1 as int32_t, (*ptr).type_info);
    ecs_os_api.free_.expect("non-null function pointer")((*ptr).value.ptr);
    (*ptr).value.ptr = NULL;
    (*ptr).value.type_0 = 0 as ecs_entity_t;
    (*ptr).type_info = ::core::ptr::null::<ecs_type_info_t>();
}
unsafe extern "C" fn EcsScriptConstVar_copy(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *const ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsScriptConstVar = (_dst_ptr as *mut EcsScriptConstVar)
            .offset(i as isize) as *mut EcsScriptConstVar;
        let mut src: *const EcsScriptConstVar = (_src_ptr as *const EcsScriptConstVar)
            .offset(i as isize) as *const EcsScriptConstVar;
        ecs_script_const_var_fini(dst);
        (*dst).value.type_0 = (*src).value.type_0;
        (*dst).type_info = (*src).type_info;
        if !(*src).value.ptr.is_null() {
            if (*src).type_info.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"src->type_info != NULL\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    76 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !(*src).type_info.is_null() {} else {
                    __assert_fail(
                        b"src->type_info != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        76 as ::core::ffi::c_uint,
                        b"void EcsScriptConstVar_copy(void *, const void *, int32_t, const ecs_type_info_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*dst).value.ptr = ecs_os_api
                .malloc_
                .expect("non-null function pointer")((*(*src).type_info).size);
            flecs_type_info_copy(
                (*dst).value.ptr,
                (*src).value.ptr,
                1 as int32_t,
                (*src).type_info,
            );
        }
        i += 1;
    }
}
unsafe extern "C" fn EcsScriptConstVar_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsScriptConstVar = (_dst_ptr as *mut EcsScriptConstVar)
            .offset(i as isize) as *mut EcsScriptConstVar;
        let mut src: *mut EcsScriptConstVar = (_src_ptr as *mut EcsScriptConstVar)
            .offset(i as isize) as *mut EcsScriptConstVar;
        ecs_script_const_var_fini(dst);
        *dst = *src;
        (*src).value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
        (*src).value.type_0 = 0 as ecs_entity_t;
        (*src).type_info = ::core::ptr::null::<ecs_type_info_t>();
        i += 1;
    }
}
unsafe extern "C" fn EcsScriptConstVar_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsScriptConstVar = (_ptr as *mut EcsScriptConstVar)
            .offset(i as isize) as *mut EcsScriptConstVar;
        ecs_script_const_var_fini(ptr);
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_function_fini(mut ptr: *mut EcsScriptFunction) {
    ecs_script_params_free(&raw mut (*ptr).params);
    if !(*ptr).binding_ctx.is_null() && (*ptr).binding_ctx_free.is_some() {
        (*ptr).binding_ctx_free.expect("non-null function pointer")((*ptr).binding_ctx);
    }
    (*ptr).binding_ctx = NULL;
    (*ptr).binding_ctx_free = None;
}
unsafe extern "C" fn EcsScriptFunction_copy(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *const ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsScriptFunction = (_dst_ptr as *mut EcsScriptFunction)
            .offset(i as isize) as *mut EcsScriptFunction;
        let mut src: *const EcsScriptFunction = (_src_ptr as *const EcsScriptFunction)
            .offset(i as isize) as *const EcsScriptFunction;
        flecs_script_function_fini(dst);
        (*dst).return_type = (*src).return_type;
        (*dst).callback = (*src).callback;
        (*dst).async_callback = (*src).async_callback;
        (*dst).async_cancel = (*src).async_cancel;
        memcpy(
            &raw mut (*dst).vector_callbacks as *mut ecs_vector_function_callback_t
                as *mut ::core::ffi::c_void,
            &raw const (*src).vector_callbacks as *const ecs_vector_function_callback_t
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_vector_function_callback_t>() as ecs_size_t
                as size_t)
                .wrapping_mul(18 as ::core::ffi::c_int as size_t),
        );
        (*dst).ctx = (*src).ctx;
        ecs_script_params_copy(&raw mut (*dst).params, &raw const (*src).params);
        i += 1;
    }
}
unsafe extern "C" fn EcsScriptFunction_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsScriptFunction = (_dst_ptr as *mut EcsScriptFunction)
            .offset(i as isize) as *mut EcsScriptFunction;
        let mut src: *mut EcsScriptFunction = (_src_ptr as *mut EcsScriptFunction)
            .offset(i as isize) as *mut EcsScriptFunction;
        flecs_script_function_fini(dst);
        *dst = *src;
        memset(
            src as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<EcsScriptFunction>() as ecs_size_t as size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn EcsScriptFunction_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsScriptFunction = (_ptr as *mut EcsScriptFunction)
            .offset(i as isize) as *mut EcsScriptFunction;
        flecs_script_function_fini(ptr);
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_var_init(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut parent: ecs_entity_t,
    mut type_0: ecs_entity_t,
    mut value: *const ::core::ffi::c_void,
    mut component: ecs_entity_t,
    mut kind: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    let mut v: *mut EcsScriptConstVar = ::core::ptr::null_mut::<EcsScriptConstVar>();
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            139 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                139 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_var_init(ecs_world_t *, const char *, ecs_entity_t, ecs_entity_t, const void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            139 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                139 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_var_init(ecs_world_t *, const char *, ecs_entity_t, ecs_entity_t, const void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if name.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            140 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !name.is_null() {} else {
            __assert_fail(
                b"name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                140 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_var_init(ecs_world_t *, const char *, ecs_entity_t, ecs_entity_t, const void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            141 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                141 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_var_init(ecs_world_t *, const char *, ecs_entity_t, ecs_entity_t, const void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if value.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            142 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !value.is_null() {} else {
            __assert_fail(
                b"value != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                142 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_var_init(ecs_world_t *, const char *, ecs_entity_t, ecs_entity_t, const void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_lookup_child(world, parent, name) != 0 as ecs_entity_t {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            146 as int32_t,
            b"cannot redeclare %s variable entity '%s' in parent '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            kind,
            name,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    parent,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        return 0 as ecs_entity_t;
    }
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, type_0 as ecs_id_t);
    if ti.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            152 as int32_t,
            b"ecs_%s_var_desc_t::type is not a valid type\0" as *const u8
                as *const ::core::ffi::c_char,
            kind,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                152 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_var_init(ecs_world_t *, const char *, ecs_entity_t, ecs_entity_t, const void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh1: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: parent,
        name: name,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut result: ecs_entity_t = ecs_entity_init(world, &raw mut fresh1);
    if result == 0 {
        return 0 as ecs_entity_t
    } else {
        v = ecs_ensure_id(
            world,
            result,
            component as ecs_id_t,
            ::core::mem::size_of::<EcsScriptConstVar>() as ecs_size_t as size_t,
        ) as *mut EcsScriptConstVar;
        (*v).value.ptr = ecs_os_api
            .malloc_
            .expect("non-null function pointer")((*ti).size);
        (*v).value.type_0 = type_0;
        (*v).type_info = ti;
        ecs_ptr_init(world, type_0, (*v).value.ptr);
        ecs_ptr_copy(world, type_0, (*v).value.ptr, value);
        ecs_modified_id(world, result, component as ecs_id_t);
        return result;
    };
}
unsafe extern "C" fn flecs_script_var_get(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_entity_t,
) -> ecs_value_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            182 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                182 as ::core::ffi::c_uint,
                b"ecs_value_t flecs_script_var_get(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut v: *const EcsScriptConstVar = ecs_get_id(
        world,
        entity,
        component as ecs_id_t,
    ) as *const EcsScriptConstVar;
    if v.is_null() {
        return ecs_value_t {
            type_0: 0 as ecs_entity_t,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        }
    } else {
        return (*v).value
    };
}
unsafe extern "C" fn flecs_script_var_get_w_type(
    mut world: *const ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut type_0: ecs_entity_t,
    mut size: ecs_size_t,
    mut out: *mut ::core::ffi::c_void,
    mut component: ecs_entity_t,
    mut kind: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    let mut ti: *const ecs_type_info_t = ::core::ptr::null::<ecs_type_info_t>();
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
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            202 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                202 as ::core::ffi::c_uint,
                b"void *flecs_script_var_get_w_type(const ecs_world_t *, const char *, ecs_entity_t, ecs_size_t, void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if name.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            203 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !name.is_null() {} else {
            __assert_fail(
                b"name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                203 as ::core::ffi::c_uint,
                b"void *flecs_script_var_get_w_type(const ecs_world_t *, const char *, ecs_entity_t, ecs_size_t, void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            204 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                204 as ::core::ffi::c_uint,
                b"void *flecs_script_var_get_w_type(const ecs_world_t *, const char *, ecs_entity_t, ecs_size_t, void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if out.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"out != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            205 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !out.is_null() {} else {
            __assert_fail(
                b"out != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                205 as ::core::ffi::c_uint,
                b"void *flecs_script_var_get_w_type(const ecs_world_t *, const char *, ecs_entity_t, ecs_size_t, void *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut var: ecs_entity_t = ecs_lookup(world, name);
    let mut v: *const EcsScriptConstVar = ::core::ptr::null::<EcsScriptConstVar>();
    if var != 0 {
        v = ecs_get_id(world, var, component as ecs_id_t) as *const EcsScriptConstVar;
    }
    if v.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            216 as int32_t,
            b"%s variable '%s' not found\0" as *const u8 as *const ::core::ffi::c_char,
            kind,
            name,
        );
    } else {
        ti = ecs_get_type_info(world, type_0 as ecs_id_t);
        if ti.is_null() {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                223 as int32_t,
                b"requested type for %s variable '%s' is not a valid type\0" as *const u8
                    as *const ::core::ffi::c_char,
                kind,
                name,
            );
        } else if (*ti).size != size {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                229 as int32_t,
                b"size of requested type for %s variable '%s' does not match size of provided type\0"
                    as *const u8 as *const ::core::ffi::c_char,
                kind,
                name,
            );
        } else {
            cur = ecs_meta_cursor(world, type_0, out);
            if ecs_meta_set_value(&raw mut cur, &raw const (*v).value) != 0 {
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    236 as int32_t,
                    b"value of %s variable '%s' cannot be converted to requested type\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    kind,
                    name,
                );
            }
        }
    }
    return out;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_const_var_init(
    mut world: *mut ecs_world_t,
    mut desc: *mut ecs_const_var_desc_t,
) -> ecs_entity_t {
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            248 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                248 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_const_var_init(ecs_world_t *, ecs_const_var_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_script_var_init(
        world,
        (*desc).name,
        (*desc).parent,
        (*desc).type_0,
        (*desc).value,
        FLECS_IDEcsScriptConstVarID_,
        b"const\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_const_var_get(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> ecs_value_t {
    return flecs_script_var_get(world, entity, FLECS_IDEcsScriptConstVarID_);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_const_var_get_w_type(
    mut world: *const ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut type_0: ecs_entity_t,
    mut size: ecs_size_t,
    mut out: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return flecs_script_var_get_w_type(
        world,
        name,
        type_0,
        size,
        out,
        FLECS_IDEcsScriptConstVarID_,
        b"const\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_global_var_get(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: *mut ecs_id_t,
) -> ecs_value_t {
    let mut cv: *const EcsScriptConstVar = ecs_get_id(
        world,
        entity,
        FLECS_IDEcsScriptConstVarID_ as ecs_id_t,
    ) as *const EcsScriptConstVar;
    if !cv.is_null() {
        if !component.is_null() {
            *component.offset(0 as ::core::ffi::c_int as isize) = FLECS_IDEcsScriptConstVarID_
                as ecs_id_t;
        }
        return (*cv).value;
    }
    let mut mv: *const EcsScriptMutVar = ecs_get_id(
        world,
        entity,
        FLECS_IDEcsScriptMutVarID_ as ecs_id_t,
    ) as *const EcsScriptMutVar;
    if !mv.is_null() {
        if !component.is_null() {
            *component.offset(0 as ::core::ffi::c_int as isize) = FLECS_IDEcsScriptMutVarID_
                as ecs_id_t;
        }
        return (*mv).value;
    }
    if !component.is_null() {
        *component.offset(0 as ::core::ffi::c_int as isize) = 0 as ecs_id_t;
    }
    return ecs_value_t {
        type_0: 0 as ecs_entity_t,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_mut_var_init(
    mut world: *mut ecs_world_t,
    mut desc: *mut ecs_mut_var_desc_t,
) -> ecs_entity_t {
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            307 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                307 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_mut_var_init(ecs_world_t *, ecs_mut_var_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_script_var_init(
        world,
        (*desc).name,
        (*desc).parent,
        (*desc).type_0,
        (*desc).value,
        FLECS_IDEcsScriptMutVarID_,
        b"mut\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_mut_var_get(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> ecs_value_t {
    return flecs_script_var_get(world, entity, FLECS_IDEcsScriptMutVarID_);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_mut_var_get_w_type(
    mut world: *const ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut type_0: ecs_entity_t,
    mut size: ecs_size_t,
    mut out: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return flecs_script_var_get_w_type(
        world,
        name,
        type_0,
        size,
        out,
        FLECS_IDEcsScriptMutVarID_,
        b"mut\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_mut_var_set_w_type(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut type_0: ecs_entity_t,
    mut size: ecs_size_t,
    mut value: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ti: *const ecs_type_info_t = ::core::ptr::null::<ecs_type_info_t>();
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
    let mut from: ecs_value_t = ecs_value_t {
        type_0: 0,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            339 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                339 as ::core::ffi::c_uint,
                b"int ecs_mut_var_set_w_type(ecs_world_t *, const char *, ecs_entity_t, ecs_size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if name.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            340 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !name.is_null() {} else {
            __assert_fail(
                b"name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                340 as ::core::ffi::c_uint,
                b"int ecs_mut_var_set_w_type(ecs_world_t *, const char *, ecs_entity_t, ecs_size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            341 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                341 as ::core::ffi::c_uint,
                b"int ecs_mut_var_set_w_type(ecs_world_t *, const char *, ecs_entity_t, ecs_size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if value.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            342 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !value.is_null() {} else {
            __assert_fail(
                b"value != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                342 as ::core::ffi::c_uint,
                b"int ecs_mut_var_set_w_type(ecs_world_t *, const char *, ecs_entity_t, ecs_size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut var: ecs_entity_t = ecs_lookup(world, name);
    let mut v: *mut EcsScriptMutVar = ::core::ptr::null_mut::<EcsScriptMutVar>();
    if var != 0 {
        v = ecs_get_mut_id(world, var, FLECS_IDEcsScriptMutVarID_ as ecs_id_t)
            as *mut EcsScriptMutVar;
    }
    if v.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            351 as int32_t,
            b"mut variable '%s' not found\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
    } else {
        ti = ecs_get_type_info(world, type_0 as ecs_id_t);
        if ti.is_null() {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                358 as int32_t,
                b"provided type for mut variable '%s' is not a valid type\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
            );
        } else if (*ti).size != size {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                364 as int32_t,
                b"size of provided type for mut variable '%s' does not match size of provided value\0"
                    as *const u8 as *const ::core::ffi::c_char,
                name,
            );
        } else {
            cur = ecs_meta_cursor(
                ecs_get_world(world as *const ::core::ffi::c_void),
                (*v).value.type_0,
                (*v).value.ptr,
            );
            from = ecs_value_t {
                type_0: type_0,
                ptr: value as uintptr_t as *mut ::core::ffi::c_void,
            };
            if ecs_meta_set_value(&raw mut cur, &raw mut from) != 0 {
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    373 as int32_t,
                    b"provided value cannot be converted to type of mut variable '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    name,
                );
            } else {
                ecs_modified_id(world, var, FLECS_IDEcsScriptMutVarID_ as ecs_id_t);
                return 0 as ::core::ffi::c_int;
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_mut_var_modified(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
) {
    ecs_modified_id(world, entity, FLECS_IDEcsScriptMutVarID_ as ecs_id_t);
}
unsafe extern "C" fn flecs_script_function_has_vector_args(
    mut desc: *const ecs_function_desc_t,
) -> bool {
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < FLECS_SCRIPT_FUNCTION_ARGS_MAX as int32_t {
        if (*desc).params[i as usize].name.is_null() {
            break;
        }
        if (*desc).params[i as usize].type_0 == EcsScriptVectorType {
            return true_0 != 0;
        }
        i += 1;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_function_validate_desc(
    mut desc: *const ecs_function_desc_t,
    mut async_0: bool,
) -> ::core::ffi::c_int {
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            413 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                413 as ::core::ffi::c_uint,
                b"int flecs_script_function_validate_desc(const ecs_function_desc_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*desc).name.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            414 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*desc).name.is_null() {} else {
            __assert_fail(
                b"desc->name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                414 as ::core::ffi::c_uint,
                b"int flecs_script_function_validate_desc(const ecs_function_desc_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(!async_0 || (*desc).return_type != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"!async || desc->return_type != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            415 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !async_0 || (*desc).return_type != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"!async || desc->return_type != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                415 as ::core::ffi::c_uint,
                b"int flecs_script_function_validate_desc(const ecs_function_desc_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0;
    let mut optional: bool = false_0 != 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < FLECS_SCRIPT_FUNCTION_ARGS_MAX as int32_t {
        if (*desc).params[i as usize].name.is_null() {
            break;
        }
        if !(!optional || (*desc).params[i as usize].optional as ::core::ffi::c_int != 0)
        {
            ecs_assert_log_(
                2 as int32_t,
                b"!optional || desc->params[i].optional\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                425 as int32_t,
                b"function '%s': optional parameters must come last\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*desc).name,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !optional
                || (*desc).params[i as usize].optional as ::core::ffi::c_int != 0
            {} else {
                __assert_fail(
                    b"!optional || desc->params[i].optional\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    425 as ::core::ffi::c_uint,
                    b"int flecs_script_function_validate_desc(const ecs_function_desc_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        optional = (*desc).params[i as usize].optional;
        i += 1;
    }
    if !flecs_script_function_has_vector_args(desc) {
        if !(async_0 as ::core::ffi::c_int != 0 || (*desc).callback.is_some()) {
            ecs_assert_log_(
                2 as int32_t,
                b"async || desc->callback != NULL\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                431 as int32_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                (*desc).name,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if async_0 as ::core::ffi::c_int != 0 || (*desc).callback.is_some() {} else {
                __assert_fail(
                    b"async || desc->callback != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    431 as ::core::ffi::c_uint,
                    b"int flecs_script_function_validate_desc(const ecs_function_desc_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*desc).return_type != EcsScriptVectorType) {
            ecs_assert_log_(
                2 as int32_t,
                b"desc->return_type != EcsScriptVectorType\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                435 as int32_t,
                b"function '%s' cannot have flecs.script.vector return type unless at least one argument is of type flecs.script.vector\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*desc).name,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if (*desc).return_type != EcsScriptVectorType {} else {
                __assert_fail(
                    b"desc->return_type != EcsScriptVectorType\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    435 as ::core::ffi::c_uint,
                    b"int flecs_script_function_validate_desc(const ecs_function_desc_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    } else {
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < EcsPrimitiveKindLast as ::core::ffi::c_int as int32_t {
            if (*desc).vector_callbacks[i as usize].is_some() {
                break;
            }
            i += 1;
        }
        if i == EcsPrimitiveKindLast as ::core::ffi::c_int as int32_t {
            ecs_abort_(
                2 as int32_t,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                446 as int32_t,
                b"function '%s' has vector arguments, must implement at least one element of .vector_callbacks\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*desc).name,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_function_parse_args(
    mut desc: *const ecs_function_desc_t,
    mut params: *mut ecs_vec_t,
) {
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < FLECS_SCRIPT_FUNCTION_ARGS_MAX as int32_t {
        if (*desc).params[i as usize].name.is_null() {
            break;
        }
        if i == 0 {
            ecs_vec_init_w_dbg_info(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                params,
                ::core::mem::size_of::<ecs_script_parameter_t>() as ecs_size_t,
                0 as int32_t,
                b"vec<ecs_script_parameter_t>\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        let mut p: *mut ecs_script_parameter_t = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            params,
            ::core::mem::size_of::<ecs_script_parameter_t>() as ecs_size_t,
        ) as *mut ecs_script_parameter_t;
        (*p).type_0 = (*desc).params[i as usize].type_0;
        (*p).name = ecs_os_strdup_((*desc).params[i as usize].name);
        (*p).optional = (*desc).params[i as usize].optional;
        (*p).brief = if !(*desc).params[i as usize].brief.is_null() {
            ecs_os_strdup_((*desc).params[i as usize].brief)
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_function_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_function_desc_t,
    mut component: ecs_entity_t,
    mut async_0: bool,
) -> ecs_entity_t {
    let mut f: *mut EcsScriptFunction = ::core::ptr::null_mut::<EcsScriptFunction>();
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            486 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                486 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_function_init(ecs_world_t *, const ecs_function_desc_t *, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            486 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                486 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_function_init(ecs_world_t *, const ecs_function_desc_t *, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_script_function_validate_desc(desc, async_0) != 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"!flecs_script_function_validate_desc(desc, async)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            488 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if flecs_script_function_validate_desc(desc, async_0) == 0 {} else {
            __assert_fail(
                b"!flecs_script_function_validate_desc(desc, async)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                488 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_function_init(ecs_world_t *, const ecs_function_desc_t *, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(component != FLECS_IDEcsScriptMethodID_ || (*desc).parent != 0 as ecs_entity_t)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"component != ecs_id(EcsScriptMethod) || desc->parent != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            492 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if component != FLECS_IDEcsScriptMethodID_ || (*desc).parent != 0 as ecs_entity_t
        {} else {
            __assert_fail(
                b"component != FLECS_IDEcsScriptMethodID_ || desc->parent != 0\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                492 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_function_init(ecs_world_t *, const ecs_function_desc_t *, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh0: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: (*desc).parent,
        name: (*desc).name,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut result: ecs_entity_t = ecs_entity_init(world, &raw mut fresh0);
    if result == 0 {
        return 0 as ecs_entity_t
    } else {
        f = ecs_ensure_id(
            world,
            result,
            component as ecs_id_t,
            ::core::mem::size_of::<EcsScriptFunction>() as size_t,
        ) as *mut EcsScriptFunction;
        ecs_script_params_free(&raw mut (*f).params);
        (*f).return_type = (*desc).return_type;
        (*f).callback = (*desc).callback;
        (*f).async_callback = None;
        (*f).async_cancel = None;
        memcpy(
            &raw mut (*f).vector_callbacks as *mut ecs_vector_function_callback_t
                as *mut ::core::ffi::c_void,
            &raw const (*desc).vector_callbacks as *const ecs_vector_function_callback_t
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_vector_function_callback_t>() as ecs_size_t
                as size_t)
                .wrapping_mul(18 as ::core::ffi::c_int as size_t),
        );
        (*f).ctx = (*desc).ctx;
        flecs_script_function_parse_args(desc, &raw mut (*f).params);
        return result;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_function_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_function_desc_t,
) -> ecs_entity_t {
    let mut result: ecs_entity_t = flecs_script_function_init(
        world,
        desc,
        FLECS_IDEcsScriptFunctionID_,
        false_0 != 0,
    );
    if result != 0 {
        ecs_modified_id(world, result, FLECS_IDEcsScriptFunctionID_ as ecs_id_t);
    }
    return result;
}
unsafe extern "C" fn flecs_script_async_function_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_async_function_desc_t,
    mut component: ecs_entity_t,
) -> ecs_entity_t {
    let mut f: *mut EcsScriptFunction = ::core::ptr::null_mut::<EcsScriptFunction>();
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            542 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                542 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_async_function_init(ecs_world_t *, const ecs_async_function_desc_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*desc).callback.is_none() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->callback != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            543 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*desc).callback.is_some() {} else {
            __assert_fail(
                b"desc->callback != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                543 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_script_async_function_init(ecs_world_t *, const ecs_async_function_desc_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fn_desc: ecs_function_desc_t = ecs_function_desc_t {
        name: (*desc).name,
        parent: (*desc).parent,
        params: [ecs_script_parameter_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: 0,
            optional: false,
            brief: ::core::ptr::null::<::core::ffi::c_char>(),
        }; 16],
        return_type: (*desc).return_type,
        callback: None,
        vector_callbacks: [None; 18],
        ctx: (*desc).ctx,
    };
    memcpy(
        &raw mut fn_desc.params as *mut ecs_script_parameter_t
            as *mut ::core::ffi::c_void,
        &raw const (*desc).params as *const ecs_script_parameter_t
            as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_script_parameter_t>() as ecs_size_t as size_t)
            .wrapping_mul(16 as ::core::ffi::c_int as size_t),
    );
    let mut result: ecs_entity_t = flecs_script_function_init(
        world,
        &raw mut fn_desc,
        component,
        true_0 != 0,
    );
    if result == 0 {
        return 0 as ecs_entity_t
    } else {
        f = ecs_ensure_id(
            world,
            result,
            component as ecs_id_t,
            ::core::mem::size_of::<EcsScriptFunction>() as size_t,
        ) as *mut EcsScriptFunction;
        (*f).async_callback = (*desc).callback;
        (*f).async_cancel = (*desc).cancel;
        ecs_modified_id(world, result, component as ecs_id_t);
        return result;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_async_function_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_async_function_desc_t,
) -> ecs_entity_t {
    return flecs_script_async_function_init(world, desc, FLECS_IDEcsScriptFunctionID_);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_async_method_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_async_function_desc_t,
) -> ecs_entity_t {
    return flecs_script_async_function_init(world, desc, FLECS_IDEcsScriptMethodID_);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_method_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_function_desc_t,
) -> ecs_entity_t {
    let mut result: ecs_entity_t = flecs_script_function_init(
        world,
        desc,
        FLECS_IDEcsScriptMethodID_,
        false_0 != 0,
    );
    if result != 0 {
        ecs_modified_id(world, result, FLECS_IDEcsScriptMethodID_ as ecs_id_t);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_function_required_params(
    mut f: *const ecs_script_function_t,
) -> int32_t {
    let mut params: *const ecs_script_parameter_t = ecs_vec_first(&raw const (*f).params)
        as *const ecs_script_parameter_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*f).params);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*params.offset(i as isize)).optional {
            break;
        }
        i += 1;
    }
    return i;
}
unsafe extern "C" fn flecs_script_function_check_args(
    mut f: *const ecs_script_function_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
) -> ::core::ffi::c_int {
    if !(argc >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"argc >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            620 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if argc >= 0 as int32_t {} else {
            __assert_fail(
                b"argc >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                620 as ::core::ffi::c_uint,
                b"int flecs_script_function_check_args(const struct ecs_script_function_t *, int32_t, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(argc <= ecs_vec_count(&raw const (*f).params)) {
        ecs_assert_log_(
            2 as int32_t,
            b"argc <= ecs_vec_count(&f->params)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            622 as int32_t,
            b"expected %d arguments, got %d\0" as *const u8
                as *const ::core::ffi::c_char,
            ecs_vec_count(&raw const (*f).params),
            argc,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if argc <= ecs_vec_count(&raw const (*f).params) {} else {
            __assert_fail(
                b"argc <= ecs_vec_count(&f->params)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                622 as ::core::ffi::c_uint,
                b"int flecs_script_function_check_args(const struct ecs_script_function_t *, int32_t, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(argc >= flecs_script_function_required_params(f)) {
        ecs_assert_log_(
            2 as int32_t,
            b"argc >= flecs_script_function_required_params(f)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            625 as int32_t,
            b"expected at least %d arguments, got %d\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_script_function_required_params(f),
            argc,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if argc >= flecs_script_function_required_params(f) {} else {
            __assert_fail(
                b"argc >= flecs_script_function_required_params(f)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                625 as ::core::ffi::c_uint,
                b"int flecs_script_function_check_args(const struct ecs_script_function_t *, int32_t, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(argc == 0 || !argv.is_null()) {
        ecs_assert_log_(
            2 as int32_t,
            b"!argc || argv != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            626 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if argc == 0 || !argv.is_null() {} else {
            __assert_fail(
                b"!argc || argv != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                626 as ::core::ffi::c_uint,
                b"int flecs_script_function_check_args(const struct ecs_script_function_t *, int32_t, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut params: *const ecs_script_parameter_t = ecs_vec_first(&raw const (*f).params)
        as *const ecs_script_parameter_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < argc {
        if !((*argv.offset(i as isize)).type_0 == (*params.offset(i as isize)).type_0) {
            ecs_assert_log_(
                2 as int32_t,
                b"argv[i].type == params[i].type\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                633 as int32_t,
                b"type of argument %d does not match parameter type\0" as *const u8
                    as *const ::core::ffi::c_char,
                i,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if (*argv.offset(i as isize)).type_0 == (*params.offset(i as isize)).type_0
            {} else {
                __assert_fail(
                    b"argv[i].type == params[i].type\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    633 as ::core::ffi::c_uint,
                    b"int flecs_script_function_check_args(const struct ecs_script_function_t *, int32_t, const ecs_value_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*argv.offset(i as isize)).ptr.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"argv[i].ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                634 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if !(*argv.offset(i as isize)).ptr.is_null() {} else {
                __assert_fail(
                    b"argv[i].ptr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    634 as ::core::ffi::c_uint,
                    b"int flecs_script_function_check_args(const struct ecs_script_function_t *, int32_t, const ecs_value_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_function_call(
    mut world: *mut ecs_world_t,
    mut function: ecs_entity_t,
    mut f: *const ecs_script_function_t,
    mut instance: *const ecs_value_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut result_allocated: bool = false;
    let mut call_argv: *const ecs_value_t = ::core::ptr::null::<ecs_value_t>();
    let mut calldata: ecs_function_calldata_t = ecs_function_calldata_t {
        function: 0,
        is: C2RustUnnamed_6 {
            callback: None,
            vector_callback: None,
        },
        vector_elem_count: 0,
        async_callback: None,
        async_cancel: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if f.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"f != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            652 as int32_t,
            b"entity is not a script function or method\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !f.is_null() {} else {
            __assert_fail(
                b"f != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                652 as ::core::ffi::c_uint,
                b"int flecs_script_function_call(ecs_world_t *, ecs_entity_t, const struct ecs_script_function_t *, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*f).async_callback.is_some() {
        ecs_assert_log_(
            1 as int32_t,
            b"f->async_callback == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            655 as int32_t,
            b"async functions must be called with ecs_async_function_call()\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*f).async_callback.is_none() {} else {
            __assert_fail(
                b"f->async_callback == ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                655 as ::core::ffi::c_uint,
                b"int flecs_script_function_call(ecs_world_t *, ecs_entity_t, const struct ecs_script_function_t *, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*f).callback.is_none() {
        ecs_assert_log_(
            6 as int32_t,
            b"f->callback != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            658 as int32_t,
            b"vector functions cannot be called directly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*f).callback.is_some() {} else {
            __assert_fail(
                b"f->callback != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                658 as ::core::ffi::c_uint,
                b"int flecs_script_function_call(ecs_world_t *, ecs_entity_t, const struct ecs_script_function_t *, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if result.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"result != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            659 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !result.is_null() {} else {
            __assert_fail(
                b"result != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                659 as ::core::ffi::c_uint,
                b"int flecs_script_function_call(ecs_world_t *, ecs_entity_t, const struct ecs_script_function_t *, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(flecs_script_function_check_args(f, argc, argv) != 0) {
        if !instance.is_null() {
            let mut method_type: ecs_entity_t = ecs_get_parent(world, function);
            if (*instance).type_0 != method_type {
                let mut type_0: *const EcsType = ecs_get_id(
                    world,
                    (*instance).type_0,
                    FLECS_IDEcsTypeID_ as ecs_id_t,
                ) as *const EcsType;
                if !(!type_0.is_null()
                    && ((*type_0).kind as ::core::ffi::c_uint
                        == EcsArrayType as ::core::ffi::c_int as ::core::ffi::c_uint
                        || (*type_0).kind as ::core::ffi::c_uint
                            == EcsVectorType as ::core::ffi::c_int as ::core::ffi::c_uint
                        || (*type_0).kind as ::core::ffi::c_uint
                            == EcsMapType as ::core::ffi::c_int as ::core::ffi::c_uint)
                    && method_type
                        == ecs_lookup(
                            world,
                            b"flecs.script.collection\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ))
                {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"type && (type->kind == EcsArrayType || type->kind == EcsVectorType || type->kind == EcsMapType) && method_type == ecs_lookup(world, \"flecs.script.collection\")\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        673 as int32_t,
                        b"instance type does not match method type\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_3: {
                    if !type_0.is_null()
                        && ((*type_0).kind as ::core::ffi::c_uint
                            == EcsArrayType as ::core::ffi::c_int as ::core::ffi::c_uint
                            || (*type_0).kind as ::core::ffi::c_uint
                                == EcsVectorType as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            || (*type_0).kind as ::core::ffi::c_uint
                                == EcsMapType as ::core::ffi::c_int as ::core::ffi::c_uint)
                        && method_type
                            == ecs_lookup(
                                world,
                                b"flecs.script.collection\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            )
                    {} else {
                        __assert_fail(
                            b"type && (type->kind == EcsArrayType || type->kind == EcsVectorType || type->kind == EcsMapType) && method_type == ecs_lookup(world, \"flecs.script.collection\")\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            673 as ::core::ffi::c_uint,
                            b"int flecs_script_function_call(ecs_world_t *, ecs_entity_t, const struct ecs_script_function_t *, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
            }
            if (*instance).ptr.is_null() {
                ecs_assert_log_(
                    2 as int32_t,
                    b"instance->ptr != NULL\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    676 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if !(*instance).ptr.is_null() {} else {
                    __assert_fail(
                        b"instance->ptr != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        676 as ::core::ffi::c_uint,
                        b"int flecs_script_function_call(ecs_world_t *, ecs_entity_t, const struct ecs_script_function_t *, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
        if !((*result).type_0 == 0 || (*result).type_0 == (*f).return_type) {
            ecs_assert_log_(
                2 as int32_t,
                b"!result->type || result->type == f->return_type\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                680 as int32_t,
                b"result type does not match function return type\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_5: {
            if (*result).type_0 == 0 || (*result).type_0 == (*f).return_type {} else {
                __assert_fail(
                    b"!result->type || result->type == f->return_type\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    680 as ::core::ffi::c_uint,
                    b"int flecs_script_function_call(ecs_world_t *, ecs_entity_t, const struct ecs_script_function_t *, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        result_allocated = false_0 != 0;
        if (*f).return_type != 0 && (*result).ptr.is_null() {
            *result = ecs_value_new(world, (*f).return_type);
            if (*result).ptr.is_null() {
                ecs_assert_log_(
                    2 as int32_t,
                    b"result->ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    686 as int32_t,
                    b"function return type is not a valid value type\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_6: {
                if !(*result).ptr.is_null() {} else {
                    __assert_fail(
                        b"result->ptr != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        686 as ::core::ffi::c_uint,
                        b"int flecs_script_function_call(ecs_world_t *, ecs_entity_t, const struct ecs_script_function_t *, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            result_allocated = true_0 != 0;
        } else if (*f).return_type != 0 && (*result).type_0 == 0 {
            (*result).type_0 = (*f).return_type;
        }
        call_argv = argv;
        if !instance.is_null() {
            alloca_allocations
                .push(
                    ::std::vec::from_elem(
                        0,
                        (::core::mem::size_of::<ecs_value_t>() as ecs_size_t
                            * (argc as ecs_size_t + 1 as ecs_size_t)) as size_t as usize,
                    ),
                );
            let mut method_argv: *mut ecs_value_t = alloca_allocations
                .last_mut()
                .unwrap()
                .as_mut_ptr() as *mut ecs_value_t;
            *method_argv.offset(0 as ::core::ffi::c_int as isize) = *instance;
            if argc != 0 {
                memcpy(
                    method_argv.offset(1 as ::core::ffi::c_int as isize)
                        as *mut ecs_value_t as *mut ::core::ffi::c_void,
                    argv as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<ecs_value_t>() as ecs_size_t as size_t)
                        .wrapping_mul(argc as size_t),
                );
            }
            call_argv = method_argv;
        }
        calldata = ecs_function_calldata_t {
            function: function,
            is: C2RustUnnamed_6 {
                callback: (*f).callback,
                vector_callback: None,
            },
            vector_elem_count: 0,
            async_callback: None,
            async_cancel: None,
            ctx: (*f).ctx,
        };
        flecs_script_runtime_error_reset(flecs_script_runtime_get(world));
        if flecs_function_calldata_invoke(
            world,
            &raw mut calldata,
            argc,
            call_argv,
            result,
        ) != 0
        {
            if result_allocated {
                ecs_value_fini(world, result);
            }
        } else {
            return 0 as ::core::ffi::c_int
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_function_call(
    mut world: *mut ecs_world_t,
    mut function: ecs_entity_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) -> ::core::ffi::c_int {
    let mut real_world: *mut ecs_world_t = world;
    flecs_stage_from_world(&raw mut real_world);
    if !(function != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"function != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            734 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if function != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"function != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                734 as ::core::ffi::c_uint,
                b"int ecs_function_call(ecs_world_t *, ecs_entity_t, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut f: *const EcsScriptFunction = ecs_get_id(
        real_world,
        function,
        FLECS_IDEcsScriptFunctionID_ as ecs_id_t,
    ) as *const EcsScriptFunction;
    return flecs_script_function_call(
        world,
        function,
        f as *const ecs_script_function_t,
        ::core::ptr::null::<ecs_value_t>(),
        argc,
        argv,
        result,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_method_call(
    mut world: *mut ecs_world_t,
    mut method: ecs_entity_t,
    mut instance: *const ecs_value_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) -> ::core::ffi::c_int {
    let mut real_world: *mut ecs_world_t = world;
    flecs_stage_from_world(&raw mut real_world);
    if !(method != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"method != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            754 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if method != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"method != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                754 as ::core::ffi::c_uint,
                b"int ecs_method_call(ecs_world_t *, ecs_entity_t, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if instance.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"instance != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            755 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !instance.is_null() {} else {
            __assert_fail(
                b"instance != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                755 as ::core::ffi::c_uint,
                b"int ecs_method_call(ecs_world_t *, ecs_entity_t, const ecs_value_t *, int32_t, const ecs_value_t *, ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut f: *const EcsScriptMethod = ecs_get_id(
        real_world,
        method,
        FLECS_IDEcsScriptMethodID_ as ecs_id_t,
    ) as *const EcsScriptMethod;
    return flecs_script_function_call(
        world,
        method,
        f as *const ecs_script_function_t,
        instance,
        argc,
        argv,
        result,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_async_function_call(
    mut world: *mut ecs_world_t,
    mut function: ecs_entity_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
) -> *mut ecs_script_future_t {
    let mut calldata: ecs_function_calldata_t = ecs_function_calldata_t {
        function: 0,
        is: C2RustUnnamed_6 {
            callback: None,
            vector_callback: None,
        },
        vector_elem_count: 0,
        async_callback: None,
        async_cancel: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut real_world: *mut ecs_world_t = world;
    flecs_stage_from_world(&raw mut real_world);
    if !(function != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"function != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            774 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if function != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"function != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                774 as ::core::ffi::c_uint,
                b"ecs_script_future_t *ecs_async_function_call(ecs_world_t *, ecs_entity_t, int32_t, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut f: *const EcsScriptFunction = ecs_get_id(
        real_world,
        function,
        FLECS_IDEcsScriptFunctionID_ as ecs_id_t,
    ) as *const EcsScriptFunction;
    if f.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"f != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            779 as int32_t,
            b"entity is not a script function\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !f.is_null() {} else {
            __assert_fail(
                b"f != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                779 as ::core::ffi::c_uint,
                b"ecs_script_future_t *ecs_async_function_call(ecs_world_t *, ecs_entity_t, int32_t, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*f).async_callback.is_none() {
        ecs_assert_log_(
            1 as int32_t,
            b"f->async_callback != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            781 as int32_t,
            b"function is not async, use ecs_function_call()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*f).async_callback.is_some() {} else {
            __assert_fail(
                b"f->async_callback != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                781 as ::core::ffi::c_uint,
                b"ecs_script_future_t *ecs_async_function_call(ecs_world_t *, ecs_entity_t, int32_t, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_script_function_check_args(f as *const ecs_script_function_t, argc, argv)
        != 0
    {
        return ::core::ptr::null_mut::<ecs_script_future_t>()
    } else {
        calldata = ecs_function_calldata_t {
            function: function,
            is: C2RustUnnamed_6 {
                callback: None,
                vector_callback: None,
            },
            vector_elem_count: 0,
            async_callback: (*f).async_callback,
            async_cancel: (*f).async_cancel,
            ctx: (*f).ctx,
        };
        return flecs_script_future_launch(
            world,
            &raw mut calldata,
            (*f).return_type,
            0 as ecs_entity_t,
            argc,
            argv,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_function_import(mut world: *mut ecs_world_t) {
    ecs_set_name_prefix(
        world,
        b"EcsScript\0" as *const u8 as *const ::core::ffi::c_char,
    );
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
    edesc.id = FLECS_IDEcsScriptConstVarID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsScriptConstVar\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsScriptConstVar\0" as *const u8 as *const ::core::ffi::c_char;
    desc.entity = ecs_entity_init(world, &raw mut edesc);
    desc.type_0.size = ::core::mem::size_of::<EcsScriptConstVar>() as ecs_size_t;
    desc.type_0.alignment = ::core::mem::align_of::<EcsScriptConstVar>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptConstVarID_ = ecs_component_init(world, &raw mut desc);
    if !(FLECS_IDEcsScriptConstVarID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptConstVar) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            804 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptConstVar\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if FLECS_IDEcsScriptConstVarID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptConstVarID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                804 as ::core::ffi::c_uint,
                b"void flecs_function_import(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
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
    edesc_0.id = FLECS_IDEcsScriptMutVarID_;
    edesc_0.use_low_id = true_0 != 0;
    edesc_0.name = b"EcsScriptMutVar\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_0.symbol = b"EcsScriptMutVar\0" as *const u8 as *const ::core::ffi::c_char;
    desc_0.entity = ecs_entity_init(world, &raw mut edesc_0);
    desc_0.type_0.size = ::core::mem::size_of::<EcsScriptMutVar>() as ecs_size_t;
    desc_0.type_0.alignment = ::core::mem::align_of::<EcsScriptMutVar>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptMutVarID_ = ecs_component_init(world, &raw mut desc_0);
    if !(FLECS_IDEcsScriptMutVarID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptMutVar) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            805 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptMutVar\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if FLECS_IDEcsScriptMutVarID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptMutVarID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                805 as ::core::ffi::c_uint,
                b"void flecs_function_import(ecs_world_t *)\0" as *const u8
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
    edesc_1.id = FLECS_IDEcsScriptFunctionID_;
    edesc_1.use_low_id = true_0 != 0;
    edesc_1.name = b"EcsScriptFunction\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_1.symbol = b"EcsScriptFunction\0" as *const u8 as *const ::core::ffi::c_char;
    desc_1.entity = ecs_entity_init(world, &raw mut edesc_1);
    desc_1.type_0.size = ::core::mem::size_of::<EcsScriptFunction>() as ecs_size_t;
    desc_1.type_0.alignment = ::core::mem::align_of::<EcsScriptFunction>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptFunctionID_ = ecs_component_init(world, &raw mut desc_1);
    if !(FLECS_IDEcsScriptFunctionID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptFunction) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            806 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptFunction\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if FLECS_IDEcsScriptFunctionID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptFunctionID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                806 as ::core::ffi::c_uint,
                b"void flecs_function_import(ecs_world_t *)\0" as *const u8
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
    edesc_2.id = FLECS_IDEcsScriptMethodID_;
    edesc_2.use_low_id = true_0 != 0;
    edesc_2.name = b"EcsScriptMethod\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_2.symbol = b"EcsScriptMethod\0" as *const u8 as *const ::core::ffi::c_char;
    desc_2.entity = ecs_entity_init(world, &raw mut edesc_2);
    desc_2.type_0.size = ::core::mem::size_of::<EcsScriptMethod>() as ecs_size_t;
    desc_2.type_0.alignment = ::core::mem::align_of::<EcsScriptMethod>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptMethodID_ = ecs_component_init(world, &raw mut desc_2);
    if !(FLECS_IDEcsScriptMethodID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptMethod) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0" as *const u8
                as *const ::core::ffi::c_char,
            807 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptMethod\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if FLECS_IDEcsScriptMethodID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptMethodID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/function.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                807 as ::core::ffi::c_uint,
                b"void flecs_function_import(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh2: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsScriptConstVarID_,
        members: [
            ecs_member_t {
                name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_value_tID_,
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
    ecs_struct_init(world, &raw mut fresh2);
    let mut fresh3: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsScriptMutVarID_,
        members: [
            ecs_member_t {
                name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_value_tID_,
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
    ecs_struct_init(world, &raw mut fresh3);
    let mut fresh4: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsScriptFunctionID_,
        members: [
            ecs_member_t {
                name: b"return_type\0" as *const u8 as *const ::core::ffi::c_char,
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
    ecs_struct_init(world, &raw mut fresh4);
    let mut fresh5: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsScriptMethodID_,
        members: [
            ecs_member_t {
                name: b"return_type\0" as *const u8 as *const ::core::ffi::c_char,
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
    let mut fresh6: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScriptConstVar_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: Some(
            EcsScriptConstVar_copy
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        move_0: Some(
            EcsScriptConstVar_move
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsScriptConstVarID_, &raw mut fresh6);
    let mut fresh7: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScriptConstVar_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: Some(
            EcsScriptConstVar_copy
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        move_0: Some(
            EcsScriptConstVar_move
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsScriptMutVarID_, &raw mut fresh7);
    let mut fresh8: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScriptFunction_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: Some(
            EcsScriptFunction_copy
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        move_0: Some(
            EcsScriptFunction_move
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsScriptFunctionID_, &raw mut fresh8);
    let mut fresh9: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScriptFunction_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: Some(
            EcsScriptFunction_copy
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        move_0: Some(
            EcsScriptFunction_move
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsScriptMethodID_, &raw mut fresh9);
    flecs_script_register_builtin_functions(world);
}

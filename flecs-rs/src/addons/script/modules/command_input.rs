use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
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
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_log_(
        level: int32_t,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    static mut FLECS_IDEcsScriptMouseEventID_: ecs_entity_t;
    static mut FLECS_IDEcsScriptKeyboardEventID_: ecs_entity_t;
    fn ecs_script_mouse_event(
        world: *mut ecs_world_t,
        evt: *const EcsScriptMouseEvent,
    ) -> ecs_script_event_result_t;
    fn ecs_script_keyboard_event(
        world: *mut ecs_world_t,
        evt: *const EcsScriptKeyboardEvent,
    ) -> ecs_script_event_result_t;
    fn ecs_script_set_focus(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
    ) -> ecs_entity_t;
    fn ecs_script_get_focus(world: *const ecs_world_t) -> ecs_entity_t;
    fn ecs_script_get_mouse_state(
        world: *const ecs_world_t,
        last_out: *mut EcsScriptMouseEvent,
        pressed_out: *mut ecs_entity_t,
    ) -> bool;
    fn ecs_script_event_listeners(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        kinds_out: *mut *const ::core::ffi::c_char,
        count: int32_t,
    ) -> int32_t;
    static FLECS_IDecs_f32_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_script_input_to_screen(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        local_x: ::core::ffi::c_float,
        local_y: ::core::ffi::c_float,
        screen_x: *mut ::core::ffi::c_float,
        screen_y: *mut ::core::ffi::c_float,
    );
    fn flecs_script_vector_type(
        world: *mut ecs_world_t,
        elem_type: ecs_entity_t,
    ) -> ecs_entity_t;
    static mut FLECS_IDecs_shell_pointer_state_tID_: ecs_entity_t;
    static mut FLECS_IDecs_script_event_result_tID_: ecs_entity_t;
    fn flecs_command_register(
        world: *mut ecs_world_t,
        scope: ecs_entity_t,
        commands: *const flecs_command_desc_t,
        count: int32_t,
    );
    fn flecs_command_fail(ctx: *const ecs_function_ctx_t);
    fn flecs_command_check_alive(
        ctx: *const ecs_function_ctx_t,
        entity: ecs_entity_t,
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
pub struct ecs_script_event_result_t {
    pub resolved: int32_t,
    pub stopped: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_shell_pointer_state_t {
    pub event: EcsScriptMouseEvent,
    pub pressed: ecs_entity_t,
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
pub struct flecs_command_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub callback: ecs_function_callback_t,
    pub return_type: ecs_entity_t,
    pub brief: *const ::core::ffi::c_char,
    pub params: [ecs_script_parameter_t; 4],
    pub ctx: *mut ::core::ffi::c_void,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_ecs_size_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_command_parse_modifiers(
    mut str: *const ::core::ffi::c_char,
    mut mods: *mut EcsScriptKeyboardEvent,
) -> *const ::core::ffi::c_char {
    let mut ptr: *const ::core::ffi::c_char = str;
    loop {
        let mut plus: *const ::core::ffi::c_char = strchr(ptr, '+' as i32);
        if plus.is_null() || plus == ptr
            || *plus.offset(1 as ::core::ffi::c_int as isize) == 0
        {
            break;
        }
        let mut len: ecs_size_t = flecs_ito_(
            ::core::mem::size_of::<ecs_size_t>() as size_t,
            flecs_signed_ecs_size_t__ != 0,
            (plus.offset_from(ptr) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
            plus.offset_from(ptr) as ::core::ffi::c_long as uint64_t,
            b"illegal conversion from value (plus - ptr) to type ecs_size_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as ecs_size_t;
        if len == 4 as ecs_size_t
            && strncmp(
                ptr,
                b"ctrl\0" as *const u8 as *const ::core::ffi::c_char,
                4 as ::core::ffi::c_int as size_t,
            ) == 0
        {
            (*mods).ctrl = true_0 != 0;
        } else if len == 5 as ecs_size_t
            && strncmp(
                ptr,
                b"shift\0" as *const u8 as *const ::core::ffi::c_char,
                5 as ::core::ffi::c_int as size_t,
            ) == 0
        {
            (*mods).shift = true_0 != 0;
        } else if len == 3 as ecs_size_t
            && strncmp(
                ptr,
                b"alt\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int as size_t,
            ) == 0
        {
            (*mods).alt = true_0 != 0;
        } else if len == 4 as ecs_size_t
            && strncmp(
                ptr,
                b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                4 as ::core::ffi::c_int as size_t,
            ) == 0
        {
            (*mods).meta = true_0 != 0;
        } else {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                34 as int32_t,
                b"invalid modifier '%.*s' in '%s', expected ctrl, shift, alt or meta\0"
                    as *const u8 as *const ::core::ffi::c_char,
                len,
                ptr,
                str,
            );
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        ptr = plus.offset(1 as ::core::ffi::c_int as isize);
    }
    if *ptr.offset(0 as ::core::ffi::c_int as isize) == 0 {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            42 as int32_t,
            b"missing key in '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            str,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return ptr;
}
unsafe extern "C" fn flecs_command_pointer_event(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut has_position: bool,
    mut x: ::core::ffi::c_float,
    mut y: ::core::ffi::c_float,
    mut evt: *mut EcsScriptMouseEvent,
) {
    let mut last: EcsScriptMouseEvent = EcsScriptMouseEvent {
        target: 0,
        screen_x: 0.,
        screen_y: 0.,
        local_x: 0.,
        local_y: 0.,
        delta_x: 0.,
        delta_y: 0.,
        button: 0,
        buttons: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    ecs_script_get_mouse_state(
        world,
        &raw mut last,
        ::core::ptr::null_mut::<ecs_entity_t>(),
    );
    memset(
        evt as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<EcsScriptMouseEvent>() as ecs_size_t as size_t,
    );
    (*evt).target = entity;
    (*evt).buttons = last.buttons;
    if !has_position && entity == last.target {
        (*evt).local_x = last.local_x;
        (*evt).local_y = last.local_y;
        (*evt).screen_x = last.screen_x;
        (*evt).screen_y = last.screen_y;
        return;
    }
    (*evt).local_x = if has_position as ::core::ffi::c_int != 0 {
        x
    } else {
        0 as ::core::ffi::c_int as ::core::ffi::c_float
    };
    (*evt).local_y = if has_position as ::core::ffi::c_int != 0 {
        y
    } else {
        0 as ::core::ffi::c_int as ::core::ffi::c_float
    };
    flecs_script_input_to_screen(
        world,
        entity,
        (*evt).local_x,
        (*evt).local_y,
        &raw mut (*evt).screen_x,
        &raw mut (*evt).screen_y,
    );
}
unsafe extern "C" fn flecs_command_button_event(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut button_arg: int32_t,
    mut evt: *mut EcsScriptMouseEvent,
    mut held: *mut uint32_t,
) -> ::core::ffi::c_int {
    let mut e: ecs_entity_t = *((*argv.offset(0 as ::core::ffi::c_int as isize)).ptr
        as *mut ecs_entity_t);
    if !flecs_command_check_alive(ctx, e) {
        return -(1 as ::core::ffi::c_int);
    }
    let mut button: int32_t = 0 as int32_t;
    let mut mods: EcsScriptKeyboardEvent = EcsScriptKeyboardEvent {
        key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        down: false,
        repeat: false,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    if argc > button_arg {
        let mut str: *const ::core::ffi::c_char = *((*argv.offset(button_arg as isize))
            .ptr as *mut *mut ::core::ffi::c_char);
        let mut name: *const ::core::ffi::c_char = flecs_command_parse_modifiers(
            str,
            &raw mut mods,
        );
        if name.is_null() {
            flecs_command_fail(ctx);
            return -(1 as ::core::ffi::c_int);
        }
        if strcmp(name, b"middle\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            button = 1 as ::core::ffi::c_int as int32_t;
        } else if strcmp(name, b"right\0" as *const u8 as *const ::core::ffi::c_char)
            == 0
        {
            button = 2 as ::core::ffi::c_int as int32_t;
        } else if strcmp(name, b"left\0" as *const u8 as *const ::core::ffi::c_char) != 0
        {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_input.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                107 as int32_t,
                b"invalid button '%s', expected left, middle or right\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
            );
            flecs_command_fail(ctx);
            return -(1 as ::core::ffi::c_int);
        }
    }
    flecs_command_pointer_event(
        (*ctx).world,
        e,
        false_0 != 0,
        0 as ::core::ffi::c_int as ::core::ffi::c_float,
        0 as ::core::ffi::c_int as ::core::ffi::c_float,
        evt,
    );
    *held = (*evt).buttons;
    (*evt).button = button;
    (*evt).buttons |= (1 as ::core::ffi::c_int as uint32_t) << button;
    (*evt).ctrl = mods.ctrl;
    (*evt).shift = mods.shift;
    (*evt).alt = mods.alt;
    (*evt).meta = mods.meta;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_command_mouse_emit(
    mut world: *mut ecs_world_t,
    mut evt: *const EcsScriptMouseEvent,
    mut result: *mut ecs_script_event_result_t,
) {
    let mut r: ecs_script_event_result_t = ecs_script_mouse_event(world, evt);
    (*result).resolved += r.resolved;
    (*result).stopped = ((*result).stopped as ::core::ffi::c_int
        | r.stopped as ::core::ffi::c_int) as bool;
}
unsafe extern "C" fn flecs_command_key_emit(
    mut world: *mut ecs_world_t,
    mut evt: *mut EcsScriptKeyboardEvent,
    mut key: *const ::core::ffi::c_char,
    mut down: bool,
    mut result: *mut ecs_script_event_result_t,
) {
    (*evt).key = key as uintptr_t as *mut ::core::ffi::c_char;
    (*evt).down = down;
    let mut r: ecs_script_event_result_t = ecs_script_keyboard_event(world, evt);
    (*result).resolved += r.resolved;
    (*result).stopped = ((*result).stopped as ::core::ffi::c_int
        | r.stopped as ::core::ffi::c_int) as bool;
}
unsafe extern "C" fn flecs_command_focus(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut world: *mut ecs_world_t = (*ctx).world;
    if argc != 0 {
        let mut e: ecs_entity_t = *((*argv.offset(0 as ::core::ffi::c_int as isize)).ptr
            as *mut ecs_entity_t);
        if e != 0 && !flecs_command_check_alive(ctx, e) {
            return;
        }
        *((*result).ptr as *mut ecs_entity_t) = ecs_script_set_focus(world, e);
    } else {
        *((*result).ptr as *mut ecs_entity_t) = ecs_script_get_focus(world);
    };
}
unsafe extern "C" fn flecs_command_blur(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    ecs_script_set_focus((*ctx).world, 0 as ecs_entity_t);
}
unsafe extern "C" fn flecs_command_pointer(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut state: *mut ecs_shell_pointer_state_t = (*result).ptr
        as *mut ecs_shell_pointer_state_t;
    ecs_script_get_mouse_state(
        (*ctx).world,
        &raw mut (*state).event,
        &raw mut (*state).pressed,
    );
}
unsafe extern "C" fn flecs_command_move(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut e: ecs_entity_t = *((*argv.offset(0 as ::core::ffi::c_int as isize)).ptr
        as *mut ecs_entity_t);
    if !flecs_command_check_alive(ctx, e) {
        return;
    }
    if argc == 2 as int32_t {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_input.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            202 as int32_t,
            b"move expects both x and y\0" as *const u8 as *const ::core::ffi::c_char,
        );
        flecs_command_fail(ctx);
        return;
    }
    let mut evt: EcsScriptMouseEvent = EcsScriptMouseEvent {
        target: 0,
        screen_x: 0.,
        screen_y: 0.,
        local_x: 0.,
        local_y: 0.,
        delta_x: 0.,
        delta_y: 0.,
        button: 0,
        buttons: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    flecs_command_pointer_event(
        (*ctx).world,
        e,
        argc == 3 as int32_t,
        if argc == 3 as int32_t {
            *((*argv.offset(1 as ::core::ffi::c_int as isize)).ptr
                as *mut ::core::ffi::c_float)
        } else {
            0 as ::core::ffi::c_int as ::core::ffi::c_float
        },
        if argc == 3 as int32_t {
            *((*argv.offset(2 as ::core::ffi::c_int as isize)).ptr
                as *mut ::core::ffi::c_float)
        } else {
            0 as ::core::ffi::c_int as ::core::ffi::c_float
        },
        &raw mut evt,
    );
    flecs_command_mouse_emit(
        (*ctx).world,
        &raw mut evt,
        (*result).ptr as *mut ecs_script_event_result_t,
    );
}
unsafe extern "C" fn flecs_command_move_by(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut dx: ::core::ffi::c_float = *((*argv.offset(0 as ::core::ffi::c_int as isize))
        .ptr as *mut ::core::ffi::c_float);
    let mut dy: ::core::ffi::c_float = *((*argv.offset(1 as ::core::ffi::c_int as isize))
        .ptr as *mut ::core::ffi::c_float);
    let mut evt: EcsScriptMouseEvent = EcsScriptMouseEvent {
        target: 0,
        screen_x: 0.,
        screen_y: 0.,
        local_x: 0.,
        local_y: 0.,
        delta_x: 0.,
        delta_y: 0.,
        button: 0,
        buttons: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    ecs_script_get_mouse_state(
        (*ctx).world,
        &raw mut evt,
        ::core::ptr::null_mut::<ecs_entity_t>(),
    );
    if evt.target != 0 && !ecs_is_alive((*ctx).world, evt.target) {
        evt.target = 0 as ecs_entity_t;
    }
    evt.local_x += dx;
    evt.local_y += dy;
    evt.screen_x += dx;
    evt.screen_y += dy;
    evt.delta_x = dx;
    evt.delta_y = dy;
    evt.id = 0 as uint64_t;
    flecs_command_mouse_emit(
        (*ctx).world,
        &raw mut evt,
        (*result).ptr as *mut ecs_script_event_result_t,
    );
}
unsafe extern "C" fn flecs_command_press(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut evt: EcsScriptMouseEvent = EcsScriptMouseEvent {
        target: 0,
        screen_x: 0.,
        screen_y: 0.,
        local_x: 0.,
        local_y: 0.,
        delta_x: 0.,
        delta_y: 0.,
        button: 0,
        buttons: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    let mut held: uint32_t = 0;
    if flecs_command_button_event(
        ctx,
        argc,
        argv,
        1 as int32_t,
        &raw mut evt,
        &raw mut held,
    ) == 0
    {
        flecs_command_mouse_emit(
            (*ctx).world,
            &raw mut evt,
            (*result).ptr as *mut ecs_script_event_result_t,
        );
    }
}
unsafe extern "C" fn flecs_command_lowest_button(mut buttons: uint32_t) -> int32_t {
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < 32 as int32_t {
        if buttons & (1 as ::core::ffi::c_int as uint32_t) << i != 0 {
            return i;
        }
        i += 1;
    }
    return 0 as int32_t;
}
unsafe extern "C" fn flecs_command_release(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut world: *mut ecs_world_t = (*ctx).world;
    let mut last: EcsScriptMouseEvent = EcsScriptMouseEvent {
        target: 0,
        screen_x: 0.,
        screen_y: 0.,
        local_x: 0.,
        local_y: 0.,
        delta_x: 0.,
        delta_y: 0.,
        button: 0,
        buttons: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    ecs_script_get_mouse_state(
        world,
        &raw mut last,
        ::core::ptr::null_mut::<ecs_entity_t>(),
    );
    let mut e: ecs_entity_t = if argc != 0 {
        *((*argv.offset(0 as ::core::ffi::c_int as isize)).ptr as *mut ecs_entity_t)
    } else {
        last.target
    };
    if argc != 0 && !flecs_command_check_alive(ctx, e) {
        return;
    }
    if e != 0 && !ecs_is_alive(world, e) {
        e = 0 as ecs_entity_t;
    }
    let mut evt: EcsScriptMouseEvent = EcsScriptMouseEvent {
        target: 0,
        screen_x: 0.,
        screen_y: 0.,
        local_x: 0.,
        local_y: 0.,
        delta_x: 0.,
        delta_y: 0.,
        button: 0,
        buttons: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    flecs_command_pointer_event(
        world,
        e,
        false_0 != 0,
        0 as ::core::ffi::c_int as ::core::ffi::c_float,
        0 as ::core::ffi::c_int as ::core::ffi::c_float,
        &raw mut evt,
    );
    evt.button = flecs_command_lowest_button(last.buttons);
    evt.buttons = 0 as uint32_t;
    flecs_command_mouse_emit(
        world,
        &raw mut evt,
        (*result).ptr as *mut ecs_script_event_result_t,
    );
}
unsafe extern "C" fn flecs_command_click(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut evt: EcsScriptMouseEvent = EcsScriptMouseEvent {
        target: 0,
        screen_x: 0.,
        screen_y: 0.,
        local_x: 0.,
        local_y: 0.,
        delta_x: 0.,
        delta_y: 0.,
        button: 0,
        buttons: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    let mut held: uint32_t = 0;
    if flecs_command_button_event(
        ctx,
        argc,
        argv,
        1 as int32_t,
        &raw mut evt,
        &raw mut held,
    ) != 0
    {
        return;
    }
    flecs_command_mouse_emit(
        (*ctx).world,
        &raw mut evt,
        (*result).ptr as *mut ecs_script_event_result_t,
    );
    if ecs_is_alive((*ctx).world, evt.target) {
        evt.buttons = held & !((1 as ::core::ffi::c_int as uint32_t) << evt.button);
        flecs_command_mouse_emit(
            (*ctx).world,
            &raw mut evt,
            (*result).ptr as *mut ecs_script_event_result_t,
        );
    }
}
unsafe extern "C" fn flecs_command_drag(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut world: *mut ecs_world_t = (*ctx).world;
    let mut dx: ::core::ffi::c_float = *((*argv.offset(1 as ::core::ffi::c_int as isize))
        .ptr as *mut ::core::ffi::c_float);
    let mut dy: ::core::ffi::c_float = *((*argv.offset(2 as ::core::ffi::c_int as isize))
        .ptr as *mut ::core::ffi::c_float);
    let mut evt: EcsScriptMouseEvent = EcsScriptMouseEvent {
        target: 0,
        screen_x: 0.,
        screen_y: 0.,
        local_x: 0.,
        local_y: 0.,
        delta_x: 0.,
        delta_y: 0.,
        button: 0,
        buttons: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    let mut held: uint32_t = 0;
    if flecs_command_button_event(
        ctx,
        argc,
        argv,
        3 as int32_t,
        &raw mut evt,
        &raw mut held,
    ) != 0
    {
        return;
    }
    flecs_command_mouse_emit(
        world,
        &raw mut evt,
        (*result).ptr as *mut ecs_script_event_result_t,
    );
    if !ecs_is_alive(world, evt.target) {
        return;
    }
    evt.local_x += dx;
    evt.local_y += dy;
    evt.screen_x += dx;
    evt.screen_y += dy;
    evt.delta_x = dx;
    evt.delta_y = dy;
    flecs_command_mouse_emit(
        world,
        &raw mut evt,
        (*result).ptr as *mut ecs_script_event_result_t,
    );
    if !ecs_is_alive(world, evt.target) {
        return;
    }
    evt.delta_x = 0 as ::core::ffi::c_int as ::core::ffi::c_float;
    evt.delta_y = 0 as ::core::ffi::c_int as ::core::ffi::c_float;
    evt.buttons = held & !((1 as ::core::ffi::c_int as uint32_t) << evt.button);
    flecs_command_mouse_emit(
        world,
        &raw mut evt,
        (*result).ptr as *mut ecs_script_event_result_t,
    );
}
unsafe extern "C" fn flecs_command_key(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut mode: uintptr_t = (*ctx).ctx as uintptr_t;
    let mut str: *const ::core::ffi::c_char = *((*argv
        .offset(0 as ::core::ffi::c_int as isize))
        .ptr as *mut *mut ::core::ffi::c_char);
    let mut mods: EcsScriptKeyboardEvent = EcsScriptKeyboardEvent {
        key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        down: false,
        repeat: false,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    let mut key: *const ::core::ffi::c_char = flecs_command_parse_modifiers(
        if !str.is_null() {
            str
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        &raw mut mods,
    );
    if key.is_null() {
        flecs_command_fail(ctx);
        return;
    }
    if mode != 2 as ::core::ffi::c_int as uintptr_t {
        flecs_command_key_emit(
            (*ctx).world,
            &raw mut mods,
            key,
            true_0 != 0,
            (*result).ptr as *mut ecs_script_event_result_t,
        );
    }
    if mode != 1 as ::core::ffi::c_int as uintptr_t {
        flecs_command_key_emit(
            (*ctx).world,
            &raw mut mods,
            key,
            false_0 != 0,
            (*result).ptr as *mut ecs_script_event_result_t,
        );
    }
}
unsafe extern "C" fn flecs_command_type(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut ptr: *const ::core::ffi::c_char = *((*argv
        .offset(0 as ::core::ffi::c_int as isize))
        .ptr as *mut *mut ::core::ffi::c_char);
    let mut mods: EcsScriptKeyboardEvent = EcsScriptKeyboardEvent {
        key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        down: false,
        repeat: false,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        id: 0,
    };
    let mut key: [::core::ffi::c_char; 8] = [0; 8];
    while !ptr.is_null()
        && *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
    {
        let mut len: int32_t = 1 as int32_t;
        let mut ch: ::core::ffi::c_uchar = *ptr.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar;
        if ch as ::core::ffi::c_int >= 0xf0 as ::core::ffi::c_int {
            len = 4 as ::core::ffi::c_int as int32_t;
        } else if ch as ::core::ffi::c_int >= 0xe0 as ::core::ffi::c_int {
            len = 3 as ::core::ffi::c_int as int32_t;
        } else if ch as ::core::ffi::c_int >= 0xc0 as ::core::ffi::c_int {
            len = 2 as ::core::ffi::c_int as int32_t;
        }
        let mut i: int32_t = 0;
        i = 1 as ::core::ffi::c_int as int32_t;
        while i < len {
            if *ptr.offset(i as isize) == 0 {
                len = i;
                break;
            } else {
                i += 1;
            }
        }
        if ch as ::core::ffi::c_int == '\n' as i32 {
            strcpy(
                &raw mut key as *mut ::core::ffi::c_char,
                b"Enter\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else if ch as ::core::ffi::c_int == '\t' as i32 {
            strcpy(
                &raw mut key as *mut ::core::ffi::c_char,
                b"Tab\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            memcpy(
                &raw mut key as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                ptr as *const ::core::ffi::c_void,
                len as size_t,
            );
            key[len as usize] = '\0' as i32 as ::core::ffi::c_char;
        }
        flecs_command_key_emit(
            (*ctx).world,
            &raw mut mods,
            &raw mut key as *mut ::core::ffi::c_char,
            true_0 != 0,
            (*result).ptr as *mut ecs_script_event_result_t,
        );
        flecs_command_key_emit(
            (*ctx).world,
            &raw mut mods,
            &raw mut key as *mut ::core::ffi::c_char,
            false_0 != 0,
            (*result).ptr as *mut ecs_script_event_result_t,
        );
        ptr = ptr.offset(len as isize);
    }
}
unsafe extern "C" fn flecs_command_mouse_event(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut evt: *const EcsScriptMouseEvent = (*argv
        .offset(0 as ::core::ffi::c_int as isize))
        .ptr as *const EcsScriptMouseEvent;
    if (*evt).target != 0 && !flecs_command_check_alive(ctx, (*evt).target) {
        return;
    }
    flecs_command_mouse_emit(
        (*ctx).world,
        evt,
        (*result).ptr as *mut ecs_script_event_result_t,
    );
}
unsafe extern "C" fn flecs_command_keyboard_event(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut evt: *mut EcsScriptKeyboardEvent = (*argv
        .offset(0 as ::core::ffi::c_int as isize))
        .ptr as *mut EcsScriptKeyboardEvent;
    let mut r: *mut ecs_script_event_result_t = (*result).ptr
        as *mut ecs_script_event_result_t;
    *r = ecs_script_keyboard_event((*ctx).world, evt);
    ecs_os_api
        .free_
        .expect("non-null function pointer")((*evt).key as *mut ::core::ffi::c_void);
    (*evt).key = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_command_listeners(
    mut ctx: *const ecs_function_ctx_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
    mut result: *mut ecs_value_t,
) {
    let mut e: ecs_entity_t = *((*argv.offset(0 as ::core::ffi::c_int as isize)).ptr
        as *mut ecs_entity_t);
    if !flecs_command_check_alive(ctx, e) {
        return;
    }
    let mut kinds: [*const ::core::ffi::c_char; 32] = [::core::ptr::null::<
        ::core::ffi::c_char,
    >(); 32];
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_script_event_listeners(
        (*ctx).world,
        e,
        &raw mut kinds as *mut *const ::core::ffi::c_char,
        32 as int32_t,
    );
    if count > 32 as int32_t {
        count = 32 as ::core::ffi::c_int as int32_t;
    }
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let ref mut fresh0 = *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            (*result).ptr as *mut ecs_vec_t,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
        ) as *mut *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize);
        *fresh0 = ecs_os_strdup_(kinds[i as usize]);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_command_input_import(
    mut world: *mut ecs_world_t,
    mut scope: ecs_entity_t,
) {
    let mut string_t: ecs_entity_t = FLECS_IDecs_string_tID_;
    let mut entity_t: ecs_entity_t = FLECS_IDecs_entity_tID_;
    let mut f32_t: ecs_entity_t = FLECS_IDecs_f32_tID_;
    let mut event_result: ecs_entity_t = FLECS_IDecs_script_event_result_tID_;
    let mut button_brief: *const ::core::ffi::c_char = b"Button: [mod+]*(left|middle|right), where mod is ctrl, shift, alt or meta (default: left)\0"
        as *const u8 as *const ::core::ffi::c_char;
    let mut key_brief: *const ::core::ffi::c_char = b"Key: [mod+]*<KeyboardEvent.key>, where mod is ctrl, shift, alt or meta\0"
        as *const u8 as *const ::core::ffi::c_char;
    let mut string_vec: ecs_entity_t = flecs_script_vector_type(world, string_t);
    let mut commands: [flecs_command_desc_t; 16] = [
        flecs_command_desc_t {
            name: b"focus\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_focus
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: entity_t,
            brief: b"Get or set the focus\0" as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: entity_t,
                    optional: true_0 != 0,
                    brief: b"Entity to focus, 0 to clear\0" as *const u8
                        as *const ::core::ffi::c_char,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"blur\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_blur
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: 0 as ecs_entity_t,
            brief: b"Clear the focus\0" as *const u8 as *const ::core::ffi::c_char,
            params: [ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            }; 4],
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"pointer\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_pointer
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: FLECS_IDecs_shell_pointer_state_tID_,
            brief: b"Last mouse event and pressed entity\0" as *const u8
                as *const ::core::ffi::c_char,
            params: [ecs_script_parameter_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                optional: false,
                brief: ::core::ptr::null::<::core::ffi::c_char>(),
            }; 4],
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"move\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_move
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Move the pointer to an entity, keeps held buttons held\0"
                as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: entity_t,
                    optional: false_0 != 0,
                    brief: b"Entity under the pointer\0" as *const u8
                        as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: b"x\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: f32_t,
                    optional: true_0 != 0,
                    brief: b"X position relative to entity\0" as *const u8
                        as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: b"y\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: f32_t,
                    optional: true_0 != 0,
                    brief: b"Y position relative to entity\0" as *const u8
                        as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    type_0: 0,
                    optional: false,
                    brief: ::core::ptr::null::<::core::ffi::c_char>(),
                },
            ],
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"move_by\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_move_by
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Move the pointer, becomes a drag when buttons are held\0"
                as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"dx\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: f32_t,
                    optional: false_0 != 0,
                    brief: b"Horizontal movement\0" as *const u8
                        as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: b"dy\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: f32_t,
                    optional: false_0 != 0,
                    brief: b"Vertical movement\0" as *const u8
                        as *const ::core::ffi::c_char,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"press\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_press
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Press a mouse button\0" as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: entity_t,
                    optional: false_0 != 0,
                    brief: b"Entity to press\0" as *const u8
                        as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: b"button\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: string_t,
                    optional: true_0 != 0,
                    brief: button_brief,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"release\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_release
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Release the held mouse buttons\0" as *const u8
                as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: entity_t,
                    optional: true_0 != 0,
                    brief: b"Entity under the pointer (default: current target)\0"
                        as *const u8 as *const ::core::ffi::c_char,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"click\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_click
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Click an entity\0" as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: entity_t,
                    optional: false_0 != 0,
                    brief: b"Entity to click\0" as *const u8
                        as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: b"button\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: string_t,
                    optional: true_0 != 0,
                    brief: button_brief,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"drag\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_drag
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Press, move and release\0" as *const u8
                as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: entity_t,
                    optional: false_0 != 0,
                    brief: b"Entity to drag\0" as *const u8 as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: b"dx\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: f32_t,
                    optional: false_0 != 0,
                    brief: b"Horizontal movement\0" as *const u8
                        as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: b"dy\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: f32_t,
                    optional: false_0 != 0,
                    brief: b"Vertical movement\0" as *const u8
                        as *const ::core::ffi::c_char,
                },
                ecs_script_parameter_t {
                    name: b"button\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: string_t,
                    optional: true_0 != 0,
                    brief: button_brief,
                },
            ],
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_key
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Press and release a key\0" as *const u8
                as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: string_t,
                    optional: false_0 != 0,
                    brief: key_brief,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"key_down\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_key
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Press a key\0" as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: string_t,
                    optional: false_0 != 0,
                    brief: key_brief,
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
            ctx: 1 as ::core::ffi::c_int as *mut ::core::ffi::c_void,
        },
        flecs_command_desc_t {
            name: b"key_up\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_key
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Release a key\0" as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: string_t,
                    optional: false_0 != 0,
                    brief: key_brief,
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
            ctx: 2 as ::core::ffi::c_int as *mut ::core::ffi::c_void,
        },
        flecs_command_desc_t {
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_type
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Press and release a key for each character\0" as *const u8
                as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"text\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: string_t,
                    optional: false_0 != 0,
                    brief: b"Text to type\0" as *const u8 as *const ::core::ffi::c_char,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"mouse_event\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_mouse_event
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Emit a mouse event\0" as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"event\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: FLECS_IDEcsScriptMouseEventID_,
                    optional: false_0 != 0,
                    brief: b"Mouse event\0" as *const u8 as *const ::core::ffi::c_char,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"keyboard_event\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_keyboard_event
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: event_result,
            brief: b"Emit a keyboard event\0" as *const u8 as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"event\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: FLECS_IDEcsScriptKeyboardEventID_,
                    optional: false_0 != 0,
                    brief: b"Keyboard event\0" as *const u8 as *const ::core::ffi::c_char,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        flecs_command_desc_t {
            name: b"listeners\0" as *const u8 as *const ::core::ffi::c_char,
            callback: Some(
                flecs_command_listeners
                    as unsafe extern "C" fn(
                        *const ecs_function_ctx_t,
                        int32_t,
                        *const ecs_value_t,
                        *mut ecs_value_t,
                    ) -> (),
            ),
            return_type: string_vec,
            brief: b"Kinds of events that scripts wait for on an entity\0" as *const u8
                as *const ::core::ffi::c_char,
            params: [
                ecs_script_parameter_t {
                    name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0: entity_t,
                    optional: false_0 != 0,
                    brief: b"Entity\0" as *const u8 as *const ::core::ffi::c_char,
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
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
    ];
    flecs_command_register(
        world,
        scope,
        &raw mut commands as *mut flecs_command_desc_t,
        ::core::mem::size_of::<[flecs_command_desc_t; 16]>() as int32_t
            / ::core::mem::size_of::<flecs_command_desc_t>() as int32_t,
    );
}

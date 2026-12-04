use ::c2rust_bitfields;
extern "C" {
    pub type ecs_script_runtime_t;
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
    fn ecs_vec_fini(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    );
    fn ecs_vec_reset(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ecs_vec_t;
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_remove_last(vec: *mut ecs_vec_t);
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_vec_last(vec: *const ecs_vec_t, size: ecs_size_t) -> *mut ::core::ffi::c_void;
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_ensure(map: *mut ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_clear(map: *mut ecs_map_t);
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_time_measure(start: *mut ecs_time_t) -> ::core::ffi::c_double;
    fn flecs_default_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_commands_end(world: *mut ecs_world_t, stage: *mut ecs_stage_t) -> bool;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static FLECS_IDEcsPolyID_: ecs_entity_t;
    static EcsSystem: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsName: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsDependsOn: ecs_entity_t;
    static EcsDisabled: ecs_entity_t;
    static EcsEmpty: ecs_entity_t;
    static FLECS_IDEcsPipelineID_: ecs_entity_t;
    static EcsOnStart: ecs_entity_t;
    static EcsPreFrame: ecs_entity_t;
    static EcsOnLoad: ecs_entity_t;
    static EcsPostLoad: ecs_entity_t;
    static EcsPreUpdate: ecs_entity_t;
    static EcsOnUpdate: ecs_entity_t;
    static EcsOnValidate: ecs_entity_t;
    static EcsPostUpdate: ecs_entity_t;
    static EcsPreStore: ecs_entity_t;
    static EcsOnStore: ecs_entity_t;
    static EcsPostFrame: ecs_entity_t;
    static EcsPhase: ecs_entity_t;
    fn ecs_atfini(
        world: *mut ecs_world_t,
        action: ecs_fini_action_t,
        ctx: *mut ::core::ffi::c_void,
    );
    fn ecs_readonly_begin(world: *mut ecs_world_t, multi_threaded: bool) -> bool;
    fn ecs_readonly_end(world: *mut ecs_world_t);
    fn ecs_get_stage_count(world: *const ecs_world_t) -> int32_t;
    fn ecs_get_stage(world: *const ecs_world_t, stage_id: int32_t) -> *mut ecs_world_t;
    fn ecs_stage_get_id(world: *const ecs_world_t) -> int32_t;
    fn ecs_run_aperiodic(world: *mut ecs_world_t, flags: ecs_flags32_t);
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_new(world: *mut ecs_world_t) -> ecs_entity_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_set_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
        ptr: *const ::core::ffi::c_void,
    );
    fn ecs_make_alive(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_set_name(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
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
    fn ecs_get_scope(world: *const ecs_world_t) -> ecs_entity_t;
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
    fn ecs_id_match(component: ecs_id_t, pattern: ecs_id_t) -> bool;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_term_match_this(term: *const ecs_term_t) -> bool;
    fn ecs_term_match_0(term: *const ecs_term_t) -> bool;
    fn ecs_query_init(
        world: *mut ecs_world_t,
        desc: *const ecs_query_desc_t,
    ) -> *mut ecs_query_t;
    fn ecs_query_update(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        desc: *const ecs_query_desc_t,
    ) -> *mut ecs_query_t;
    fn ecs_query_fini(query: *mut ecs_query_t);
    fn ecs_query_iter(
        world: *const ecs_world_t,
        query: *const ecs_query_t,
    ) -> ecs_iter_t;
    fn ecs_query_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_query_match_count(query: *const ecs_query_t) -> int32_t;
    fn ecs_iter_fini(it: *mut ecs_iter_t);
    fn ecs_table_get_type_index(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
    ) -> int32_t;
    fn ecs_table_get_column_index(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
    ) -> int32_t;
    fn ecs_table_get_column(
        table: *const ecs_table_t,
        index: int32_t,
        offset: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_log_push_(level: int32_t);
    fn ecs_log_pop_(level: int32_t);
    fn ecs_log_(
        level: int32_t,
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
    fn ecs_frame_begin(
        world: *mut ecs_world_t,
        delta_time: ::core::ffi::c_float,
    ) -> ::core::ffi::c_float;
    fn ecs_frame_end(world: *mut ecs_world_t);
    fn ecs_set_threads(world: *mut ecs_world_t, threads: int32_t);
    fn ecs_using_task_threads(world: *mut ecs_world_t) -> bool;
    fn FlecsSystemImport(world: *mut ecs_world_t);
    static FLECS_IDEcsDocDescriptionID_: ecs_entity_t;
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
    fn flecs_commands_grow(stage: *mut ecs_stage_t);
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_workers_progress(
        world: *mut ecs_world_t,
        pq: *mut ecs_pipeline_state_t,
        delta_time: ::core::ffi::c_float,
    );
    fn flecs_create_worker_threads(world: *mut ecs_world_t);
    fn flecs_join_worker_threads(world: *mut ecs_world_t);
    fn flecs_signal_workers(world: *mut ecs_world_t);
    fn flecs_wait_for_sync(world: *mut ecs_world_t);
    fn flecs_entity_compare(
        e1: ecs_entity_t,
        ptr1: *const ::core::ffi::c_void,
        e2: ecs_entity_t,
        ptr2: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_run_system(
        world: *mut ecs_world_t,
        stage: *mut ecs_stage_t,
        system: ecs_entity_t,
        system_data: *mut ecs_system_t,
        stage_current: int32_t,
        stage_count: int32_t,
        delta_time: ::core::ffi::c_float,
        param: *mut ::core::ffi::c_void,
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
pub struct ecs_stage_allocators_t {
    pub iter_stack: ecs_stack_t,
    pub cmd_entry_chunk: ecs_block_allocator_t,
    pub query_impl: ecs_block_allocator_t,
    pub query_cache: ecs_block_allocator_t,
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
    pub parent: C2RustUnnamed_0,
    pub name_column: int16_t,
    pub doc_name_column: int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub world: *mut ecs_world_t,
    pub id: ecs_entity_t,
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
    pub iter: C2RustUnnamed_1,
    pub entity_iter: *mut ::core::ffi::c_void,
    pub stack_cursor: *mut ecs_stack_cursor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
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
pub struct ecs_table_cache_t {
    pub index: ecs_map_t,
    pub records: ecs_vec_t,
    pub queryable_count: int32_t,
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
pub type ecs_run_action_t = Option<unsafe extern "C" fn(*mut ecs_iter_t) -> ()>;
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
pub type ecs_order_by_action_t = Option<
    unsafe extern "C" fn(
        ecs_entity_t,
        *const ::core::ffi::c_void,
        ecs_entity_t,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_sort_table_action_t = Option<
    unsafe extern "C" fn(
        *mut ecs_world_t,
        *mut ecs_table_t,
        *mut ecs_entity_t,
        *mut ::core::ffi::c_void,
        int32_t,
        int32_t,
        int32_t,
        ecs_order_by_action_t,
    ) -> (),
>;
pub type ecs_group_by_action_t = Option<
    unsafe extern "C" fn(
        *mut ecs_world_t,
        *mut ecs_table_t,
        ecs_id_t,
        *mut ::core::ffi::c_void,
    ) -> uint64_t,
>;
pub type ecs_group_create_action_t = Option<
    unsafe extern "C" fn(
        *mut ecs_world_t,
        uint64_t,
        *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void,
>;
pub type ecs_group_delete_action_t = Option<
    unsafe extern "C" fn(
        *mut ecs_world_t,
        uint64_t,
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type ecs_module_action_t = Option<unsafe extern "C" fn(*mut ecs_world_t) -> ()>;
pub type ecs_fini_action_t = Option<
    unsafe extern "C" fn(*mut ecs_world_t, *mut ::core::ffi::c_void) -> (),
>;
pub type flecs_poly_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type ecs_inout_kind_t = ::core::ffi::c_uint;
pub const EcsOut: ecs_inout_kind_t = 5;
pub const EcsIn: ecs_inout_kind_t = 4;
pub const EcsInOut: ecs_inout_kind_t = 3;
pub const EcsInOutFilter: ecs_inout_kind_t = 2;
pub const EcsInOutNone: ecs_inout_kind_t = 1;
pub const EcsInOutDefault: ecs_inout_kind_t = 0;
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
pub struct ecs_query_desc_t {
    pub _canary: int32_t,
    pub terms: [ecs_term_t; 32],
    pub expr: *const ::core::ffi::c_char,
    pub cache_kind: ecs_query_cache_kind_t,
    pub flags: ecs_flags32_t,
    pub order_by_callback: ecs_order_by_action_t,
    pub order_by_table_callback: ecs_sort_table_action_t,
    pub order_by: ecs_entity_t,
    pub group_by: ecs_id_t,
    pub group_by_callback: ecs_group_by_action_t,
    pub on_group_create: ecs_group_create_action_t,
    pub on_group_delete: ecs_group_delete_action_t,
    pub group_by_ctx: *mut ::core::ffi::c_void,
    pub group_by_ctx_free: ecs_ctx_free_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub binding_ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub binding_ctx_free: ecs_ctx_free_t,
    pub entity: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPoly {
    pub poly: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_pipeline_desc_t {
    pub entity: ecs_entity_t,
    pub query: ecs_query_desc_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPipeline {
    pub state: *mut ecs_pipeline_state_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_system_t {
    pub hdr: ecs_header_t,
    pub run: ecs_run_action_t,
    pub action: ecs_iter_action_t,
    pub query: *mut ecs_query_t,
    pub group_id: uint64_t,
    pub group_id_set: bool,
    pub tick_source: ecs_entity_t,
    pub multi_threaded: bool,
    pub immediate: bool,
    pub name: *const ::core::ffi::c_char,
    pub ctx: *mut ::core::ffi::c_void,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx_free: ecs_ctx_free_t,
    pub time_spent: ::core::ffi::c_float,
    pub time_passed: ::core::ffi::c_float,
    pub last_frame: int64_t,
    pub dtor: flecs_poly_dtor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsDocDescription {
    pub value: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_write_state_t {
    pub write_barrier: bool,
    pub ids: ecs_map_t,
    pub wildcard_ids: ecs_map_t,
}
pub const WriteStateToStage: ecs_write_kind_t = 1;
pub type ecs_write_kind_t = ::core::ffi::c_uint;
pub const WriteStateNone: ecs_write_kind_t = 0;
pub const EcsWorldMeasureSystemTime: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EcsSelf: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 63 as ::core::ffi::c_int;
pub const EcsUp: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 62 as ::core::ffi::c_int;
pub const EcsCascade: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 60 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[inline]
unsafe extern "C" fn flecs_commands_begin(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
) -> bool {
    if (*(*stage).cmd).next.is_null() {
        flecs_commands_grow(stage);
    }
    (*stage).cmd = (*(*stage).cmd).next as *mut ecs_commands_t;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_pipeline_state_free(
    mut world: *mut ecs_world_t,
    mut p: *mut ecs_pipeline_state_t,
) {
    if !p.is_null() {
        let mut a: *mut ecs_allocator_t = &raw mut (*world).allocator;
        ecs_vec_fini(
            a as *mut ecs_allocator_t,
            &raw mut (*p).ops,
            ::core::mem::size_of::<ecs_pipeline_op_t>() as ecs_size_t,
        );
        ecs_vec_fini(
            a as *mut ecs_allocator_t,
            &raw mut (*p).systems,
            ::core::mem::size_of::<*mut ecs_system_t>() as ecs_size_t,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(p as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn flecs_pipeline_free(mut p: *mut ecs_pipeline_state_t) {
    if !p.is_null() {
        let mut world: *mut ecs_world_t = (*(*p).query).world;
        if (*(*p).query).entity != 0 {
            ecs_delete(ecs_get_stage(world, 0 as int32_t), (*(*p).query).entity);
        } else {
            ecs_query_fini((*p).query);
        }
        flecs_pipeline_state_free(world, p);
    }
}
unsafe extern "C" fn EcsPipeline_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsPipeline = (_dst_ptr as *mut EcsPipeline).offset(i as isize)
            as *mut EcsPipeline;
        let mut src: *mut EcsPipeline = (_src_ptr as *mut EcsPipeline).offset(i as isize)
            as *mut EcsPipeline;
        flecs_pipeline_free((*dst).state);
        (*dst).state = (*src).state;
        (*src).state = ::core::ptr::null_mut::<ecs_pipeline_state_t>();
        i += 1;
    }
}
unsafe extern "C" fn EcsPipeline_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsPipeline = (_ptr as *mut EcsPipeline).offset(i as isize)
            as *mut EcsPipeline;
        flecs_pipeline_free((*ptr).state);
        i += 1;
    }
}
unsafe extern "C" fn flecs_pipeline_get_write_state(
    mut write_state: *mut ecs_write_state_t,
    mut id: ecs_id_t,
) -> ecs_write_kind_t {
    let mut result: ecs_write_kind_t = WriteStateNone;
    if (*write_state).write_barrier {
        return WriteStateToStage;
    }
    if id == EcsWildcard {
        if (if !(&raw mut (*write_state).ids).is_null() {
            (*write_state).ids.count() as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0
            || (if !(&raw mut (*write_state).wildcard_ids).is_null() {
                (*write_state).wildcard_ids.count() as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) != 0
        {
            return WriteStateToStage;
        }
    }
    if !ecs_id_is_wildcard(id) {
        if !ecs_map_get(&raw mut (*write_state).ids, id as ecs_map_key_t).is_null() {
            result = WriteStateToStage;
        }
    } else {
        let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*write_state).ids);
        while ecs_map_next(&raw mut it) {
            if ecs_id_match(
                *it.res.offset(0 as ::core::ffi::c_int as isize) as ecs_id_t,
                id,
            ) {
                return WriteStateToStage;
            }
        }
    }
    if if !(&raw mut (*write_state).wildcard_ids).is_null() {
        (*write_state).wildcard_ids.count() as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        let mut it_0: ecs_map_iter_t = ecs_map_iter(
            &raw mut (*write_state).wildcard_ids,
        );
        while ecs_map_next(&raw mut it_0) {
            if ecs_id_match(
                id,
                *it_0.res.offset(0 as ::core::ffi::c_int as isize) as ecs_id_t,
            ) {
                return WriteStateToStage;
            }
        }
    }
    return result;
}
unsafe extern "C" fn flecs_pipeline_set_write_state(
    mut write_state: *mut ecs_write_state_t,
    mut id: ecs_id_t,
) {
    if id == EcsWildcard {
        (*write_state).write_barrier = true_0 != 0;
        return;
    }
    let mut ids: *mut ecs_map_t = ::core::ptr::null_mut::<ecs_map_t>();
    if ecs_id_is_wildcard(id) {
        ids = &raw mut (*write_state).wildcard_ids;
    } else {
        ids = &raw mut (*write_state).ids;
    }
    *ecs_map_ensure(ids, id as ecs_map_key_t).offset(0 as ::core::ffi::c_int as isize) = true_0
        as ecs_map_val_t;
}
unsafe extern "C" fn flecs_pipeline_reset_write_state(
    mut write_state: *mut ecs_write_state_t,
) {
    ecs_map_clear(&raw mut (*write_state).ids);
    ecs_map_clear(&raw mut (*write_state).wildcard_ids);
    (*write_state).write_barrier = false_0 != 0;
}
unsafe extern "C" fn flecs_pipeline_check_term(
    mut world: *mut ecs_world_t,
    mut term: *mut ecs_term_t,
    mut is_active: bool,
    mut write_state: *mut ecs_write_state_t,
) -> bool {
    let mut src: *mut ecs_term_ref_t = &raw mut (*term).src;
    if (*term).inout as ::core::ffi::c_int == EcsInOutFilter as ::core::ffi::c_int {
        return false_0 != 0;
    }
    let mut id: ecs_id_t = (*term).id;
    let mut oper: int16_t = (*term).oper;
    let mut inout: int16_t = (*term).inout;
    let mut from_any: bool = ecs_term_match_0(term);
    let mut from_this: bool = ecs_term_match_this(term);
    let mut is_shared: bool = !from_any
        && (!from_this || (*src).id as ::core::ffi::c_ulonglong & EcsSelf == 0);
    let mut is_fixed_src: bool = !from_any && !from_this;
    let mut ws: ecs_write_kind_t = flecs_pipeline_get_write_state(write_state, id);
    if from_this as ::core::ffi::c_int != 0
        && ws as ::core::ffi::c_uint
            >= WriteStateToStage as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return true_0 != 0;
    }
    if inout as ::core::ffi::c_int == EcsInOutDefault as ::core::ffi::c_int {
        if from_any {
            return false_0 != 0
        } else if is_shared {
            inout = EcsIn as ::core::ffi::c_int as int16_t;
        } else {
            inout = EcsInOut as ::core::ffi::c_int as int16_t;
        }
    }
    if oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
        && inout as ::core::ffi::c_int == EcsOut as ::core::ffi::c_int
    {
        from_any = true_0 != 0;
    }
    if from_any as ::core::ffi::c_int != 0 || is_fixed_src as ::core::ffi::c_int != 0 {
        match inout as ::core::ffi::c_int {
            5 | 3 => {
                if is_active {
                    flecs_pipeline_set_write_state(write_state, id);
                }
            }
            0 | 1 | 2 | 4 | _ => {}
        }
        match inout as ::core::ffi::c_int {
            4 | 3 => {
                if ws as ::core::ffi::c_uint
                    == WriteStateToStage as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    return true_0 != 0;
                }
            }
            0 | 1 | 2 | 5 | _ => {}
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_pipeline_check_terms(
    mut world: *mut ecs_world_t,
    mut query: *mut ecs_query_t,
    mut is_active: bool,
    mut ws: *mut ecs_write_state_t,
) -> bool {
    let mut needs_merge: bool = false_0 != 0;
    let mut terms: *mut ecs_term_t = (*query).terms;
    let mut t: int32_t = 0;
    let mut term_count: int32_t = (*query).term_count as int32_t;
    t = 0 as ::core::ffi::c_int as int32_t;
    while t < term_count {
        let mut term: *mut ecs_term_t = terms.offset(t as isize) as *mut ecs_term_t;
        if ecs_term_match_this(term) {
            needs_merge = (needs_merge as ::core::ffi::c_int
                | flecs_pipeline_check_term(world, term, is_active, ws)
                    as ::core::ffi::c_int) as bool;
        }
        t += 1;
    }
    t = 0 as ::core::ffi::c_int as int32_t;
    while t < term_count {
        let mut term_0: *mut ecs_term_t = terms.offset(t as isize) as *mut ecs_term_t;
        if !ecs_term_match_this(term_0) {
            needs_merge = (needs_merge as ::core::ffi::c_int
                | flecs_pipeline_check_term(world, term_0, is_active, ws)
                    as ::core::ffi::c_int) as bool;
        }
        t += 1;
    }
    return needs_merge;
}
unsafe extern "C" fn flecs_pipeline_term_system(
    mut it: *mut ecs_iter_t,
) -> *mut EcsPoly {
    let mut index: int32_t = ecs_table_get_column_index(
        (*it).world,
        (*it).table,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsSystem as uint32_t as ecs_id_t),
    );
    if !(index != -(1 as int32_t)) {
        ecs_assert_log_(
            7 as int32_t,
            b"index != -1\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            257 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index != -(1 as int32_t) {} else {
            __assert_fail(
                b"index != -1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                257 as ::core::ffi::c_uint,
                b"EcsPoly *flecs_pipeline_term_system(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut poly: *mut EcsPoly = ecs_table_get_column((*it).table, index, (*it).offset)
        as *mut EcsPoly;
    if poly.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"poly != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            259 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !poly.is_null() {} else {
            __assert_fail(
                b"poly != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                259 as ::core::ffi::c_uint,
                b"EcsPoly *flecs_pipeline_term_system(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return poly;
}
unsafe extern "C" fn flecs_pipeline_build(
    mut world: *mut ecs_world_t,
    mut pq: *mut ecs_pipeline_state_t,
) -> bool {
    let mut it: ecs_iter_t = ecs_query_iter(world, (*pq).query);
    let mut new_match_count: int32_t = ecs_query_match_count((*pq).query);
    if (*pq).match_count == new_match_count {
        ecs_iter_fini(&raw mut it);
        return false_0 != 0;
    }
    (*world).info.pipeline_build_count_total += 1;
    (*pq).rebuild_count += 1;
    let mut a: *mut ecs_allocator_t = &raw mut (*world).allocator;
    let mut op: *mut ecs_pipeline_op_t = ::core::ptr::null_mut::<ecs_pipeline_op_t>();
    let mut ws: ecs_write_state_t = ecs_write_state_t {
        write_barrier: 0 as ::core::ffi::c_int != 0,
        ids: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        wildcard_ids: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
    };
    ecs_map_init(&raw mut ws.ids, a as *mut ecs_allocator_t);
    ecs_map_init(&raw mut ws.wildcard_ids, a as *mut ecs_allocator_t);
    ecs_vec_reset(
        a as *mut ecs_allocator_t,
        &raw mut (*pq).ops,
        ::core::mem::size_of::<ecs_pipeline_op_t>() as ecs_size_t,
    );
    ecs_vec_reset(
        a as *mut ecs_allocator_t,
        &raw mut (*pq).systems,
        ::core::mem::size_of::<*mut ecs_system_t>() as ecs_size_t,
    );
    let mut multi_threaded: bool = false_0 != 0;
    let mut immediate: bool = false_0 != 0;
    let mut first: bool = true_0 != 0;
    while ecs_query_next(&raw mut it) {
        let mut poly: *mut EcsPoly = flecs_pipeline_term_system(&raw mut it);
        let mut is_active: bool = ecs_table_get_type_index(
            world,
            it.table,
            EcsEmpty as ecs_id_t,
        ) == -(1 as int32_t);
        let mut i: int32_t = 0;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < it.count {
            if (*poly.offset(i as isize)).poly.is_null() {
                ecs_assert_log_(
                    2 as int32_t,
                    b"poly[i].poly != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    300 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !(*poly.offset(i as isize)).poly.is_null() {} else {
                    __assert_fail(
                        b"poly[i].poly != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        300 as ::core::ffi::c_uint,
                        b"_Bool flecs_pipeline_build(ecs_world_t *, ecs_pipeline_state_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut hdr: *const ecs_header_t = (*poly.offset(i as isize)).poly
                as *const ecs_header_t;
            let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
            if !((*hdr).type_0 == 0x65637383 as int32_t) {
                ecs_assert_log_(
                    2 as int32_t,
                    b"hdr->type == ecs_system_t_magic\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    300 as int32_t,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    type_name,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if (*hdr).type_0 == 0x65637383 as int32_t {} else {
                    __assert_fail(
                        b"hdr->type == (0x65637383)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        300 as ::core::ffi::c_uint,
                        b"_Bool flecs_pipeline_build(ecs_world_t *, ecs_pipeline_state_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut sys: *mut ecs_system_t = (*poly.offset(i as isize)).poly
                as *mut ecs_system_t;
            let mut q: *mut ecs_query_t = (*sys).query;
            let mut needs_merge: bool = false_0 != 0;
            needs_merge = flecs_pipeline_check_terms(world, q, is_active, &raw mut ws);
            if is_active {
                if first {
                    multi_threaded = (*sys).multi_threaded;
                    immediate = (*sys).immediate;
                    first = false_0 != 0;
                }
                if (*sys).multi_threaded as ::core::ffi::c_int
                    != multi_threaded as ::core::ffi::c_int
                {
                    needs_merge = true_0 != 0;
                    multi_threaded = (*sys).multi_threaded;
                }
                if (*sys).immediate as ::core::ffi::c_int
                    != immediate as ::core::ffi::c_int
                {
                    needs_merge = true_0 != 0;
                    immediate = (*sys).immediate;
                }
            }
            if immediate {
                needs_merge = true_0 != 0;
            }
            if needs_merge {
                flecs_pipeline_reset_write_state(&raw mut ws);
                if !op.is_null() && (*op).count != 0 {
                    op = ::core::ptr::null_mut::<ecs_pipeline_op_t>();
                }
                needs_merge = false_0 != 0;
                if is_active {
                    needs_merge = flecs_pipeline_check_terms(
                        world,
                        q,
                        true_0 != 0,
                        &raw mut ws,
                    );
                }
                if !(needs_merge as ::core::ffi::c_int == 0 as ::core::ffi::c_int) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"needs_merge == false\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        354 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_1: {
                    if needs_merge as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                    {} else {
                        __assert_fail(
                            b"needs_merge == 0\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            354 as ::core::ffi::c_uint,
                            b"_Bool flecs_pipeline_build(ecs_world_t *, ecs_pipeline_state_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
            }
            if op.is_null() {
                op = ecs_vec_append(
                    a as *mut ecs_allocator_t,
                    &raw mut (*pq).ops,
                    ::core::mem::size_of::<ecs_pipeline_op_t>() as ecs_size_t,
                ) as *mut ecs_pipeline_op_t;
                (*op).offset = ecs_vec_count(&raw mut (*pq).systems);
                (*op).count = 0 as ::core::ffi::c_int as int32_t;
                (*op).multi_threaded = false_0 != 0;
                (*op).immediate = false_0 != 0;
                (*op).time_spent = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
                (*op).commands_enqueued = 0 as int64_t;
            }
            if is_active {
                let ref mut fresh16 = *(ecs_vec_append(
                    a as *mut ecs_allocator_t,
                    &raw mut (*pq).systems,
                    ::core::mem::size_of::<*mut ecs_system_t>() as ecs_size_t,
                ) as *mut *mut ecs_system_t)
                    .offset(0 as ::core::ffi::c_int as isize);
                *fresh16 = sys;
                if (*op).count == 0 {
                    (*op).multi_threaded = multi_threaded;
                    (*op).immediate = immediate;
                }
                (*op).count += 1;
            }
            i += 1;
        }
    }
    if !op.is_null() && (*op).count == 0
        && ecs_vec_count(&raw mut (*pq).ops) > 1 as int32_t
    {
        ecs_vec_remove_last(&raw mut (*pq).ops);
    }
    ecs_map_fini(&raw mut ws.ids);
    ecs_map_fini(&raw mut ws.wildcard_ids);
    op = ecs_vec_first(&raw mut (*pq).ops) as *mut ecs_pipeline_op_t;
    if op.is_null() {
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            391 as int32_t,
            b"#[green]pipeline#[reset] is empty\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return true_0 != 0;
    } else {
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            395 as int32_t,
            b"#[bold]pipeline rebuild\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_log_push_(1 as int32_t);
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            399 as int32_t,
            b"#[green]schedule#[reset]: threading: %d, staging: %d:\0" as *const u8
                as *const ::core::ffi::c_char,
            (*op).multi_threaded as ::core::ffi::c_int,
            !(*op).immediate as ::core::ffi::c_int,
        );
        ecs_log_push_(1 as int32_t);
        let mut i_0: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw mut (*pq).systems);
        let mut op_index: int32_t = 0 as int32_t;
        let mut ran_since_merge: int32_t = 0 as int32_t;
        let mut systems: *mut *mut ecs_system_t = ecs_vec_first(&raw mut (*pq).systems)
            as *mut *mut ecs_system_t;
        i_0 = 0 as ::core::ffi::c_int as int32_t;
        while i_0 < count {
            let mut sys_0: *mut ecs_system_t = *systems.offset(i_0 as isize);
            let mut system: ecs_entity_t = (*(*sys_0).query).entity;
            if !(system != 0 as ecs_entity_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"system != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    408 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_2: {
                if system != 0 as ecs_entity_t {} else {
                    __assert_fail(
                        b"system != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        408 as ::core::ffi::c_uint,
                        b"_Bool flecs_pipeline_build(ecs_world_t *, ecs_pipeline_state_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                system,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            let mut doc_name: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut doc_name_id: *const EcsDocDescription = ecs_get_id(
                world,
                system,
                ECS_PAIR
                    | (FLECS_IDEcsDocDescriptionID_ << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsName as uint32_t as ecs_id_t),
            ) as *const EcsDocDescription;
            if !doc_name_id.is_null() {
                doc_name = (*doc_name_id).value;
            }
            if !doc_name.is_null() {
                ecs_log_(
                    1 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    422 as int32_t,
                    b"#[green]system#[reset] %s (%s)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    path,
                    doc_name,
                );
            } else {
                ecs_log_(
                    1 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    424 as int32_t,
                    b"#[green]system#[reset] %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    path,
                );
            }
            ecs_os_api
                .free_
                .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
            if !((*op.offset(op_index as isize)).offset + ran_since_merge == i_0) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"op[op_index].offset + ran_since_merge == i\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    431 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if (*op.offset(op_index as isize)).offset + ran_since_merge == i_0
                {} else {
                    __assert_fail(
                        b"op[op_index].offset + ran_since_merge == i\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        431 as ::core::ffi::c_uint,
                        b"_Bool flecs_pipeline_build(ecs_world_t *, ecs_pipeline_state_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            ran_since_merge += 1;
            if ran_since_merge == (*op.offset(op_index as isize)).count {
                ecs_log_(
                    1 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    435 as int32_t,
                    b"#[magenta]merge#[reset]\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_log_pop_(1 as int32_t);
                ran_since_merge = 0 as ::core::ffi::c_int as int32_t;
                op_index += 1;
                if op_index < ecs_vec_count(&raw mut (*pq).ops) {
                    ecs_log_(
                        1 as int32_t,
                        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        444 as int32_t,
                        b"#[green]schedule#[reset]: threading: %d, staging: %d:\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*op.offset(op_index as isize)).multi_threaded
                            as ::core::ffi::c_int,
                        !(*op.offset(op_index as isize)).immediate as ::core::ffi::c_int,
                    );
                }
                ecs_log_push_(1 as int32_t);
            }
            if (*sys_0).last_frame == (*world).info.frame_count_total + 1 as int64_t {
                if op_index < ecs_vec_count(&raw mut (*pq).ops) {
                    (*pq).cur_op = op.offset(op_index as isize)
                        as *mut ecs_pipeline_op_t;
                    (*pq).cur_i = i_0;
                } else {
                    (*pq).cur_op = ::core::ptr::null_mut::<ecs_pipeline_op_t>();
                    (*pq).cur_i = 0 as ::core::ffi::c_int as int32_t;
                }
            }
            i_0 += 1;
        }
        ecs_log_pop_(1 as int32_t);
        ecs_log_pop_(1 as int32_t);
    }
    (*pq).match_count = new_match_count;
    if ecs_vec_count(&raw mut (*pq).ops) != 0 {
        if !((*pq).cur_op
            <= ecs_vec_last(
                &raw mut (*pq).ops,
                ::core::mem::size_of::<ecs_pipeline_op_t>() as ecs_size_t,
            ) as *mut ecs_pipeline_op_t)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"(pq->cur_op <= ecs_vec_last_t(&pq->ops, ecs_pipeline_op_t))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                469 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if (*pq).cur_op
                <= ecs_vec_last(
                    &raw mut (*pq).ops,
                    ::core::mem::size_of::<ecs_pipeline_op_t>() as ecs_size_t,
                ) as *mut ecs_pipeline_op_t
            {} else {
                __assert_fail(
                    b"(pq->cur_op <= ((ecs_pipeline_op_t*)(ecs_vec_last(&pq->ops, ((ecs_size_t)(sizeof(ecs_pipeline_op_t)))))))\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    469 as ::core::ffi::c_uint,
                    b"_Bool flecs_pipeline_build(ecs_world_t *, ecs_pipeline_state_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_pipeline_next_system(mut pq: *mut ecs_pipeline_state_t) {
    if (*pq).cur_op.is_null() {
        return;
    }
    (*pq).cur_i += 1;
    if (*pq).cur_i >= (*(*pq).cur_op).offset + (*(*pq).cur_op).count {
        (*pq).cur_op = (*pq).cur_op.offset(1);
        if (*pq).cur_op
            > ecs_vec_last(
                &raw mut (*pq).ops,
                ::core::mem::size_of::<ecs_pipeline_op_t>() as ecs_size_t,
            ) as *mut ecs_pipeline_op_t
        {
            (*pq).cur_op = ::core::ptr::null_mut::<ecs_pipeline_op_t>();
        }
    }
}
unsafe extern "C" fn flecs_pipeline_update(
    mut world: *mut ecs_world_t,
    mut pq: *mut ecs_pipeline_state_t,
    mut start_of_frame: bool,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            496 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                496 as ::core::ffi::c_uint,
                b"_Bool flecs_pipeline_update(ecs_world_t *, ecs_pipeline_state_t *, _Bool)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            496 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                496 as ::core::ffi::c_uint,
                b"_Bool flecs_pipeline_update(ecs_world_t *, ecs_pipeline_state_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldReadonly)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            498 as int32_t,
            b"cannot update pipeline while world is in readonly mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int == 0
        {} else {
            __assert_fail(
                b"!(world->flags & (1u << 1))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                498 as ::core::ffi::c_uint,
                b"_Bool flecs_pipeline_update(ecs_world_t *, ecs_pipeline_state_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if start_of_frame {
        ecs_run_aperiodic(world, 0 as ecs_flags32_t);
    }
    if pq.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pq != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            507 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !pq.is_null() {} else {
            __assert_fail(
                b"pq != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                507 as ::core::ffi::c_uint,
                b"_Bool flecs_pipeline_update(ecs_world_t *, ecs_pipeline_state_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*pq).query.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pq->query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            508 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !(*pq).query.is_null() {} else {
            __assert_fail(
                b"pq->query != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                508 as ::core::ffi::c_uint,
                b"_Bool flecs_pipeline_update(ecs_world_t *, ecs_pipeline_state_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut rebuilt: bool = flecs_pipeline_build(world, pq);
    if start_of_frame {
        (*pq).cur_op = ecs_vec_first(&raw mut (*pq).ops) as *mut ecs_pipeline_op_t;
        (*pq).cur_i = 0 as ::core::ffi::c_int as int32_t;
    } else {
        flecs_pipeline_next_system(pq);
    }
    return rebuilt;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_run_pipeline(
    mut world: *mut ecs_world_t,
    mut pipeline: ecs_entity_t,
    mut delta_time: ::core::ffi::c_float,
) {
    if pipeline == 0 {
        pipeline = (*world).pipeline;
    }
    if ecs_using_task_threads(world) {
        flecs_create_worker_threads(world);
    }
    let mut p: *mut EcsPipeline = ecs_get_id(
        world,
        pipeline,
        FLECS_IDEcsPipelineID_ as ecs_id_t,
    ) as *const EcsPipeline as uintptr_t as *mut EcsPipeline;
    flecs_workers_progress(world, (*p).state, delta_time);
    if ecs_using_task_threads(world) {
        flecs_join_worker_threads(world);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_run_pipeline_ops(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut stage_index: int32_t,
    mut stage_count: int32_t,
    mut delta_time: ::core::ffi::c_float,
) -> int32_t {
    let mut pq: *mut ecs_pipeline_state_t = (*world).pq;
    let mut op: *mut ecs_pipeline_op_t = (*pq).cur_op;
    let mut i: int32_t = (*pq).cur_i;
    if !(stage_index == 0 || (*op).multi_threaded as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            7 as int32_t,
            b"!stage_index || op->multi_threaded\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            556 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if stage_index == 0 || (*op).multi_threaded as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"!stage_index || op->multi_threaded\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                556 as ::core::ffi::c_uint,
                b"int32_t flecs_run_pipeline_ops(ecs_world_t *, ecs_stage_t *, int32_t, int32_t, float)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut systems: *mut *mut ecs_system_t = ecs_vec_first(&raw mut (*pq).systems)
        as *mut *mut ecs_system_t;
    let mut end: int32_t = (*op).offset + (*op).count;
    let mut s: *mut ecs_stage_t = if (*op).immediate as ::core::ffi::c_int != 0 {
        ::core::ptr::null_mut::<ecs_stage_t>()
    } else {
        stage
    };
    while i < end {
        let mut sys: *mut ecs_system_t = *systems.offset(i as isize);
        if stage_index == 0 as int32_t {
            (*sys).last_frame = (*world).info.frame_count_total + 1 as int64_t;
        }
        flecs_run_system(
            world,
            s,
            (*(*sys).query).entity,
            sys,
            stage_index,
            stage_count,
            delta_time,
            NULL,
        );
        (*world).info.systems_ran_total += 1;
        i += 1;
    }
    return i - 1 as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_run_pipeline(
    mut world: *mut ecs_world_t,
    mut pq: *mut ecs_pipeline_state_t,
    mut delta_time: ::core::ffi::c_float,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            586 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                586 as ::core::ffi::c_uint,
                b"void flecs_run_pipeline(ecs_world_t *, ecs_pipeline_state_t *, float)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if pq.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pq != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            587 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !pq.is_null() {} else {
            __assert_fail(
                b"pq != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                587 as ::core::ffi::c_uint,
                b"void flecs_run_pipeline(ecs_world_t *, ecs_pipeline_state_t *, float)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*pq).query.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pq->query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            588 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(*pq).query.is_null() {} else {
            __assert_fail(
                b"pq->query != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                588 as ::core::ffi::c_uint,
                b"void flecs_run_pipeline(ecs_world_t *, ecs_pipeline_state_t *, float)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            589 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                589 as ::core::ffi::c_uint,
                b"void flecs_run_pipeline(ecs_world_t *, ecs_pipeline_state_t *, float)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637373 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_stage_t_magic\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            589 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*hdr).type_0 == 0x65637373 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637373)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                589 as ::core::ffi::c_uint,
                b"void flecs_run_pipeline(ecs_world_t *, ecs_pipeline_state_t *, float)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut stage_index: int32_t = ecs_stage_get_id((*stage).thread_ctx);
    let mut stage_count: int32_t = ecs_get_stage_count(world);
    let mut multi_threaded: bool = (*world).worker_cond != 0 as ecs_os_cond_t;
    if stage_index != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!stage_index\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            597 as int32_t,
            b"cannot run pipeline on stage\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if stage_index == 0 {} else {
            __assert_fail(
                b"!stage_index\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                597 as ::core::ffi::c_uint,
                b"void flecs_run_pipeline(ecs_world_t *, ecs_pipeline_state_t *, float)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*world).pq = pq;
    flecs_pipeline_update(world, pq, true_0 != 0);
    while !(*pq).cur_op.is_null() {
        if (*pq).cur_i == ecs_vec_count(&raw mut (*pq).systems) {
            flecs_pipeline_update(world, pq, false_0 != 0);
        } else {
            let mut immediate: bool = (*(*pq).cur_op).immediate;
            let mut op_multi_threaded: bool = multi_threaded as ::core::ffi::c_int != 0
                && (*(*pq).cur_op).multi_threaded as ::core::ffi::c_int != 0;
            (*pq).immediate = immediate;
            if !immediate {
                ecs_readonly_begin(world, multi_threaded);
            } else {
                flecs_commands_begin(world, stage);
            }
            if op_multi_threaded as ::core::ffi::c_int != 0 {
                (*world).flags = ((*world).flags as ::core::ffi::c_uint
                    | (1 as ::core::ffi::c_uint) << 7 as ::core::ffi::c_int)
                    as ecs_flags32_t;
            } else {
                (*world).flags = ((*world).flags as ::core::ffi::c_uint
                    & !((1 as ::core::ffi::c_uint) << 7 as ::core::ffi::c_int))
                    as ecs_flags32_t;
            };
            if !((*world).workers_waiting == 0 as int32_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"world->workers_waiting == 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    625 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if (*world).workers_waiting == 0 as int32_t {} else {
                    __assert_fail(
                        b"world->workers_waiting == 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        625 as ::core::ffi::c_uint,
                        b"void flecs_run_pipeline(ecs_world_t *, ecs_pipeline_state_t *, float)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if op_multi_threaded {
                flecs_signal_workers(world);
            }
            let mut st: ecs_time_t = ecs_time_t {
                sec: 0 as uint32_t,
                nanosec: 0,
            };
            let mut measure_time: bool = (*world).flags
                & EcsWorldMeasureSystemTime as ecs_flags32_t != 0;
            if measure_time {
                ecs_time_measure(&raw mut st);
            }
            let i: int32_t = flecs_run_pipeline_ops(
                world,
                stage,
                stage_index,
                stage_count,
                delta_time,
            ) as int32_t;
            if measure_time {
                (*world).info.system_time_total
                    += ecs_time_measure(&raw mut st) as ::core::ffi::c_float;
            }
            if op_multi_threaded {
                flecs_wait_for_sync(world);
            }
            if !immediate {
                let mut mt: ecs_time_t = ecs_time_t {
                    sec: 0 as uint32_t,
                    nanosec: 0,
                };
                if measure_time {
                    ecs_time_measure(&raw mut mt);
                }
                let mut si: int32_t = 0;
                si = 0 as ::core::ffi::c_int as int32_t;
                while si < stage_count {
                    let mut s: *mut ecs_stage_t = *(*world).stages.offset(si as isize);
                    (*(*pq).cur_op).commands_enqueued
                        += ecs_vec_count(&raw mut (*(*s).cmd).queue) as int64_t;
                    si += 1;
                }
                ecs_readonly_end(world);
                if measure_time {
                    (*(*pq).cur_op).time_spent += ecs_time_measure(&raw mut mt);
                }
            } else {
                flecs_commands_end(world, stage);
            }
            (*pq).cur_i = i;
            flecs_pipeline_update(world, pq, false_0 != 0);
        }
    }
}
unsafe extern "C" fn flecs_run_startup_systems(mut world: *mut ecs_world_t) {
    let mut cr: *mut ecs_component_record_t = flecs_components_get(
        world,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsOnStart as uint32_t as ecs_id_t),
    );
    if cr.is_null() || ecs_vec_count(&raw mut (*cr).cache.records) == 0 {
        return;
    }
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0" as *const u8
            as *const ::core::ffi::c_char,
        687 as int32_t,
        b"#[bold]startup#[reset]\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_log_push_(2 as int32_t);
    let mut stage_count: int32_t = (*world).stage_count;
    (*world).stage_count = 1 as ::core::ffi::c_int as int32_t;
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0" as *const u8
            as *const ::core::ffi::c_char,
        695 as int32_t,
        b"#[bold]create startup pipeline#[reset]\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    ecs_log_push_(2 as int32_t);
    let mut fresh1: ecs_pipeline_desc_t = ecs_pipeline_desc_t {
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: EcsSystem as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: EcsPhase as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: EcsCascade as ecs_entity_t,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: EcsDependsOn,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: ECS_PAIR
                        | (EcsDependsOn << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsOnStart as uint32_t as ecs_id_t),
                    src: ecs_term_ref_t {
                        id: (EcsSelf | EcsUp) as ecs_entity_t,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: EcsDependsOn,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: EcsDisabled as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: EcsUp as ecs_entity_t,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: EcsDependsOn,
                    inout: 0,
                    oper: EcsNot as ::core::ffi::c_int as int16_t,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: EcsDisabled as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: EcsUp as ecs_entity_t,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: EcsChildOf,
                    inout: 0,
                    oper: EcsNot as ::core::ffi::c_int as int16_t,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
            ],
            expr: ::core::ptr::null::<::core::ffi::c_char>(),
            cache_kind: EcsQueryCacheDefault,
            flags: 0,
            order_by_callback: Some(
                flecs_entity_compare
                    as unsafe extern "C" fn(
                        ecs_entity_t,
                        *const ::core::ffi::c_void,
                        ecs_entity_t,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            order_by_table_callback: None,
            order_by: 0,
            group_by: 0,
            group_by_callback: None,
            on_group_create: None,
            on_group_delete: None,
            group_by_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            group_by_ctx_free: None,
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ctx_free: None,
            binding_ctx_free: None,
            entity: 0,
        },
    };
    let mut start_pip: ecs_entity_t = ecs_pipeline_init(world, &raw mut fresh1);
    ecs_log_pop_(2 as int32_t);
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0" as *const u8
            as *const ::core::ffi::c_char,
        712 as int32_t,
        b"#[bold]run startup systems#[reset]\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    ecs_log_push_(2 as int32_t);
    if !(start_pip != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"start_pip != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            714 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if start_pip != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"start_pip != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                714 as ::core::ffi::c_uint,
                b"void flecs_run_startup_systems(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut p: *const EcsPipeline = ecs_get_id(
        world,
        start_pip,
        FLECS_IDEcsPipelineID_ as ecs_id_t,
    ) as *const EcsPipeline;
    if p.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"p != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            717 as int32_t,
            b"pipeline entity is missing flecs.pipeline.Pipeline component\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !p.is_null() {} else {
            __assert_fail(
                b"p != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                717 as ::core::ffi::c_uint,
                b"void flecs_run_startup_systems(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_workers_progress(
        world,
        (*p).state,
        0 as ::core::ffi::c_int as ::core::ffi::c_float,
    );
    ecs_log_pop_(2 as int32_t);
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0" as *const u8
            as *const ::core::ffi::c_char,
        721 as int32_t,
        b"#[bold]delete startup pipeline#[reset]\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    ecs_log_push_(2 as int32_t);
    ecs_delete(world, start_pip);
    ecs_log_pop_(2 as int32_t);
    (*world).stage_count = stage_count;
    ecs_log_pop_(2 as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_progress(
    mut world: *mut ecs_world_t,
    mut user_delta_time: ::core::ffi::c_float,
) -> bool {
    let mut delta_time: ::core::ffi::c_float = ecs_frame_begin(world, user_delta_time);
    if (*world).info.frame_count_total == 0 as int64_t {
        flecs_run_startup_systems(world);
    }
    if ecs_using_task_threads(world) {
        flecs_create_worker_threads(world);
    }
    ecs_log_(
        3 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0" as *const u8
            as *const ::core::ffi::c_char,
        749 as int32_t,
        b"#[bold]progress#[reset](dt = %.2f)\0" as *const u8
            as *const ::core::ffi::c_char,
        delta_time as ::core::ffi::c_double,
    );
    ecs_log_push_(3 as int32_t);
    let mut p: *const EcsPipeline = ecs_get_id(
        world,
        (*world).pipeline,
        FLECS_IDEcsPipelineID_ as ecs_id_t,
    ) as *const EcsPipeline;
    if p.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"p != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            753 as int32_t,
            b"pipeline entity is missing flecs.pipeline.Pipeline component\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !p.is_null() {} else {
            __assert_fail(
                b"p != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                753 as ::core::ffi::c_uint,
                b"_Bool ecs_progress(ecs_world_t *, float)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_workers_progress(world, (*p).state, delta_time);
    ecs_log_pop_(3 as int32_t);
    ecs_frame_end(world);
    if ecs_using_task_threads(world) {
        flecs_join_worker_threads(world);
    }
    return (*world).flags & (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int == 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_pipeline(
    mut world: *mut ecs_world_t,
    mut pipeline: ecs_entity_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            773 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                773 as ::core::ffi::c_uint,
                b"void ecs_set_pipeline(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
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
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            773 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                773 as ::core::ffi::c_uint,
                b"void ecs_set_pipeline(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (ecs_get_id(world, pipeline, FLECS_IDEcsPipelineID_ as ecs_id_t)
        as *const EcsPipeline)
        .is_null()
    {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_get(world, pipeline, EcsPipeline) != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            775 as int32_t,
            b"not a pipeline\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(ecs_get_id(world, pipeline, FLECS_IDEcsPipelineID_ as ecs_id_t)
            as *const EcsPipeline)
            .is_null()
        {} else {
            __assert_fail(
                b"(((const EcsPipeline*)(ecs_get_id(world, pipeline, FLECS_IDEcsPipelineID_)))) != ((void*)0)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                775 as ::core::ffi::c_uint,
                b"void ecs_set_pipeline(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*world).pipeline = pipeline;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_pipeline(
    mut world: *const ecs_world_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            785 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                785 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_pipeline(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    return (*world).pipeline;
}
unsafe extern "C" fn flecs_pipeline_init(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut desc: *const ecs_pipeline_desc_t,
    mut query_init: Option<
        unsafe extern "C" fn(
            *mut ecs_world_t,
            ecs_entity_t,
            *const ecs_query_desc_t,
        ) -> *mut ecs_query_t,
    >,
) -> ecs_entity_t {
    let mut qd: ecs_query_desc_t = (*desc).query;
    if qd.order_by_callback.is_none() {
        qd.order_by_callback = Some(
            flecs_entity_compare
                as unsafe extern "C" fn(
                    ecs_entity_t,
                    *const ::core::ffi::c_void,
                    ecs_entity_t,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ) as ecs_order_by_action_t;
    }
    qd.entity = entity;
    let mut query: *mut ecs_query_t = query_init
        .expect("non-null function pointer")(world, entity, &raw mut qd);
    if query.is_null() {
        return 0 as ecs_entity_t;
    }
    if (*query).terms.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"query->terms != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            812 as int32_t,
            b"pipeline query cannot be empty\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*query).terms.is_null() {} else {
            __assert_fail(
                b"query->terms != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                812 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_pipeline_init(ecs_world_t *, ecs_entity_t, const ecs_pipeline_desc_t *, ecs_query_t *(*)(ecs_world_t *, ecs_entity_t, const ecs_query_desc_t *))\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*(*query).terms.offset(0 as ::core::ffi::c_int as isize)).id == EcsSystem) {
        ecs_assert_log_(
            2 as int32_t,
            b"query->terms[0].id == EcsSystem\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            814 as int32_t,
            b"pipeline must start with System term\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*(*query).terms.offset(0 as ::core::ffi::c_int as isize)).id == EcsSystem
        {} else {
            __assert_fail(
                b"query->terms[0].id == EcsSystem\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                814 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_pipeline_init(ecs_world_t *, ecs_entity_t, const ecs_pipeline_desc_t *, ecs_query_t *(*)(ecs_world_t *, ecs_entity_t, const ecs_query_desc_t *))\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut pq: *mut ecs_pipeline_state_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_pipeline_state_t>() as ecs_size_t)
        as *mut ecs_pipeline_state_t;
    (*pq).query = query;
    (*pq).match_count = -(1 as ::core::ffi::c_int) as int32_t;
    let mut fresh0: EcsPipeline = EcsPipeline { state: pq };
    ecs_set_id(
        world,
        entity,
        FLECS_IDEcsPipelineID_ as ecs_id_t,
        ::core::mem::size_of::<EcsPipeline>() as size_t,
        &raw mut fresh0 as *const ::core::ffi::c_void,
    );
    return entity;
}
unsafe extern "C" fn flecs_pipeline_query_init(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut desc: *const ecs_query_desc_t,
) -> *mut ecs_query_t {
    return ecs_query_init(world, desc);
}
unsafe extern "C" fn flecs_pipeline_query_update(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut desc: *const ecs_query_desc_t,
) -> *mut ecs_query_t {
    return ecs_query_update(world, entity, desc);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_pipeline_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_pipeline_desc_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            846 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                846 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_pipeline_init(ecs_world_t *, const ecs_pipeline_desc_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            846 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                846 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_pipeline_init(ecs_world_t *, const ecs_pipeline_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            847 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                847 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_pipeline_init(ecs_world_t *, const ecs_pipeline_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entity_created: bool = false_0 != 0;
    let mut result: ecs_entity_t = (*desc).entity;
    if result == 0 {
        result = ecs_new(world);
        entity_created = true_0 != 0;
    } else {
        if ecs_has_id(world, result, FLECS_IDEcsPipelineID_ as ecs_id_t) {
            ecs_assert_log_(
                1 as int32_t,
                b"!ecs_has(world, result, EcsPipeline)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                858 as int32_t,
                b"entity %s already is a pipeline, use ecs_pipeline_update() to modify\0"
                    as *const u8 as *const ::core::ffi::c_char,
                flecs_errstr(
                    ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        result,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !ecs_has_id(world, result, FLECS_IDEcsPipelineID_ as ecs_id_t) {} else {
                __assert_fail(
                    b"!ecs_has_id(world, result, FLECS_IDEcsPipelineID_)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    858 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_pipeline_init(ecs_world_t *, const ecs_pipeline_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    let mut r: ecs_entity_t = flecs_pipeline_init(
        world,
        result,
        desc,
        Some(
            flecs_pipeline_query_init
                as unsafe extern "C" fn(
                    *mut ecs_world_t,
                    ecs_entity_t,
                    *const ecs_query_desc_t,
                ) -> *mut ecs_query_t,
        ),
    );
    if r == 0 && entity_created as ::core::ffi::c_int != 0 {
        ecs_delete(world, result);
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_pipeline_update(
    mut world: *mut ecs_world_t,
    mut pipeline: ecs_entity_t,
    mut desc: *const ecs_pipeline_desc_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            877 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                877 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_pipeline_update(ecs_world_t *, ecs_entity_t, const ecs_pipeline_desc_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            877 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                877 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_pipeline_update(ecs_world_t *, ecs_entity_t, const ecs_pipeline_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            878 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                878 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_pipeline_update(ecs_world_t *, ecs_entity_t, const ecs_pipeline_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(pipeline != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"pipeline != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            879 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if pipeline != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"pipeline != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                879 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_pipeline_update(ecs_world_t *, ecs_entity_t, const ecs_pipeline_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc).entity == 0 || (*desc).entity == pipeline) {
        ecs_assert_log_(
            2 as int32_t,
            b"!desc->entity || desc->entity == pipeline\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            881 as int32_t,
            b"ecs_pipeline_desc_t::entity does not match pipeline entity\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*desc).entity == 0 || (*desc).entity == pipeline {} else {
            __assert_fail(
                b"!desc->entity || desc->entity == pipeline\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                881 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_pipeline_update(ecs_world_t *, ecs_entity_t, const ecs_pipeline_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut p: *mut EcsPipeline = ecs_get_id(
        world,
        pipeline,
        FLECS_IDEcsPipelineID_ as ecs_id_t,
    ) as *const EcsPipeline as uintptr_t as *mut EcsPipeline;
    if !p.is_null() && !(*p).state.is_null() {
        flecs_pipeline_state_free(world, (*p).state);
        (*p).state = ::core::ptr::null_mut::<ecs_pipeline_state_t>();
    }
    return flecs_pipeline_init(
        world,
        pipeline,
        desc,
        Some(
            flecs_pipeline_query_update
                as unsafe extern "C" fn(
                    *mut ecs_world_t,
                    ecs_entity_t,
                    *const ecs_query_desc_t,
                ) -> *mut ecs_query_t,
        ),
    );
}
unsafe extern "C" fn FlecsPipelineFini(
    mut world: *mut ecs_world_t,
    mut ctx: *mut ::core::ffi::c_void,
) {
    if ecs_get_stage_count(world) != 0 {
        ecs_set_threads(world, 0 as int32_t);
    }
    if !((*world).workers_running == 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"world->workers_running == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            910 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*world).workers_running == 0 as int32_t {} else {
            __assert_fail(
                b"world->workers_running == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/pipeline/pipeline.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                910 as ::core::ffi::c_uint,
                b"void FlecsPipelineFini(ecs_world_t *, void *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
unsafe extern "C" fn flecs_bootstrap_phase_(
    mut world: *mut ecs_world_t,
    mut phase: ecs_entity_t,
    mut depends_on: ecs_entity_t,
) {
    ecs_add_id(world, phase, EcsPhase as ecs_id_t);
    if depends_on != 0 {
        ecs_add_id(
            world,
            phase,
            ECS_PAIR
                | (EcsDependsOn << 32 as ::core::ffi::c_int)
                    .wrapping_add(depends_on as uint32_t as ecs_id_t),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn FlecsPipelineImport(mut world: *mut ecs_world_t) {
    let mut FLECS_IDFlecsPipelineID_: ecs_entity_t = 0 as ecs_entity_t;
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
    desc.entity = FLECS_IDFlecsPipelineID_;
    FLECS_IDFlecsPipelineID_ = ecs_module_init(
        world,
        b"FlecsPipeline\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut desc,
    );
    ecs_set_scope(world, FLECS_IDFlecsPipelineID_);
    ecs_import_c(
        world,
        Some(FlecsSystemImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsSystem\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_set_name_prefix(world, b"Ecs\0" as *const u8 as *const ::core::ffi::c_char);
    let mut fresh2: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: FLECS_IDEcsPipelineID_,
        parent: 0,
        name: b"EcsPipeline\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: b"EcsPipeline\0" as *const u8 as *const ::core::ffi::c_char,
        use_low_id: false,
    };
    let mut fresh3: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0,
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh2),
        type_0: ecs_type_info_t {
            size: ::core::mem::size_of::<EcsPipeline>() as ecs_size_t,
            alignment: ::core::mem::align_of::<EcsPipeline>() as int64_t as ecs_size_t,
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
    ecs_component_init(world, &raw mut fresh3);
    ecs_make_alive(world, EcsPhase);
    ecs_add_id(
        world,
        EcsPhase,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsPhase,
        (b"EcsPhase\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    let mut fresh4: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_0: ecs_entity_t = ecs_entity_init(world, &raw mut fresh4);
    let mut fresh5: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_1: ecs_entity_t = ecs_entity_init(world, &raw mut fresh5);
    let mut fresh6: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_2: ecs_entity_t = ecs_entity_init(world, &raw mut fresh6);
    let mut fresh7: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_3: ecs_entity_t = ecs_entity_init(world, &raw mut fresh7);
    let mut fresh8: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_4: ecs_entity_t = ecs_entity_init(world, &raw mut fresh8);
    let mut fresh9: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_5: ecs_entity_t = ecs_entity_init(world, &raw mut fresh9);
    let mut fresh10: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_6: ecs_entity_t = ecs_entity_init(world, &raw mut fresh10);
    let mut fresh11: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_7: ecs_entity_t = ecs_entity_init(world, &raw mut fresh11);
    let mut fresh12: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut phase_8: ecs_entity_t = ecs_entity_init(world, &raw mut fresh12);
    ecs_add_id(
        world,
        phase_1,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(phase_0 as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        phase_2,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(phase_1 as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        phase_3,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(phase_2 as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        phase_4,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(phase_3 as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        phase_5,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(phase_4 as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        phase_6,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(phase_5 as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        phase_7,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(phase_6 as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        phase_8,
        ECS_PAIR
            | (EcsDependsOn << 32 as ::core::ffi::c_int)
                .wrapping_add(phase_7 as uint32_t as ecs_id_t),
    );
    ecs_make_alive(world, EcsOnStart);
    ecs_add_id(
        world,
        EcsOnStart,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsOnStart,
        (b"EcsOnStart\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsOnStart, 0 as ecs_entity_t);
    ecs_make_alive(world, EcsPreFrame);
    ecs_add_id(
        world,
        EcsPreFrame,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsPreFrame,
        (b"EcsPreFrame\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsPreFrame, 0 as ecs_entity_t);
    ecs_make_alive(world, EcsOnLoad);
    ecs_add_id(
        world,
        EcsOnLoad,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsOnLoad,
        (b"EcsOnLoad\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsOnLoad, phase_0);
    ecs_make_alive(world, EcsPostLoad);
    ecs_add_id(
        world,
        EcsPostLoad,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsPostLoad,
        (b"EcsPostLoad\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsPostLoad, phase_1);
    ecs_make_alive(world, EcsPreUpdate);
    ecs_add_id(
        world,
        EcsPreUpdate,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsPreUpdate,
        (b"EcsPreUpdate\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsPreUpdate, phase_2);
    ecs_make_alive(world, EcsOnUpdate);
    ecs_add_id(
        world,
        EcsOnUpdate,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsOnUpdate,
        (b"EcsOnUpdate\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsOnUpdate, phase_3);
    ecs_make_alive(world, EcsOnValidate);
    ecs_add_id(
        world,
        EcsOnValidate,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsOnValidate,
        (b"EcsOnValidate\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsOnValidate, phase_4);
    ecs_make_alive(world, EcsPostUpdate);
    ecs_add_id(
        world,
        EcsPostUpdate,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsPostUpdate,
        (b"EcsPostUpdate\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsPostUpdate, phase_5);
    ecs_make_alive(world, EcsPreStore);
    ecs_add_id(
        world,
        EcsPreStore,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsPreStore,
        (b"EcsPreStore\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsPreStore, phase_6);
    ecs_make_alive(world, EcsOnStore);
    ecs_add_id(
        world,
        EcsOnStore,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsOnStore,
        (b"EcsOnStore\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsOnStore, phase_7);
    ecs_make_alive(world, EcsPostFrame);
    ecs_add_id(
        world,
        EcsPostFrame,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(ecs_get_scope(world) as uint32_t as ecs_id_t),
    );
    ecs_set_name(
        world,
        EcsPostFrame,
        (b"EcsPostFrame\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(
                (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)((*world).info.name_prefix) as ecs_size_t as isize,
            ) as *const ::core::ffi::c_char,
    );
    flecs_bootstrap_phase_(world, EcsPostFrame, phase_8);
    let mut fresh13: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsPipeline_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsPipeline_move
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
    ecs_set_hooks_id(world, FLECS_IDEcsPipelineID_, &raw mut fresh13);
    let mut fresh14: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"BuiltinPipeline\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh15: ecs_pipeline_desc_t = ecs_pipeline_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh14),
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: EcsSystem as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: EcsPhase as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: ((1 as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int)
                            as ecs_entity_t,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: EcsDependsOn,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: ECS_PAIR
                        | (EcsDependsOn << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsOnStart as uint32_t as ecs_id_t),
                    src: ecs_term_ref_t {
                        id: ((1 as ::core::ffi::c_ulonglong) << 63 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_ulonglong)
                                << 62 as ::core::ffi::c_int) as ecs_entity_t,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: EcsDependsOn,
                    inout: 0,
                    oper: EcsNot as ::core::ffi::c_int as int16_t,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: EcsDisabled as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: ((1 as ::core::ffi::c_ulonglong) << 62 as ::core::ffi::c_int)
                            as ecs_entity_t,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: EcsDependsOn,
                    inout: 0,
                    oper: EcsNot as ::core::ffi::c_int as int16_t,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: EcsDisabled as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: ((1 as ::core::ffi::c_ulonglong) << 62 as ::core::ffi::c_int)
                            as ecs_entity_t,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: EcsChildOf,
                    inout: 0,
                    oper: EcsNot as ::core::ffi::c_int as int16_t,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
                ecs_term_t {
                    id: 0,
                    src: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    first: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    second: ecs_term_ref_t {
                        id: 0,
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                    trav: 0,
                    inout: 0,
                    oper: 0,
                    field_index: 0,
                    flags_: 0,
                },
            ],
            expr: ::core::ptr::null::<::core::ffi::c_char>(),
            cache_kind: EcsQueryCacheDefault,
            flags: 0,
            order_by_callback: Some(
                flecs_entity_compare
                    as unsafe extern "C" fn(
                        ecs_entity_t,
                        *const ::core::ffi::c_void,
                        ecs_entity_t,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            order_by_table_callback: None,
            order_by: 0,
            group_by: 0,
            group_by_callback: None,
            on_group_create: None,
            on_group_delete: None,
            group_by_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            group_by_ctx_free: None,
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ctx_free: None,
            binding_ctx_free: None,
            entity: 0,
        },
    };
    (*world).pipeline = ecs_pipeline_init(world, &raw mut fresh15);
    ecs_atfini(
        world,
        Some(
            FlecsPipelineFini
                as unsafe extern "C" fn(*mut ecs_world_t, *mut ::core::ffi::c_void) -> (),
        ),
        NULL,
    );
}

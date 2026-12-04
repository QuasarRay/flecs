use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type ecs_script_runtime_t;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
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
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_init(
        result: *mut ecs_sparse_t,
        allocator: *mut ecs_allocator_t,
        page_allocator: *mut ecs_block_allocator_t,
        size: ecs_size_t,
    );
    fn flecs_sparse_fini(sparse: *mut ecs_sparse_t);
    fn flecs_sparse_get_dense(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn flecs_sparse_get(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_ensure(
        sparse: *mut ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
        is_new: *mut bool,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_init_if(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get_deref_(
        map: *const ecs_map_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_insert(map: *mut ecs_map_t, key: ecs_map_key_t, value: ecs_map_val_t);
    fn ecs_map_remove(map: *mut ecs_map_t, key: ecs_map_key_t) -> ecs_map_val_t;
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_time_measure(start: *mut ecs_time_t) -> ::core::ffi::c_double;
    fn flecs_commands_end(world: *mut ecs_world_t, stage: *mut ecs_stage_t) -> bool;
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_table(
        cr: *const ecs_component_record_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsOnAdd: ecs_entity_t;
    static EcsOnRemove: ecs_entity_t;
    static EcsOnSet: ecs_entity_t;
    static EcsOnTableCreate: ecs_entity_t;
    static EcsOnTableDelete: ecs_entity_t;
    fn ecs_is_stage(world: *const ecs_world_t) -> bool;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_table_type_to_column_index(
        table: *const ecs_table_t,
        index: int32_t,
    ) -> int32_t;
    fn ecs_table_get_column(
        table: *const ecs_table_t,
        index: int32_t,
        offset: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
    fn ecs_table_has_id(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_log_push_(level: int32_t);
    fn ecs_log_pop_(level: int32_t);
    fn ecs_should_log(level: int32_t) -> bool;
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
    fn flecs_entity_index_try_get(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> *mut ecs_record_t;
    fn flecs_entity_index_get_alive(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> uint64_t;
    fn flecs_entity_index_is_alive(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> bool;
    fn flecs_table_cache_iter(
        cache: *const ecs_table_cache_t,
        out: *mut ecs_table_cache_iter_t,
        empty_flags: ecs_flags32_t,
    ) -> bool;
    fn flecs_table_cache_next(
        it: *mut ecs_table_cache_iter_t,
    ) -> *const ecs_table_cache_elem_t;
    fn flecs_components_on_isa_change(
        world: *mut ecs_world_t,
        table: *const ecs_table_t,
        entities: *const ecs_entity_t,
        count: int32_t,
        has_bases: bool,
    );
    fn flecs_component_trav_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_table_get_override(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        id: ecs_id_t,
        cr: *const ecs_component_record_t,
        storage: *mut ecs_ref_t,
    ) -> *const ecs_ref_t;
    fn flecs_commands_grow(stage: *mut ecs_stage_t);
    fn flecs_enqueue(
        world: *mut ecs_world_t,
        stage: *mut ecs_stage_t,
        desc: *mut ecs_event_desc_t,
    );
    fn flecs_instantiate(
        world: *mut ecs_world_t,
        base: ecs_entity_t,
        instance: ecs_entity_t,
        ctx: *const ecs_instantiate_ctx_t,
        depth: int32_t,
    );
    fn flecs_observer_fini(observer: *mut ecs_observer_t);
    fn flecs_observers_invoke(
        world: *mut ecs_world_t,
        observers: *mut ecs_map_t,
        it: *mut ecs_iter_t,
        table: *mut ecs_table_t,
        trav: ecs_entity_t,
    );
    fn flecs_observers_invoke_up_notify(
        world: *mut ecs_world_t,
        observers: *mut ecs_map_t,
        it: *mut ecs_iter_t,
        table: *mut ecs_table_t,
        trav: ecs_entity_t,
    );
    fn flecs_observers_invoke_skip_up_notify(
        world: *mut ecs_world_t,
        observers: *mut ecs_map_t,
        it: *mut ecs_iter_t,
        table: *mut ecs_table_t,
        trav: ecs_entity_t,
    );
    fn flecs_get_observable(object: *const ::core::ffi::c_void) -> *mut ecs_observable_t;
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
}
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
pub type size_t = usize;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_observer_t {
    pub hdr: ecs_header_t,
    pub query: *mut ecs_query_t,
    pub events: [ecs_entity_t; 8],
    pub event_count: int32_t,
    pub callback: ecs_iter_action_t,
    pub run: ecs_run_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx_free: ecs_ctx_free_t,
    pub observable: *mut ecs_observable_t,
    pub world: *mut ecs_world_t,
    pub entity: ecs_entity_t,
}
pub type ecs_run_action_t = Option<unsafe extern "C" fn(*mut ecs_iter_t) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_record_t {
    pub table: *mut ecs_table_t,
    pub row: uint32_t,
    pub dense: int32_t,
}
pub type ecs_poly_t = ();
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
pub struct ecs_event_desc_t {
    pub event: ecs_entity_t,
    pub ids: *const ecs_type_t,
    pub table: *mut ecs_table_t,
    pub other_table: *mut ecs_table_t,
    pub offset: int32_t,
    pub count: int32_t,
    pub entity: ecs_entity_t,
    pub param: *mut ::core::ffi::c_void,
    pub const_param: *const ::core::ffi::c_void,
    pub set_ptr: *mut ::core::ffi::c_void,
    pub observable: *mut ::core::ffi::c_void,
    pub flags: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_reachable_elem_t {
    pub tr: *const ecs_table_record_t,
    pub record: *mut ecs_record_t,
    pub src: ecs_entity_t,
    pub id: ecs_id_t,
    pub table: *mut ecs_table_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_instantiate_ctx_t {
    pub root_prefab: ecs_entity_t,
    pub root_instance: ecs_entity_t,
}
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const FLECS_DAG_DEPTH_MAX: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const EcsWorldMeasureSystemTime: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_int;
pub const EcsWorldMultiThreaded: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_int;
pub const EcsEntityIsTraversable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 29 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateDontInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_int;
pub const EcsIdTraversable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsIdOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_int;
pub const EcsIdMarkedForDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
pub const EcsIterIsValid: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_uint;
pub const EcsEventTableOnly: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 20 as ::core::ffi::c_uint;
pub const EcsEventNoOnSet: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 16 as ::core::ffi::c_uint;
pub const EcsTableHasIsA: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const EcsTableHasParent: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsTableEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_uint;
pub const EcsTableHasTraversable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 27 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn flecs_component_has_non_fragmenting_childof(
    mut cr: *const ecs_component_record_t,
) -> bool {
    return (*cr).flags & EcsIdOrderedChildren as ecs_flags32_t != 0
        && (*(*cr).pair).non_fragmenting_child_count != 0;
}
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
#[no_mangle]
pub unsafe extern "C" fn flecs_observable_init(mut observable: *mut ecs_observable_t) {
    flecs_sparse_init(
        &raw mut (*observable).events,
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        ::core::ptr::null_mut::<ecs_block_allocator_t>(),
        ::core::mem::size_of::<ecs_event_record_t>() as ecs_size_t,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*observable).global_observers,
        ::core::mem::size_of::<*mut ecs_observer_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_observer_t*>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*observable).on_add.event = EcsOnAdd;
    (*observable).on_remove.event = EcsOnRemove;
    (*observable).on_set.event = EcsOnSet;
    (*observable).on_table_create.event = EcsOnTableCreate;
    (*observable).on_table_delete.event = EcsOnTableDelete;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observable_fini(mut observable: *mut ecs_observable_t) {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*observable).global_observers);
    let mut observers: *mut *mut ecs_observer_t = ecs_vec_first(
        &raw mut (*observable).global_observers,
    ) as *mut *mut ecs_observer_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_observer_fini(*observers.offset(i as isize));
        i += 1;
    }
    if if !(&raw mut (*observable).on_add.event_ids).is_null() {
        ((*observable).on_add.event_ids.bucket_shift() as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        ecs_assert_log_(
            7 as int32_t,
            b"!ecs_map_is_init(&observable->on_add.event_ids)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            35 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (if !(&raw mut (*observable).on_add.event_ids).is_null() {
            ((*observable).on_add.event_ids.bucket_shift() as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) == 0
        {} else {
            __assert_fail(
                b"!((&observable->on_add.event_ids) ? (&observable->on_add.event_ids)->bucket_shift != 0 : 0)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                35 as ::core::ffi::c_uint,
                b"void flecs_observable_fini(ecs_observable_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if if !(&raw mut (*observable).on_remove.event_ids).is_null() {
        ((*observable).on_remove.event_ids.bucket_shift() as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        ecs_assert_log_(
            7 as int32_t,
            b"!ecs_map_is_init(&observable->on_remove.event_ids)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            37 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (if !(&raw mut (*observable).on_remove.event_ids).is_null() {
            ((*observable).on_remove.event_ids.bucket_shift() as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) == 0
        {} else {
            __assert_fail(
                b"!((&observable->on_remove.event_ids) ? (&observable->on_remove.event_ids)->bucket_shift != 0 : 0)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                37 as ::core::ffi::c_uint,
                b"void flecs_observable_fini(ecs_observable_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if if !(&raw mut (*observable).on_set.event_ids).is_null() {
        ((*observable).on_set.event_ids.bucket_shift() as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        ecs_assert_log_(
            7 as int32_t,
            b"!ecs_map_is_init(&observable->on_set.event_ids)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            39 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (if !(&raw mut (*observable).on_set.event_ids).is_null() {
            ((*observable).on_set.event_ids.bucket_shift() as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) == 0
        {} else {
            __assert_fail(
                b"!((&observable->on_set.event_ids) ? (&observable->on_set.event_ids)->bucket_shift != 0 : 0)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                39 as ::core::ffi::c_uint,
                b"void flecs_observable_fini(ecs_observable_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut events: *mut ecs_sparse_t = &raw mut (*observable).events;
    count = flecs_sparse_count(events);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut er: *mut ecs_event_record_t = flecs_sparse_get_dense(
            events,
            ::core::mem::size_of::<ecs_event_record_t>() as ecs_size_t,
            i,
        ) as *mut ecs_event_record_t;
        if er.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"er != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                46 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !er.is_null() {} else {
                __assert_fail(
                    b"er != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    46 as ::core::ffi::c_uint,
                    b"void flecs_observable_fini(ecs_observable_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        if if !(&raw mut (*er).event_ids).is_null() {
            ((*er).event_ids.bucket_shift() as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            ecs_assert_log_(
                7 as int32_t,
                b"!ecs_map_is_init(&er->event_ids)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                51 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if (if !(&raw mut (*er).event_ids).is_null() {
                ((*er).event_ids.bucket_shift() as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) == 0
            {} else {
                __assert_fail(
                    b"!((&er->event_ids) ? (&er->event_ids)->bucket_shift != 0 : 0)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    51 as ::core::ffi::c_uint,
                    b"void flecs_observable_fini(ecs_observable_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*observable).global_observers,
        ::core::mem::size_of::<*mut ecs_observer_t>() as ecs_size_t,
    );
    flecs_sparse_fini(&raw mut (*observable).events);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_event_record_get(
    mut o: *const ecs_observable_t,
    mut event: ecs_entity_t,
) -> *mut ecs_event_record_t {
    if o.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            62 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !o.is_null() {} else {
            __assert_fail(
                b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                62 as ::core::ffi::c_uint,
                b"ecs_event_record_t *flecs_event_record_get(const ecs_observable_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if event == EcsOnAdd {
        return &raw const (*o).on_add as uintptr_t as *mut ecs_event_record_t
    } else if event == EcsOnRemove {
        return &raw const (*o).on_remove as uintptr_t as *mut ecs_event_record_t
    } else if event == EcsOnSet {
        return &raw const (*o).on_set as uintptr_t as *mut ecs_event_record_t
    } else if event == EcsWildcard {
        return &raw const (*o).on_wildcard as uintptr_t as *mut ecs_event_record_t
    } else if event == EcsOnTableCreate {
        return &raw const (*o).on_table_create as uintptr_t as *mut ecs_event_record_t
    } else if event == EcsOnTableDelete {
        return &raw const (*o).on_table_delete as uintptr_t as *mut ecs_event_record_t
    }
    return flecs_sparse_get(
        &raw const (*o).events,
        ::core::mem::size_of::<ecs_event_record_t>() as ecs_size_t,
        event as uint64_t,
    ) as *mut ecs_event_record_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_event_record_ensure(
    mut o: *mut ecs_observable_t,
    mut event: ecs_entity_t,
) -> *mut ecs_event_record_t {
    if o.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            80 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !o.is_null() {} else {
            __assert_fail(
                b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                80 as ::core::ffi::c_uint,
                b"ecs_event_record_t *flecs_event_record_ensure(ecs_observable_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut er: *mut ecs_event_record_t = flecs_event_record_get(o, event);
    if !er.is_null() {
        return er;
    }
    er = flecs_sparse_get(
        &raw mut (*o).events,
        ::core::mem::size_of::<ecs_event_record_t>() as ecs_size_t,
        event as uint64_t,
    ) as *mut ecs_event_record_t;
    if er.is_null() {
        er = flecs_sparse_ensure(
            &raw mut (*o).events,
            ::core::mem::size_of::<ecs_event_record_t>() as ecs_size_t,
            event as uint64_t,
            ::core::ptr::null_mut::<bool>(),
        ) as *mut ecs_event_record_t;
    }
    (*er).event = event;
    return er;
}
unsafe extern "C" fn flecs_event_record_get_if(
    mut o: *const ecs_observable_t,
    mut event: ecs_entity_t,
) -> *const ecs_event_record_t {
    if o.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            100 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !o.is_null() {} else {
            __assert_fail(
                b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                100 as ::core::ffi::c_uint,
                b"const ecs_event_record_t *flecs_event_record_get_if(const ecs_observable_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut er: *const ecs_event_record_t = flecs_event_record_get(o, event);
    if !er.is_null() {
        if if !(&raw const (*er).event_ids).is_null() {
            ((*er).event_ids.bucket_shift() as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        } else {
            false_0
        } != 0
        {
            return er;
        }
        if !(*er).any.is_null() {
            return er;
        }
        if !(*er).wildcard.is_null() {
            return er;
        }
        if !(*er).wildcard_pair.is_null() {
            return er;
        }
    }
    return ::core::ptr::null::<ecs_event_record_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_event_id_record_get(
    mut er: *const ecs_event_record_t,
    mut id: ecs_id_t,
) -> *mut ecs_event_id_record_t {
    if er.is_null() {
        return ::core::ptr::null_mut::<ecs_event_id_record_t>();
    }
    if id == EcsAny {
        return (*er).any as *mut ecs_event_id_record_t
    } else if id == EcsWildcard {
        return (*er).wildcard as *mut ecs_event_id_record_t
    } else if id
        == ECS_PAIR
            | (EcsWildcard << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
    {
        return (*er).wildcard_pair as *mut ecs_event_id_record_t
    } else {
        if (*er).event_ids_filter as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << id.wrapping_rem(64 as ecs_id_t) != 0
        {
            return ecs_map_get_deref_(&raw const (*er).event_ids, id as ecs_map_key_t)
                as *mut ecs_event_id_record_t;
        }
        return ::core::ptr::null_mut::<ecs_event_id_record_t>();
    };
}
unsafe extern "C" fn flecs_event_id_record_get_if(
    mut er: *const ecs_event_record_t,
    mut id: ecs_id_t,
) -> *mut ecs_event_id_record_t {
    let mut ider: *mut ecs_event_id_record_t = flecs_event_id_record_get(er, id);
    if ider.is_null() {
        return ::core::ptr::null_mut::<ecs_event_id_record_t>();
    }
    if (*ider).observer_count != 0 {
        return ider;
    }
    return ::core::ptr::null_mut::<ecs_event_id_record_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_event_id_record_ensure(
    mut world: *mut ecs_world_t,
    mut er: *mut ecs_event_record_t,
    mut id: ecs_id_t,
) -> *mut ecs_event_id_record_t {
    let mut ider: *mut ecs_event_id_record_t = flecs_event_id_record_get(er, id);
    if !ider.is_null() {
        return ider;
    }
    ider = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_event_id_record_t>() as ecs_size_t)
        as *mut ecs_event_id_record_t;
    if id == EcsAny {
        (*er).any = ider as *mut ecs_event_id_record_t;
        return (*er).any;
    } else if id == EcsWildcard {
        (*er).wildcard = ider as *mut ecs_event_id_record_t;
        return (*er).wildcard;
    } else if id
        == ECS_PAIR
            | (EcsWildcard << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
    {
        (*er).wildcard_pair = ider as *mut ecs_event_id_record_t;
        return (*er).wildcard_pair;
    }
    ecs_map_init_if(&raw mut (*er).event_ids, &raw mut (*world).allocator);
    ecs_map_insert(
        &raw mut (*er).event_ids,
        id as ecs_map_key_t,
        ider as uintptr_t as ecs_map_val_t,
    );
    (*er).event_ids_filter = ((*er).event_ids_filter as ::core::ffi::c_ulonglong
        | (1 as ::core::ffi::c_ulonglong) << id.wrapping_rem(64 as ecs_id_t))
        as uint64_t;
    return ider;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_event_id_record_remove(
    mut er: *mut ecs_event_record_t,
    mut id: ecs_id_t,
) {
    if id == EcsAny {
        (*er).any = ::core::ptr::null_mut::<ecs_event_id_record_t>();
    } else if id == EcsWildcard {
        (*er).wildcard = ::core::ptr::null_mut::<ecs_event_id_record_t>();
    } else if id
        == ECS_PAIR
            | (EcsWildcard << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
    {
        (*er).wildcard_pair = ::core::ptr::null_mut::<ecs_event_id_record_t>();
    } else {
        ecs_map_remove(&raw mut (*er).event_ids, id as ecs_map_key_t);
        if if !(&raw mut (*er).event_ids).is_null() {
            (*er).event_ids.count() as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } == 0
        {
            ecs_map_fini(&raw mut (*er).event_ids);
            (*er).event_ids_filter = 0 as uint64_t;
        } else {
            let mut filter: uint64_t = 0 as uint64_t;
            let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*er).event_ids);
            while ecs_map_next(&raw mut it) {
                filter = (filter as ::core::ffi::c_ulonglong
                    | (1 as ::core::ffi::c_ulonglong)
                        << (*it.res.offset(0 as ::core::ffi::c_int as isize))
                            .wrapping_rem(64 as ecs_map_data_t)) as uint64_t;
            }
            (*er).event_ids_filter = filter;
        }
    };
}
unsafe extern "C" fn flecs_event_observers_get(
    mut er: *const ecs_event_record_t,
    mut id: ecs_id_t,
    mut iders: *mut *mut ecs_event_id_record_t,
) -> int32_t {
    if er.is_null() {
        return 0 as int32_t;
    }
    let mut count: int32_t = 0 as int32_t;
    if id != EcsAny {
        let ref mut fresh3 = *iders.offset(0 as ::core::ffi::c_int as isize);
        *fresh3 = flecs_event_id_record_get_if(er, EcsAny as ecs_id_t);
        count = (count as ::core::ffi::c_int
            + (*iders.offset(count as isize)
                != ::core::ptr::null_mut::<ecs_event_id_record_t>())
                as ::core::ffi::c_int) as int32_t;
    }
    let ref mut fresh4 = *iders.offset(count as isize);
    *fresh4 = flecs_event_id_record_get_if(er, id);
    count = (count as ::core::ffi::c_int
        + (*iders.offset(count as isize)
            != ::core::ptr::null_mut::<ecs_event_id_record_t>()) as ::core::ffi::c_int)
        as int32_t;
    if id != EcsAny {
        if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            let mut id_fwc: ecs_id_t = ECS_PAIR
                | (EcsWildcard << 32 as ::core::ffi::c_int)
                    .wrapping_add(id as uint32_t as ecs_id_t);
            let mut id_swc: ecs_id_t = ECS_PAIR
                | ((((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_id_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
            let mut id_pwc: ecs_id_t = ECS_PAIR
                | (EcsWildcard << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
            if id_fwc != id {
                let ref mut fresh5 = *iders.offset(count as isize);
                *fresh5 = flecs_event_id_record_get_if(er, id_fwc);
                count = (count as ::core::ffi::c_int
                    + (*iders.offset(count as isize)
                        != ::core::ptr::null_mut::<ecs_event_id_record_t>())
                        as ::core::ffi::c_int) as int32_t;
            }
            if id_swc != id {
                let ref mut fresh6 = *iders.offset(count as isize);
                *fresh6 = flecs_event_id_record_get_if(er, id_swc);
                count = (count as ::core::ffi::c_int
                    + (*iders.offset(count as isize)
                        != ::core::ptr::null_mut::<ecs_event_id_record_t>())
                        as ::core::ffi::c_int) as int32_t;
            }
            if id_pwc != id {
                let ref mut fresh7 = *iders.offset(count as isize);
                *fresh7 = flecs_event_id_record_get_if(er, id_pwc);
                count = (count as ::core::ffi::c_int
                    + (*iders.offset(count as isize)
                        != ::core::ptr::null_mut::<ecs_event_id_record_t>())
                        as ::core::ffi::c_int) as int32_t;
            }
        } else if id != EcsWildcard {
            let ref mut fresh8 = *iders.offset(count as isize);
            *fresh8 = flecs_event_id_record_get_if(er, EcsWildcard as ecs_id_t);
            count = (count as ::core::ffi::c_int
                + (*iders.offset(count as isize)
                    != ::core::ptr::null_mut::<ecs_event_id_record_t>())
                    as ::core::ffi::c_int) as int32_t;
        }
    }
    return count;
}
unsafe extern "C" fn flecs_event_id_record_get_for(
    mut observable: *const ecs_observable_t,
    mut id: ecs_id_t,
    mut event: ecs_entity_t,
) -> *mut ecs_event_id_record_t {
    let mut er: *const ecs_event_record_t = flecs_event_record_get_if(observable, event);
    if er.is_null() {
        return ::core::ptr::null_mut::<ecs_event_id_record_t>();
    }
    return flecs_event_id_record_get(er, id);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observers_exist(
    mut observable: *const ecs_observable_t,
    mut id: ecs_id_t,
    mut event: ecs_entity_t,
) -> bool {
    let mut ider: *mut ecs_event_id_record_t = flecs_event_id_record_get_for(
        observable,
        id,
        event,
    );
    if ider.is_null() {
        return false_0 != 0;
    }
    return (*ider).observer_count - (*ider).up_notify_count > 0 as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_up_notify_observers_exist(
    mut observable: *const ecs_observable_t,
    mut id: ecs_id_t,
    mut event: ecs_entity_t,
) -> bool {
    let mut ider: *mut ecs_event_id_record_t = flecs_event_id_record_get_for(
        observable,
        id,
        event,
    );
    if ider.is_null() {
        return false_0 != 0;
    }
    return (*ider).up_notify_count > 0 as int32_t;
}
unsafe extern "C" fn flecs_emit_propagate_id_for_range(
    mut world: *mut ecs_world_t,
    mut it: *mut ecs_iter_t,
    mut cr: *mut ecs_component_record_t,
    mut trav: ecs_entity_t,
    mut iders: *mut *mut ecs_event_id_record_t,
    mut ider_count: int32_t,
    mut range: *mut ecs_table_range_t,
    mut notify: bool,
) {
    let mut table: *mut ecs_table_t = (*range).table;
    let mut count: int32_t = (*range).count;
    let mut offset: int32_t = (*range).offset;
    let mut owned: bool = !flecs_component_get_table(cr, table).is_null();
    let mut e: int32_t = 0;
    (*it).table = table;
    (*it).other_table = ::core::ptr::null_mut::<ecs_table_t>();
    (*it).offset = offset;
    (*it).count = count;
    (*it).up_fields = 1 as ecs_flags32_t;
    *((*it).columns as uintptr_t as *mut int16_t)
        .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int)
        as int16_t;
    if count != 0 {
        (*it).entities = (ecs_table_entities
            as unsafe extern "C" fn(*const ecs_table_t) -> *const ecs_entity_t)(table)
            .offset(offset as isize) as *const ecs_entity_t;
    }
    if notify {
        (*world).event_id += 1;
        (*it).event_cur = (*world).event_id;
    }
    let mut ider_i: int32_t = 0;
    ider_i = 0 as ::core::ffi::c_int as int32_t;
    while notify as ::core::ffi::c_int != 0 && ider_i < ider_count {
        let mut ider: *mut ecs_event_id_record_t = *iders.offset(ider_i as isize);
        if count != 0 {
            flecs_observers_invoke(world, &raw mut (*ider).up, it, table, trav);
            if !owned {
                flecs_observers_invoke(world, &raw mut (*ider).self_up, it, table, trav);
            }
        } else if (*ider).up_notify_count != 0 {
            flecs_observers_invoke_up_notify(
                world,
                &raw mut (*ider).up,
                it,
                table,
                trav,
            );
            if !owned {
                flecs_observers_invoke_up_notify(
                    world,
                    &raw mut (*ider).self_up,
                    it,
                    table,
                    trav,
                );
            }
        }
        ider_i += 1;
    }
    if (*(*table)._).traversable_count == 0 || owned as ::core::ffi::c_int != 0 {
        return;
    }
    let mut entities: *const ecs_entity_t = (*it).entities;
    e = 0 as ::core::ffi::c_int as int32_t;
    while e < count {
        let mut cr_t: *mut ecs_component_record_t = flecs_components_get(
            world,
            ECS_PAIR
                | (EcsWildcard << 32 as ::core::ffi::c_int)
                    .wrapping_add(*entities.offset(e as isize) as uint32_t as ecs_id_t),
        );
        if !cr_t.is_null() {
            flecs_emit_propagate(world, it, cr, cr_t, trav, iders, ider_count);
        }
        e += 1;
    }
}
unsafe extern "C" fn flecs_emit_propagate_id(
    mut world: *mut ecs_world_t,
    mut it: *mut ecs_iter_t,
    mut cr: *mut ecs_component_record_t,
    mut cur: *mut ecs_component_record_t,
    mut trav: ecs_entity_t,
    mut iders: *mut *mut ecs_event_id_record_t,
    mut ider_count: int32_t,
) {
    let mut event_cur: int32_t = (*it).event_cur;
    if flecs_component_has_non_fragmenting_childof(cur) {
        if !(trav == EcsChildOf) {
            ecs_assert_log_(
                7 as int32_t,
                b"trav == EcsChildOf\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                390 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if trav == EcsChildOf {} else {
                __assert_fail(
                    b"trav == EcsChildOf\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    390 as ::core::ffi::c_uint,
                    b"void flecs_emit_propagate_id(ecs_world_t *, ecs_iter_t *, ecs_component_record_t *, ecs_component_record_t *, ecs_entity_t, ecs_event_id_record_t **, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*cur).flags & EcsIdMarkedForDelete as ecs_flags32_t != 0 {
            return;
        }
        let mut notify: bool = false_0 != 0;
        let mut i: int32_t = 0 as int32_t;
        while i < ider_count {
            let mut ider: *mut ecs_event_id_record_t = *iders.offset(i as isize);
            if (*ider).observer_count > (*ider).up_notify_count {
                notify = true_0 != 0;
                break;
            } else {
                i += 1;
            }
        }
        let mut count: int32_t = ecs_vec_count(&raw mut (*(*cur).pair).ordered_children);
        let mut children: *const ecs_entity_t = ecs_vec_first(
            &raw mut (*(*cur).pair).ordered_children,
        ) as *const ecs_entity_t;
        let mut i_0: int32_t = 0 as int32_t;
        while i_0 < count {
            let mut r: *mut ecs_record_t = flecs_entities_get(
                world,
                *children.offset(i_0 as isize),
            );
            if r.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    409 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if !r.is_null() {} else {
                    __assert_fail(
                        b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        409 as ::core::ffi::c_uint,
                        b"void flecs_emit_propagate_id(ecs_world_t *, ecs_iter_t *, ecs_component_record_t *, ecs_component_record_t *, ecs_entity_t, ecs_event_id_record_t **, int32_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut table: *mut ecs_table_t = (*r).table;
            let mut fresh10: ecs_table_range_t = ecs_table_range_t {
                table: table,
                offset: ((*r).row & 0x7ffffff as uint32_t) as int32_t,
                count: 1 as int32_t,
            };
            flecs_emit_propagate_id_for_range(
                world,
                it,
                cr,
                trav,
                iders,
                ider_count,
                &raw mut fresh10,
                notify as ::core::ffi::c_int != 0
                    || (*table).flags & EcsTableHasParent as ecs_flags32_t == 0,
            );
            i_0 += 1;
        }
    } else {
        let mut idt: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
            elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
            remaining: 0,
            cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
            flags: 0,
        };
        flecs_table_cache_iter(
            &raw mut (*cur).cache,
            &raw mut idt,
            EcsTableEmpty as ecs_flags32_t | EcsTableNotEmpty as ecs_flags32_t,
        );
        let mut elem: *const ecs_table_cache_elem_t = ::core::ptr::null::<
            ecs_table_cache_elem_t,
        >();
        loop {
            elem = flecs_table_cache_next(&raw mut idt);
            if elem.is_null() {
                break;
            }
            let mut table_0: *mut ecs_table_t = (*elem).table;
            let mut fresh11: ecs_table_range_t = ecs_table_range_t {
                table: table_0,
                offset: 0,
                count: (ecs_table_count
                    as unsafe extern "C" fn(*const ecs_table_t) -> int32_t)(table_0),
            };
            flecs_emit_propagate_id_for_range(
                world,
                it,
                cr,
                trav,
                iders,
                ider_count,
                &raw mut fresh11,
                true_0 != 0,
            );
        }
    }
    (*it).event_cur = event_cur;
    (*it).up_fields = 0 as ecs_flags32_t;
}
unsafe extern "C" fn flecs_emit_propagate(
    mut world: *mut ecs_world_t,
    mut it: *mut ecs_iter_t,
    mut cr: *mut ecs_component_record_t,
    mut tgt_cr: *mut ecs_component_record_t,
    mut propagate_trav: ecs_entity_t,
    mut iders: *mut *mut ecs_event_id_record_t,
    mut ider_count: int32_t,
) {
    if tgt_cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"tgt_cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            449 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !tgt_cr.is_null() {} else {
            __assert_fail(
                b"tgt_cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                449 as ::core::ffi::c_uint,
                b"void flecs_emit_propagate(ecs_world_t *, ecs_iter_t *, ecs_component_record_t *, ecs_component_record_t *, ecs_entity_t, ecs_event_id_record_t **, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_should_log(3 as int32_t) {
        let mut idstr: *mut ::core::ffi::c_char = ecs_id_str(world, (*tgt_cr).id);
        ecs_log_(
            3 as int32_t,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            453 as int32_t,
            b"propagate events for %s\0" as *const u8 as *const ::core::ffi::c_char,
            idstr,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(idstr as *mut ::core::ffi::c_void);
    }
    ecs_log_push_(3 as int32_t);
    let mut cur: *mut ecs_component_record_t = tgt_cr;
    loop {
        cur = flecs_component_trav_next(cur);
        if cur.is_null() {
            break;
        }
        let mut trav: ecs_entity_t = (((*cur).id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
        if propagate_trav != 0 && propagate_trav != trav {
            if propagate_trav != EcsIsA {
                continue;
            }
        }
        flecs_emit_propagate_id(world, it, cr, cur, trav, iders, ider_count);
    }
    ecs_log_pop_(3 as int32_t);
}
unsafe extern "C" fn flecs_traversable_target_cr(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
) -> *mut ecs_component_record_t {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() || (*r).row & EcsEntityIsTraversable as uint32_t == 0 {
        return ::core::ptr::null_mut::<ecs_component_record_t>();
    }
    return flecs_components_get(
        world,
        ECS_PAIR
            | (EcsWildcard << 32 as ::core::ffi::c_int)
                .wrapping_add(entity as uint32_t as ecs_id_t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_emit_propagate_invalidate_tables(
    mut world: *mut ecs_world_t,
    mut tgt_cr: *mut ecs_component_record_t,
) {
    if tgt_cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"tgt_cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            493 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !tgt_cr.is_null() {} else {
            __assert_fail(
                b"tgt_cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                493 as ::core::ffi::c_uint,
                b"void flecs_emit_propagate_invalidate_tables(ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_should_log(3 as int32_t) {
        let mut idstr: *mut ::core::ffi::c_char = ecs_id_str(world, (*tgt_cr).id);
        ecs_log_(
            3 as int32_t,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            497 as int32_t,
            b"invalidate reachable cache for %s\0" as *const u8
                as *const ::core::ffi::c_char,
            idstr,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(idstr as *mut ::core::ffi::c_void);
    }
    let mut cur: *mut ecs_component_record_t = tgt_cr;
    loop {
        cur = flecs_component_trav_next(cur);
        if cur.is_null() {
            break;
        }
        let mut rc: *mut ecs_reachable_cache_t = &raw mut (*(*cur).pair).reachable;
        if (*rc).current != (*rc).generation {
            continue;
        }
        (*rc).generation += 1;
        if flecs_component_has_non_fragmenting_childof(cur) {
            let mut i: int32_t = 0;
            let mut count: int32_t = ecs_vec_count(
                &raw mut (*(*cur).pair).ordered_children,
            );
            let mut children: *mut ecs_entity_t = ecs_vec_first(
                &raw mut (*(*cur).pair).ordered_children,
            ) as *mut ecs_entity_t;
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut cr_t: *mut ecs_component_record_t = flecs_traversable_target_cr(
                    world,
                    *children.offset(i as isize),
                );
                if !cr_t.is_null() {
                    flecs_emit_propagate_invalidate_tables(world, cr_t);
                }
                i += 1;
            }
        } else {
            let mut idt: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
                elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                remaining: 0,
                cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                flags: 0,
            };
            if !flecs_table_cache_iter(
                &raw mut (*cur).cache,
                &raw mut idt,
                EcsTableEmpty as ecs_flags32_t | EcsTableNotEmpty as ecs_flags32_t,
            ) {
                continue;
            }
            let mut elem: *const ecs_table_cache_elem_t = ::core::ptr::null::<
                ecs_table_cache_elem_t,
            >();
            loop {
                elem = flecs_table_cache_next(&raw mut idt);
                if elem.is_null() {
                    break;
                }
                let mut tr: *const ecs_table_record_t = (*elem).tr;
                let mut table: *mut ecs_table_t = (*tr).hdr.table;
                if (*(*table)._).traversable_count == 0 {
                    continue;
                }
                let mut e: int32_t = 0;
                let mut entity_count: int32_t = ecs_table_count(table);
                let mut entities: *const ecs_entity_t = ecs_table_entities(table);
                e = 0 as ::core::ffi::c_int as int32_t;
                while e < entity_count {
                    let mut cr_t_0: *mut ecs_component_record_t = flecs_traversable_target_cr(
                        world,
                        *entities.offset(e as isize),
                    );
                    if !cr_t_0.is_null() {
                        flecs_emit_propagate_invalidate_tables(world, cr_t_0);
                    }
                    e += 1;
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_emit_propagate_invalidate(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut offset: int32_t,
    mut count: int32_t,
) {
    let mut entities: *const ecs_entity_t = (ecs_table_entities
        as unsafe extern "C" fn(*const ecs_table_t) -> *const ecs_entity_t)(table)
        .offset(offset as isize) as *const ecs_entity_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut cr_t: *mut ecs_component_record_t = flecs_traversable_target_cr(
            world,
            *entities.offset(i as isize),
        );
        if !cr_t.is_null() {
            flecs_emit_propagate_invalidate_tables(world, cr_t);
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_propagate_entities(
    mut world: *mut ecs_world_t,
    mut it: *mut ecs_iter_t,
    mut cr: *mut ecs_component_record_t,
    mut entities: *const ecs_entity_t,
    mut count: int32_t,
    mut src: ecs_entity_t,
    mut iders: *mut *mut ecs_event_id_record_t,
    mut ider_count: int32_t,
) {
    if count == 0 {
        return;
    }
    let mut old_src: ecs_entity_t = *(*it)
        .sources
        .offset(0 as ::core::ffi::c_int as isize);
    let mut old_table: *mut ecs_table_t = (*it).table;
    let mut old_other_table: *mut ecs_table_t = (*it).other_table;
    let mut old_entities: *const ecs_entity_t = (*it).entities;
    let mut old_count: int32_t = (*it).count;
    let mut old_offset: int32_t = (*it).offset;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut cr_t: *mut ecs_component_record_t = flecs_traversable_target_cr(
            world,
            *entities.offset(i as isize),
        );
        if !cr_t.is_null() {
            let mut e: ecs_entity_t = if src != 0 {
                src
            } else {
                *entities.offset(i as isize)
            };
            *(*it).sources.offset(0 as ::core::ffi::c_int as isize) = e;
            flecs_emit_propagate(
                world,
                it,
                cr,
                cr_t,
                0 as ecs_entity_t,
                iders,
                ider_count,
            );
        }
        i += 1;
    }
    (*it).table = old_table;
    (*it).other_table = old_other_table;
    (*it).entities = old_entities;
    (*it).count = old_count;
    (*it).offset = old_offset;
    *(*it).sources.offset(0 as ::core::ffi::c_int as isize) = old_src;
}
unsafe extern "C" fn flecs_emit_forward_id(
    mut world: *mut ecs_world_t,
    mut er: *const ecs_event_record_t,
    mut er_onset: *const ecs_event_record_t,
    mut emit_ids: *const ecs_type_t,
    mut it: *mut ecs_iter_t,
    mut table: *mut ecs_table_t,
    mut cr: *mut ecs_component_record_t,
    mut tgt: ecs_entity_t,
    mut tgt_table: *mut ecs_table_t,
    mut column: int32_t,
    mut trav: ecs_entity_t,
) {
    let mut id: ecs_id_t = (*cr).id;
    let mut event: ecs_entity_t = if !er.is_null() {
        (*er).event
    } else {
        0 as ecs_entity_t
    };
    let mut inherit: bool = trav == EcsIsA;
    let mut may_override: bool = inherit as ::core::ffi::c_int != 0 && event == EcsOnAdd
        && (*emit_ids).count > 1 as int32_t;
    let mut iders: [*mut ecs_event_id_record_t; 5] = [::core::ptr::null_mut::<
        ecs_event_id_record_t,
    >(); 5];
    let mut iders_onset: [*mut ecs_event_id_record_t; 5] = [::core::ptr::null_mut::<
        ecs_event_id_record_t,
    >(); 5];
    let mut ider_i: int32_t = 0;
    let mut ider_count: int32_t = flecs_event_observers_get(
        er,
        id,
        &raw mut iders as *mut *mut ecs_event_id_record_t,
    );
    let mut ider_onset_i: int32_t = 0;
    let mut ider_onset_count: int32_t = 0 as int32_t;
    if !er_onset.is_null() {
        ider_onset_count = flecs_event_observers_get(
            er_onset,
            id,
            &raw mut iders_onset as *mut *mut ecs_event_id_record_t,
        );
    }
    if !may_override && (ider_count == 0 && ider_onset_count == 0) {
        return;
    }
    let mut old_src: ecs_entity_t = *(*it)
        .sources
        .offset(0 as ::core::ffi::c_int as isize);
    *(*it).ids.offset(0 as ::core::ffi::c_int as isize) = id;
    *(*it).sources.offset(0 as ::core::ffi::c_int as isize) = tgt;
    (*it).event_id = id;
    *((*it).sizes as uintptr_t as *mut int32_t)
        .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int as int32_t;
    (*it).up_fields = 1 as ecs_flags32_t;
    let mut storage_i: int32_t = ecs_table_type_to_column_index(tgt_table, column);
    let ref mut fresh13 = *(*it).trs.offset(0 as ::core::ffi::c_int as isize);
    *fresh13 = (*(*tgt_table)._).records.offset(column as isize)
        as *mut ecs_table_record_t;
    *((*it).columns as uintptr_t as *mut int16_t)
        .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int)
        as int16_t;
    if storage_i != -(1 as int32_t) {
        let mut c: *mut ecs_column_t = (*tgt_table)
            .data
            .columns
            .offset(storage_i as isize) as *mut ecs_column_t;
        if (*cr).type_info.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cr->type_info != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                658 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(*cr).type_info.is_null() {} else {
                __assert_fail(
                    b"cr->type_info != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    658 as ::core::ffi::c_uint,
                    b"void flecs_emit_forward_id(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *, ecs_entity_t, ecs_table_t *, int32_t, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        *((*it).sizes as uintptr_t as *mut int32_t)
            .offset(0 as ::core::ffi::c_int as isize) = (*(*c).ti).size as int32_t;
    }
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
    let mut owned: bool = !tr.is_null();
    ider_i = 0 as ::core::ffi::c_int as int32_t;
    while ider_i < ider_count {
        let mut ider: *mut ecs_event_id_record_t = iders[ider_i as usize];
        if !((*ider).observer_count == (*ider).up_notify_count) {
            flecs_observers_invoke_skip_up_notify(
                world,
                &raw mut (*ider).up,
                it,
                table,
                trav,
            );
            if !owned {
                flecs_observers_invoke_skip_up_notify(
                    world,
                    &raw mut (*ider).self_up,
                    it,
                    table,
                    trav,
                );
            }
        }
        ider_i += 1;
    }
    if storage_i != -(1 as int32_t) {
        if ider_onset_count != 0 {
            (*it).event = (*er_onset).event;
            ider_onset_i = 0 as ::core::ffi::c_int as int32_t;
            while ider_onset_i < ider_onset_count {
                let mut ider_0: *mut ecs_event_id_record_t = iders_onset[ider_onset_i
                    as usize];
                flecs_observers_invoke(world, &raw mut (*ider_0).up, it, table, trav);
                if !owned {
                    flecs_observers_invoke(
                        world,
                        &raw mut (*ider_0).self_up,
                        it,
                        table,
                        trav,
                    );
                }
                ider_onset_i += 1;
            }
            (*it).event = event;
        }
    }
    *(*it).sources.offset(0 as ::core::ffi::c_int as isize) = old_src;
    (*it).up_fields = 0 as ecs_flags32_t;
}
unsafe extern "C" fn flecs_reachable_cache_ensure(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut depth: int32_t,
    mut validate: bool,
) {
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            714 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*cr).pair.is_null() {} else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                714 as ::core::ffi::c_uint,
                b"void flecs_reachable_cache_ensure(ecs_world_t *, ecs_component_record_t *, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut rc: *mut ecs_reachable_cache_t = &raw mut (*(*cr).pair).reachable;
    if (*rc).current == (*rc).generation {
        return;
    }
    if depth >= FLECS_DAG_DEPTH_MAX as int32_t {
        ecs_abort_(
            13 as int32_t,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            721 as int32_t,
            b"cycle in traversable relationship\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
        abort();
    }
    let mut a: *mut ecs_allocator_t = &raw mut (*world).allocator;
    ecs_vec_reset(
        a as *mut ecs_allocator_t,
        &raw mut (*rc).ids,
        ::core::mem::size_of::<ecs_reachable_elem_t>() as ecs_size_t,
    );
    let mut tgt: ecs_entity_t = flecs_entity_index_get_alive(
        &raw mut (*world).store.entity_index,
        (*cr).id as uint32_t as uint64_t,
    ) as ecs_entity_t;
    let mut r: *mut ecs_record_t = if tgt != 0 {
        flecs_entity_index_try_get(&raw mut (*world).store.entity_index, tgt as uint64_t)
    } else {
        ::core::ptr::null_mut::<ecs_record_t>()
    };
    let mut table: *mut ecs_table_t = if !r.is_null() {
        (*r).table
    } else {
        ::core::ptr::null_mut::<ecs_table_t>()
    };
    let mut trav: ecs_entity_t = (((*cr).id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
    if !table.is_null() {
        let mut i: int32_t = 0 as int32_t;
        while i < (*table).type_0.count {
            let mut tr: *const ecs_table_record_t = (*(*table)._)
                .records
                .offset(i as isize) as *mut ecs_table_record_t;
            let mut cur: *mut ecs_component_record_t = (*tr).hdr.cr
                as *mut ecs_component_record_t;
            let mut id: ecs_id_t = (*cur).id;
            if !(trav == EcsIsA
                && (*cur).flags & EcsIdOnInstantiateInherit as ecs_flags32_t == 0)
            {
                if (id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_PAIR as ::core::ffi::c_ulonglong
                    || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                    && (((id as ::core::ffi::c_ulonglong
                        & !((0xff as ::core::ffi::c_ulonglong)
                            << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                        as uint32_t as ecs_entity_t == trav
                        || ((id as ::core::ffi::c_ulonglong
                            & !((0xff as ::core::ffi::c_ulonglong)
                                << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                            as uint32_t as ecs_entity_t == EcsIsA)
                    || trav == EcsChildOf && id == FLECS_IDEcsParentID_
                {
                    if id == FLECS_IDEcsParentID_ {
                        let mut parent: *const EcsParent = ecs_get_id(
                            world,
                            tgt,
                            FLECS_IDEcsParentID_ as ecs_id_t,
                        ) as *const EcsParent;
                        if parent.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"parent != NULL\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                746 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_0: {
                            if !parent.is_null() {} else {
                                __assert_fail(
                                    b"parent != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    746 as ::core::ffi::c_uint,
                                    b"void flecs_reachable_cache_ensure(ecs_world_t *, ecs_component_record_t *, int32_t, _Bool)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        cur = flecs_components_get(
                            world,
                            ECS_PAIR
                                | (EcsChildOf << 32 as ::core::ffi::c_int)
                                    .wrapping_add((*parent).value as uint32_t as ecs_id_t),
                        );
                        if cur.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"cur != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                748 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_1: {
                            if !cur.is_null() {} else {
                                __assert_fail(
                                    b"cur != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    748 as ::core::ffi::c_uint,
                                    b"void flecs_reachable_cache_ensure(ecs_world_t *, ecs_component_record_t *, int32_t, _Bool)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                    }
                    flecs_reachable_cache_ensure(
                        world,
                        cur,
                        depth + 1 as int32_t,
                        true_0 != 0,
                    );
                    let mut ids: *const ecs_vec_t = &raw mut (*(*cur).pair)
                        .reachable
                        .ids;
                    let mut elems: *const ecs_reachable_elem_t = ecs_vec_first(ids)
                        as *const ecs_reachable_elem_t;
                    let mut j: int32_t = 0 as int32_t;
                    while j < ecs_vec_count(ids) {
                        if flecs_component_get_table(
                                (*(*elems.offset(j as isize)).tr).hdr.cr,
                                table,
                            )
                            .is_null()
                        {
                            let mut elem: *mut ecs_reachable_elem_t = ecs_vec_append(
                                a as *mut ecs_allocator_t,
                                &raw mut (*rc).ids,
                                ::core::mem::size_of::<ecs_reachable_elem_t>() as ecs_size_t,
                            ) as *mut ecs_reachable_elem_t;
                            *elem = *elems.offset(j as isize);
                        }
                        j += 1;
                    }
                } else {
                    let mut elem_0: *mut ecs_reachable_elem_t = ecs_vec_append(
                        a as *mut ecs_allocator_t,
                        &raw mut (*rc).ids,
                        ::core::mem::size_of::<ecs_reachable_elem_t>() as ecs_size_t,
                    ) as *mut ecs_reachable_elem_t;
                    *elem_0 = ecs_reachable_elem_t {
                        tr: tr,
                        record: r,
                        src: tgt,
                        id: id,
                        table: ::core::ptr::null_mut::<ecs_table_t>(),
                    };
                    (*elem_0).table = table;
                }
            }
            i += 1;
        }
    }
    if validate {
        (*rc).current = (*rc).generation;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_reachable_cache_get(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) -> *const ecs_vec_t {
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            786 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*cr).pair.is_null() {} else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                786 as ::core::ffi::c_uint,
                b"const ecs_vec_t *flecs_reachable_cache_get(ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut rc: *mut ecs_reachable_cache_t = &raw mut (*(*cr).pair).reachable;
    if (*rc).current != (*rc).generation {
        if (*world).flags & EcsWorldMultiThreaded as ecs_flags32_t != 0 {
            return ::core::ptr::null::<ecs_vec_t>();
        }
        flecs_reachable_cache_ensure(world, cr, 0 as int32_t, true_0 != 0);
    }
    return &raw mut (*rc).ids;
}
unsafe extern "C" fn flecs_emit_forward(
    mut world: *mut ecs_world_t,
    mut er: *const ecs_event_record_t,
    mut er_onset: *const ecs_event_record_t,
    mut emit_ids: *const ecs_type_t,
    mut it: *mut ecs_iter_t,
    mut table: *mut ecs_table_t,
    mut cr: *mut ecs_component_record_t,
) {
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            808 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*cr).pair.is_null() {} else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                808 as ::core::ffi::c_uint,
                b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut rc: *mut ecs_reachable_cache_t = &raw mut (*(*cr).pair).reachable;
    flecs_reachable_cache_ensure(
        world,
        cr,
        0 as int32_t,
        (*it).event == EcsOnAdd || (*it).event == EcsOnRemove,
    );
    let mut trav: ecs_entity_t = (((*cr).id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
    let mut elems: *mut ecs_reachable_elem_t = ecs_vec_first(&raw mut (*rc).ids)
        as *mut ecs_reachable_elem_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*rc).ids);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut elem: *mut ecs_reachable_elem_t = elems.offset(i as isize)
            as *mut ecs_reachable_elem_t;
        let mut tr: *const ecs_table_record_t = (*elem).tr;
        if tr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"tr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                821 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !tr.is_null() {} else {
                __assert_fail(
                    b"tr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    821 as ::core::ffi::c_uint,
                    b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut rc_cr: *mut ecs_component_record_t = (*tr).hdr.cr
            as *mut ecs_component_record_t;
        let mut r: *mut ecs_record_t = (*elem).record;
        if !((*rc_cr).id == (*elem).id) {
            ecs_assert_log_(
                7 as int32_t,
                b"rc_cr->id == elem->id\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                825 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*rc_cr).id == (*elem).id {} else {
                __assert_fail(
                    b"rc_cr->id == elem->id\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    825 as ::core::ffi::c_uint,
                    b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if r.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                826 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !r.is_null() {} else {
                __assert_fail(
                    b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    826 as ::core::ffi::c_uint,
                    b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(flecs_entities_get(world, (*elem).src) == r) {
            ecs_assert_log_(
                7 as int32_t,
                b"flecs_entities_get(world, elem->src) == r\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                828 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if flecs_entities_get(world, (*elem).src) == r {} else {
                __assert_fail(
                    b"flecs_entities_get(world, elem->src) == r\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    828 as ::core::ffi::c_uint,
                    b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*r).table == (*elem).table) {
            ecs_assert_log_(
                7 as int32_t,
                b"r->table == elem->table\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                829 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if (*r).table == (*elem).table {} else {
                __assert_fail(
                    b"r->table == elem->table\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    829 as ::core::ffi::c_uint,
                    b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_emit_forward_id(
            world,
            er,
            er_onset,
            emit_ids,
            it,
            table,
            rc_cr,
            (*elem).src,
            (*r).table,
            (*tr).index as int32_t,
            trav,
        );
        i += 1;
    }
    if (*(*table)._).traversable_count != 0 {
        let mut entities: *const ecs_entity_t = ecs_table_entities(table);
        entities = (entities as uintptr_t)
            .wrapping_add(
                (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t
                    * (*it).offset as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *const ecs_entity_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < (*it).count {
            let mut r_0: *mut ecs_record_t = flecs_entities_get(
                world,
                *entities.offset(i as isize),
            );
            if (*r_0).row & EcsEntityIsTraversable as uint32_t != 0 {
                break;
            }
            i += 1;
        }
        if i != (*it).count {
            elems = ecs_vec_first(&raw mut (*rc).ids) as *mut ecs_reachable_elem_t;
            count = ecs_vec_count(&raw mut (*rc).ids);
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut elem_0: *mut ecs_reachable_elem_t = elems.offset(i as isize)
                    as *mut ecs_reachable_elem_t;
                let mut tr_0: *const ecs_table_record_t = (*elem_0).tr;
                if tr_0.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        853 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_5: {
                    if !tr_0.is_null() {} else {
                        __assert_fail(
                            b"tr != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            853 as ::core::ffi::c_uint,
                            b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut rc_cr_0: *mut ecs_component_record_t = (*tr_0).hdr.cr
                    as *mut ecs_component_record_t;
                let mut r_1: *mut ecs_record_t = (*elem_0).record;
                if !((*rc_cr_0).id == (*elem_0).id) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"rc_cr->id == elem->id\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        857 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_6: {
                    if (*rc_cr_0).id == (*elem_0).id {} else {
                        __assert_fail(
                            b"rc_cr->id == elem->id\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            857 as ::core::ffi::c_uint,
                            b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if r_1.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        858 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_7: {
                    if !r_1.is_null() {} else {
                        __assert_fail(
                            b"r != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            858 as ::core::ffi::c_uint,
                            b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if !(flecs_entities_get(world, (*elem_0).src) == r_1) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"flecs_entities_get(world, elem->src) == r\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        860 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_8: {
                    if flecs_entities_get(world, (*elem_0).src) == r_1 {} else {
                        __assert_fail(
                            b"flecs_entities_get(world, elem->src) == r\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            860 as ::core::ffi::c_uint,
                            b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if !((*r_1).table == (*elem_0).table) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"r->table == elem->table\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        861 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_9: {
                    if (*r_1).table == (*elem_0).table {} else {
                        __assert_fail(
                            b"r->table == elem->table\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            861 as ::core::ffi::c_uint,
                            b"void flecs_emit_forward(ecs_world_t *, const ecs_event_record_t *, const ecs_event_record_t *, const ecs_type_t *, ecs_iter_t *, ecs_table_t *, ecs_component_record_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if flecs_component_get_table(rc_cr_0, (*it).table).is_null() {
                    let mut iders: [*mut ecs_event_id_record_t; 5] = [
                        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
                        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
                        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
                        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
                        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
                    ];
                    let mut ider_count: int32_t = flecs_event_observers_get(
                        er,
                        (*rc_cr_0).id,
                        &raw mut iders as *mut *mut ecs_event_id_record_t,
                    );
                    *(*it).ids.offset(0 as ::core::ffi::c_int as isize) = (*rc_cr_0).id;
                    (*it).event_id = (*rc_cr_0).id;
                    let ref mut fresh12 = *(*it)
                        .trs
                        .offset(0 as ::core::ffi::c_int as isize);
                    *fresh12 = tr_0;
                    *((*it).columns as uintptr_t as *mut int16_t)
                        .offset(0 as ::core::ffi::c_int as isize) = (if !tr_0.is_null() {
                        (*tr_0).column as ::core::ffi::c_int
                    } else {
                        -(1 as ::core::ffi::c_int)
                    }) as int16_t;
                    *((*it).sizes as uintptr_t as *mut int32_t)
                        .offset(0 as ::core::ffi::c_int as isize) = 0
                        as ::core::ffi::c_int as int32_t;
                    if !(*rc_cr_0).type_info.is_null() {
                        *((*it).sizes as uintptr_t as *mut int32_t)
                            .offset(0 as ::core::ffi::c_int as isize) = (*(*rc_cr_0)
                            .type_info)
                            .size as int32_t;
                    }
                    flecs_propagate_entities(
                        world,
                        it,
                        rc_cr_0,
                        (*it).entities,
                        (*it).count,
                        (*elem_0).src,
                        &raw mut iders as *mut *mut ecs_event_id_record_t,
                        ider_count,
                    );
                }
                i += 1;
            }
        }
    }
}
unsafe extern "C" fn flecs_emit_on_set_for_override_on_add(
    mut world: *mut ecs_world_t,
    mut er_onset: *const ecs_event_record_t,
    mut evtx: int32_t,
    mut it: *mut ecs_iter_t,
    mut id: ecs_id_t,
    mut cr: *mut ecs_component_record_t,
    mut table: *mut ecs_table_t,
) {
    let mut storage: ecs_ref_t = ecs_ref_t {
        entity: 0,
        table_id: 0,
        table_version_fast: 0,
        table_version: 0,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        id: 0,
    };
    let mut o: *const ecs_ref_t = flecs_table_get_override(
        world,
        table,
        id,
        cr,
        &raw mut storage,
    );
    if o.is_null() {
        return;
    }
    let mut base: ecs_entity_t = (*o).entity;
    let mut other: *mut ecs_table_t = (*it).other_table;
    if !other.is_null() {
        if ecs_table_has_id(
            world,
            other,
            ECS_PAIR
                | (EcsIsA << 32 as ::core::ffi::c_int)
                    .wrapping_add(base as uint32_t as ecs_id_t),
        ) {
            return;
        }
    }
    let mut iders_set: [*mut ecs_event_id_record_t; 5] = [
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
    ];
    let mut ider_set_i: int32_t = 0;
    let mut ider_set_count: int32_t = flecs_event_observers_get(
        er_onset,
        id,
        &raw mut iders_set as *mut *mut ecs_event_id_record_t,
    );
    if ider_set_count == 0 {
        return;
    }
    *(*it).ids.offset(0 as ::core::ffi::c_int as isize) = id;
    (*it).event_id = id;
    let ref mut fresh9 = *(*it).trs.offset(0 as ::core::ffi::c_int as isize);
    *fresh9 = flecs_component_get_table(cr, table);
    *((*it).columns as uintptr_t as *mut int16_t)
        .offset(0 as ::core::ffi::c_int as isize) = (if !(*(*it)
        .trs
        .offset(0 as ::core::ffi::c_int as isize))
        .is_null()
    {
        (**(*it).trs.offset(0 as ::core::ffi::c_int as isize)).column
            as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    }) as int16_t;
    *(*it).sources.offset(0 as ::core::ffi::c_int as isize) = 0 as ecs_entity_t;
    if !(!cr.is_null() && !(*cr).type_info.is_null()) {
        ecs_assert_log_(
            7 as int32_t,
            b"cr && cr->type_info\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            938 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() && !(*cr).type_info.is_null() {} else {
            __assert_fail(
                b"cr && cr->type_info\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                938 as ::core::ffi::c_uint,
                b"void flecs_emit_on_set_for_override_on_add(ecs_world_t *, const ecs_event_record_t *, int32_t, ecs_iter_t *, ecs_id_t, ecs_component_record_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *((*it).sizes as uintptr_t as *mut ecs_size_t)
        .offset(0 as ::core::ffi::c_int as isize) = (*(*cr).type_info).size;
    ider_set_i = 0 as ::core::ffi::c_int as int32_t;
    while ider_set_i < ider_set_count {
        let mut ider: *mut ecs_event_id_record_t = iders_set[ider_set_i as usize];
        flecs_observers_invoke(
            world,
            &raw mut (*ider).self_0,
            it,
            table,
            0 as ecs_entity_t,
        );
        if !((*it).event_cur == evtx) {
            ecs_assert_log_(
                7 as int32_t,
                b"it->event_cur == evtx\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                945 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*it).event_cur == evtx {} else {
                __assert_fail(
                    b"it->event_cur == evtx\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    945 as ::core::ffi::c_uint,
                    b"void flecs_emit_on_set_for_override_on_add(ecs_world_t *, const ecs_event_record_t *, int32_t, ecs_iter_t *, ecs_id_t, ecs_component_record_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_observers_invoke(
            world,
            &raw mut (*ider).self_up,
            it,
            table,
            0 as ecs_entity_t,
        );
        if !((*it).event_cur == evtx) {
            ecs_assert_log_(
                7 as int32_t,
                b"it->event_cur == evtx\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                947 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*it).event_cur == evtx {} else {
                __assert_fail(
                    b"it->event_cur == evtx\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    947 as ::core::ffi::c_uint,
                    b"void flecs_emit_on_set_for_override_on_add(ecs_world_t *, const ecs_event_record_t *, int32_t, ecs_iter_t *, ecs_id_t, ecs_component_record_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        ider_set_i += 1;
    }
}
unsafe extern "C" fn flecs_emit_on_set_for_override_on_remove(
    mut world: *mut ecs_world_t,
    mut er_onset: *const ecs_event_record_t,
    mut evtx: int32_t,
    mut it: *mut ecs_iter_t,
    mut id: ecs_id_t,
    mut cr: *mut ecs_component_record_t,
    mut table: *mut ecs_table_t,
) {
    let mut storage: ecs_ref_t = ecs_ref_t {
        entity: 0,
        table_id: 0,
        table_version_fast: 0,
        table_version: 0,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        id: 0,
    };
    let mut o: *const ecs_ref_t = flecs_table_get_override(
        world,
        table,
        id,
        cr,
        &raw mut storage,
    );
    if o.is_null() {
        return;
    }
    let mut iders_set: [*mut ecs_event_id_record_t; 5] = [
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
    ];
    let mut ider_set_i: int32_t = 0;
    let mut ider_set_count: int32_t = flecs_event_observers_get(
        er_onset,
        id,
        &raw mut iders_set as *mut *mut ecs_event_id_record_t,
    );
    if ider_set_count == 0 {
        return;
    }
    let mut base: ecs_entity_t = (*o).entity;
    if !(base != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"base != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            978 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if base != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"base != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                978 as ::core::ffi::c_uint,
                b"void flecs_emit_on_set_for_override_on_remove(ecs_world_t *, const ecs_event_record_t *, int32_t, ecs_iter_t *, ecs_id_t, ecs_component_record_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut base_r: *mut ecs_record_t = flecs_entities_get(world, base);
    let mut base_tr: *const ecs_table_record_t = flecs_component_get_table(
        cr,
        (*base_r).table,
    );
    *(*it).ids.offset(0 as ::core::ffi::c_int as isize) = id;
    (*it).event_id = id;
    *(*it).sources.offset(0 as ::core::ffi::c_int as isize) = base;
    let ref mut fresh2 = *(*it).trs.offset(0 as ::core::ffi::c_int as isize);
    *fresh2 = base_tr;
    *((*it).columns as uintptr_t as *mut int16_t)
        .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int)
        as int16_t;
    (*it).up_fields = 1 as ecs_flags32_t;
    if !(!cr.is_null() && !(*cr).type_info.is_null()) {
        ecs_assert_log_(
            7 as int32_t,
            b"cr && cr->type_info\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            991 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !cr.is_null() && !(*cr).type_info.is_null() {} else {
            __assert_fail(
                b"cr && cr->type_info\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                991 as ::core::ffi::c_uint,
                b"void flecs_emit_on_set_for_override_on_remove(ecs_world_t *, const ecs_event_record_t *, int32_t, ecs_iter_t *, ecs_id_t, ecs_component_record_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *((*it).sizes as uintptr_t as *mut ecs_size_t)
        .offset(0 as ::core::ffi::c_int as isize) = (*(*cr).type_info).size;
    ider_set_i = 0 as ::core::ffi::c_int as int32_t;
    while ider_set_i < ider_set_count {
        let mut ider: *mut ecs_event_id_record_t = iders_set[ider_set_i as usize];
        flecs_observers_invoke(world, &raw mut (*ider).self_up, it, table, EcsIsA);
        if !((*it).event_cur == evtx) {
            ecs_assert_log_(
                7 as int32_t,
                b"it->event_cur == evtx\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                998 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*it).event_cur == evtx {} else {
                __assert_fail(
                    b"it->event_cur == evtx\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    998 as ::core::ffi::c_uint,
                    b"void flecs_emit_on_set_for_override_on_remove(ecs_world_t *, const ecs_event_record_t *, int32_t, ecs_iter_t *, ecs_id_t, ecs_component_record_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_observers_invoke(world, &raw mut (*ider).up, it, table, EcsIsA);
        if !((*it).event_cur == evtx) {
            ecs_assert_log_(
                7 as int32_t,
                b"it->event_cur == evtx\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1000 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if (*it).event_cur == evtx {} else {
                __assert_fail(
                    b"it->event_cur == evtx\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1000 as ::core::ffi::c_uint,
                    b"void flecs_emit_on_set_for_override_on_remove(ecs_world_t *, const ecs_event_record_t *, int32_t, ecs_iter_t *, ecs_id_t, ecs_component_record_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        ider_set_i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_emit(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_world_t,
    mut desc: *mut ecs_event_desc_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1014 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1014 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1014 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1014 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1015 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1015 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc).event != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->event != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1016 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*desc).event != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"desc->event != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1016 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc).event != EcsWildcard) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->event != EcsWildcard\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1017 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*desc).event != EcsWildcard {} else {
            __assert_fail(
                b"desc->event != EcsWildcard\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1017 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*desc).ids.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->ids != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1018 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !(*desc).ids.is_null() {} else {
            __assert_fail(
                b"desc->ids != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1018 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*(*desc).ids).count != 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->ids->count != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1019 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if (*(*desc).ids).count != 0 as int32_t {} else {
            __assert_fail(
                b"desc->ids->count != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1019 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*desc).table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1020 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_6: {
        if !(*desc).table.is_null() {} else {
            __assert_fail(
                b"desc->table != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1020 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*desc).observable.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->observable != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1021 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_7: {
        if !(*desc).observable.is_null() {} else {
            __assert_fail(
                b"desc->observable != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1021 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut t: ecs_time_t = ecs_time_t {
        sec: 0 as uint32_t,
        nanosec: 0,
    };
    let mut measure_time: bool = (*world).flags
        & EcsWorldMeasureSystemTime as ecs_flags32_t != 0;
    if measure_time {
        ecs_time_measure(&raw mut t);
    }
    let mut ids: *const ecs_type_t = (*desc).ids;
    let mut event: ecs_entity_t = (*desc).event;
    let mut table: *mut ecs_table_t = (*desc).table;
    let mut other_table: *mut ecs_table_t = (*desc).other_table;
    let mut offset: int32_t = (*desc).offset;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*desc).count;
    let mut table_flags: ecs_flags32_t = (*table).flags;
    let mut table_event: bool = (*desc).flags & EcsEventTableOnly as ecs_flags32_t != 0;
    if count == 0 && !table_event {
        count = ecs_table_count(table) - offset;
    }
    (*world).event_id += 1;
    let mut evtx: int32_t = (*world).event_id;
    let mut ids_cache: ecs_id_t = 0 as ecs_id_t;
    let mut sizes_cache: ecs_size_t = 0 as ecs_size_t;
    let mut trs_cache: *const ecs_table_record_t = ::core::ptr::null::<
        ecs_table_record_t,
    >();
    let mut sources_cache: ecs_entity_t = 0 as ecs_entity_t;
    let mut columns_cache: int16_t = -(1 as ::core::ffi::c_int) as int16_t;
    let mut it: ecs_iter_t = ecs_iter_t {
        stage: *(*world).stages.offset(0 as ::core::ffi::c_int as isize)
            as *mut ecs_world_t,
        world: world,
        offset: offset,
        count: count,
        entities: ::core::ptr::null::<ecs_entity_t>(),
        ptrs: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        trs: &raw mut trs_cache,
        columns: &raw mut columns_cache,
        sizes: &raw mut sizes_cache,
        table: table,
        other_table: other_table,
        ids: &raw mut ids_cache,
        sources: &raw mut sources_cache,
        constrained_vars: 0,
        set_fields: 0,
        ref_fields: 0,
        row_fields: 0,
        up_fields: 0,
        system: 0,
        event: event,
        event_id: 0,
        event_cur: evtx,
        field_count: 1 as int8_t,
        term_index: 0,
        query: ::core::ptr::null::<ecs_query_t>(),
        param: (*desc).param as uintptr_t as *mut ::core::ffi::c_void,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        delta_time: 0.,
        delta_system_time: 0.,
        frame_offset: 0,
        flags: (*desc).flags | EcsIterIsValid as ecs_flags32_t,
        interrupted_by: 0,
        priv_: ecs_iter_private_t {
            iter: C2RustUnnamed_1 {
                query: ecs_query_iter_t {
                    vars: ::core::ptr::null_mut::<ecs_var_t>(),
                    query_vars: ::core::ptr::null::<ecs_query_var_t>(),
                    ops: ::core::ptr::null::<ecs_query_op_t>(),
                    op_ctx: ::core::ptr::null_mut::<ecs_query_op_ctx_t>(),
                    written: ::core::ptr::null_mut::<uint64_t>(),
                    profile: ::core::ptr::null_mut::<ecs_query_op_profile_t>(),
                    op: 0,
                    group: ::core::ptr::null_mut::<ecs_query_cache_group_t>(),
                    tables: ::core::ptr::null_mut::<ecs_vec_t>(),
                    all_tables: ::core::ptr::null_mut::<ecs_vec_t>(),
                    elem: ::core::ptr::null_mut::<ecs_query_cache_match_t>(),
                    cur: 0,
                    all_cur: 0,
                    iter_single_group: false,
                    trivial: ecs_query_trivial_ctx_t {
                        it: ecs_table_cache_iter_t {
                            elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                            remaining: 0,
                            cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                            flags: 0,
                        },
                        tr: ::core::ptr::null::<ecs_table_record_t>(),
                        start_from: 0,
                        first_to_eval: 0,
                    },
                },
            },
            entity_iter: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            stack_cursor: ::core::ptr::null_mut::<ecs_stack_cursor_t>(),
        },
        next: None,
        callback: None,
        fini: None,
        chain_it: ::core::ptr::null_mut::<ecs_iter_t>(),
    };
    let mut observable: *mut ecs_observable_t = flecs_get_observable((*desc).observable);
    if observable.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"observable != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1081 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_8: {
        if !observable.is_null() {} else {
            __assert_fail(
                b"observable != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1081 as ::core::ffi::c_uint,
                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut er: *const ecs_event_record_t = flecs_event_record_get_if(observable, event);
    let mut wcer: *const ecs_event_record_t = flecs_event_record_get_if(
        observable,
        EcsWildcard,
    );
    let mut er_onset: *const ecs_event_record_t = flecs_event_record_get_if(
        observable,
        EcsOnSet,
    );
    if count != 0 {
        it.entities = (ecs_table_entities
            as unsafe extern "C" fn(*const ecs_table_t) -> *const ecs_entity_t)(table)
            .offset(offset as isize) as *const ecs_entity_t;
    }
    let mut id_count: int32_t = (*ids).count;
    let mut id_array: *mut ecs_id_t = (*ids).array;
    let mut do_on_set: bool = (*desc).flags & EcsEventNoOnSet as ecs_flags32_t == 0;
    let mut can_override_on_add: bool = count != 0
        && do_on_set as ::core::ffi::c_int != 0 && event == EcsOnAdd
        && table_flags & EcsTableHasIsA as ecs_flags32_t != 0;
    let mut can_override_on_remove: bool = count != 0
        && do_on_set as ::core::ffi::c_int != 0 && event == EcsOnRemove
        && !it.other_table.is_null()
        && (*it.other_table).flags & EcsTableHasIsA as ecs_flags32_t != 0;
    let mut can_forward: bool = true_0 != 0;
    let mut has_observed: bool = table_flags & EcsTableHasTraversable as ecs_flags32_t
        != 0;
    let mut iders: [*mut ecs_event_id_record_t; 5] = [
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
        ::core::ptr::null_mut::<ecs_event_id_record_t>(),
    ];
    let mut dummy_tr: ecs_table_record_t = ecs_table_record_t {
        hdr: ecs_table_cache_hdr_t {
            cr: ::core::ptr::null_mut::<ecs_component_record_t>(),
            table: ::core::ptr::null_mut::<ecs_table_t>(),
        },
        index: 0,
        count: 0,
        column: 0,
    };
    loop {
        let mut current_block_147: u64;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < id_count {
            let mut id: ecs_id_t = *id_array.offset(i as isize);
            if !(id != EcsAny && ecs_id_is_wildcard(id) as ::core::ffi::c_int != 0) {
                if id == FLECS_IDEcsParentID_ && !table_event
                    && can_forward as ::core::ffi::c_int != 0
                    && (*table).flags & EcsTableHasParent as ecs_flags32_t != 0
                {
                    let mut pdesc: ecs_event_desc_t = *desc;
                    pdesc.event = if event == EcsOnSet { EcsOnAdd } else { event };
                    pdesc.set_ptr = NULL;
                    let mut pair: ecs_id_t = 0;
                    let mut type_0: ecs_type_t = ecs_type_t {
                        array: &raw mut pair,
                        count: 1 as int32_t,
                    };
                    pdesc.ids = &raw mut type_0;
                    let mut parents: *const EcsParent = ecs_table_get_column(
                        table,
                        *(*table).component_map.offset(FLECS_IDEcsParentID_ as isize)
                            as int32_t - 1 as int32_t,
                        it.offset,
                    ) as *const EcsParent;
                    let mut pcount: int32_t = (*desc).count;
                    pdesc.count = 1 as ::core::ffi::c_int as int32_t;
                    let mut p: int32_t = 0 as int32_t;
                    while p < pcount {
                        let mut parent: ecs_entity_t = (*parents.offset(p as isize))
                            .value;
                        if parent != 0
                            && flecs_entity_index_is_alive(
                                &raw mut (*world).store.entity_index,
                                parent as uint64_t,
                            ) as ::core::ffi::c_int != 0
                        {
                            pair = ECS_PAIR
                                | (EcsChildOf << 32 as ::core::ffi::c_int)
                                    .wrapping_add(parent as uint32_t as ecs_id_t);
                            pdesc.offset = (*desc).offset + p;
                            flecs_emit(world, stage, &raw mut pdesc);
                        }
                        p += 1;
                    }
                }
                let mut ider_i: int32_t = 0;
                let mut ider_count: int32_t = 0 as int32_t;
                let mut cr: *mut ecs_component_record_t = flecs_components_get(
                    world,
                    id,
                );
                if !cr.is_null() {
                    let mut cr_flags: ecs_flags32_t = (*cr).flags;
                    if can_forward as ::core::ffi::c_int != 0
                        && (id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                            == ECS_PAIR as ::core::ffi::c_ulonglong
                            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                        && cr_flags & EcsIdTraversable as ecs_flags32_t != 0
                    {
                        let mut er_fwd: *const ecs_event_record_t = ::core::ptr::null::<
                            ecs_event_record_t,
                        >();
                        if ((id as ::core::ffi::c_ulonglong
                            & !((0xff as ::core::ffi::c_ulonglong)
                                << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                            as uint32_t as ecs_entity_t == EcsIsA
                        {
                            if event == EcsOnAdd || event == EcsOnRemove {
                                flecs_components_on_isa_change(
                                    world,
                                    table,
                                    (ecs_table_entities
                                        as unsafe extern "C" fn(
                                            *const ecs_table_t,
                                        ) -> *const ecs_entity_t)(table)
                                        .offset(offset as isize) as *const ecs_entity_t,
                                    count,
                                    event == EcsOnAdd
                                        || !it.other_table.is_null()
                                            && (*it.other_table).flags & EcsTableHasIsA as ecs_flags32_t
                                                != 0,
                                );
                            }
                            if event == EcsOnAdd {
                                if (**(*world)
                                    .stages
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .base == 0
                                {
                                    let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
                                    (**(*world).stages.offset(0 as ::core::ffi::c_int as isize))
                                        .base = tgt;
                                    let mut instances: *const ecs_entity_t = ecs_table_entities(
                                        table,
                                    );
                                    let mut e: int32_t = 0;
                                    e = 0 as ::core::ffi::c_int as int32_t;
                                    while e < count {
                                        flecs_instantiate(
                                            world,
                                            tgt,
                                            *instances.offset((offset + e) as isize),
                                            ::core::ptr::null::<ecs_instantiate_ctx_t>(),
                                            0 as int32_t,
                                        );
                                        e += 1;
                                    }
                                    (**(*world).stages.offset(0 as ::core::ffi::c_int as isize))
                                        .base = 0 as ecs_entity_t;
                                }
                                er_fwd = er_onset;
                            }
                        }
                        flecs_emit_forward(
                            world,
                            er,
                            er_fwd,
                            ids,
                            &raw mut it,
                            table,
                            cr,
                        );
                        if !(it.event_cur == evtx) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"it.event_cur == evtx\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                1239 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_9: {
                            if it.event_cur == evtx {} else {
                                __assert_fail(
                                    b"it.event_cur == evtx\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    1239 as ::core::ffi::c_uint,
                                    b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                    }
                    if !er.is_null() {
                        ider_count = flecs_event_observers_get(
                            er,
                            id,
                            &raw mut iders as *mut *mut ecs_event_id_record_t,
                        );
                    }
                    if !(ider_count == 0) {
                        if cr.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                1255 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_10: {
                            if !cr.is_null() {} else {
                                __assert_fail(
                                    b"cr != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    1255 as ::core::ffi::c_uint,
                                    b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        let mut tr: *const ecs_table_record_t = flecs_component_get_table(
                            cr,
                            table,
                        );
                        dummy_tr = ecs_table_record_t {
                            hdr: ecs_table_cache_hdr_t {
                                cr: cr as *mut ecs_component_record_t,
                                table: table,
                            },
                            index: -(1 as ::core::ffi::c_int) as int16_t,
                            count: 0 as int16_t,
                            column: -(1 as ::core::ffi::c_int) as int16_t,
                        };
                        let mut dont_fragment: bool = cr_flags
                            & EcsIdDontFragment as ecs_flags32_t != 0;
                        if !dont_fragment && id != EcsAny
                            && !((id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                                == ECS_PAIR as ::core::ffi::c_ulonglong
                                || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                                && ((id as ::core::ffi::c_ulonglong
                                    & !((0xff as ::core::ffi::c_ulonglong)
                                        << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                                    as uint32_t as ecs_entity_t == EcsChildOf)
                        {
                            if tr.is_null() {
                                current_block_147 = 8834769789432328951;
                            } else {
                                current_block_147 = 7337917895049117968;
                            }
                        } else {
                            tr = &raw mut dummy_tr;
                            current_block_147 = 7337917895049117968;
                        }
                        match current_block_147 {
                            8834769789432328951 => {}
                            _ => {
                                let ref mut fresh1 = *it
                                    .trs
                                    .offset(0 as ::core::ffi::c_int as isize);
                                *fresh1 = tr;
                                *(it.columns as uintptr_t as *mut int16_t)
                                    .offset(0 as ::core::ffi::c_int as isize) = (if !tr
                                    .is_null()
                                {
                                    (*tr).column as ::core::ffi::c_int
                                } else {
                                    -(1 as ::core::ffi::c_int)
                                }) as int16_t;
                                it.event_id = id;
                                *it.ids.offset(0 as ::core::ffi::c_int as isize) = id;
                                let mut ti: *const ecs_type_info_t = (*cr).type_info;
                                if !ti.is_null() {
                                    *(it.sizes as uintptr_t as *mut int32_t)
                                        .offset(0 as ::core::ffi::c_int as isize) = (*ti).size
                                        as int32_t;
                                } else {
                                    *(it.sizes as uintptr_t as *mut int32_t)
                                        .offset(0 as ::core::ffi::c_int as isize) = 0
                                        as ::core::ffi::c_int as int32_t;
                                }
                                if !(*desc).set_ptr.is_null() && id_count == 1 as int32_t {
                                    it.ptrs = &raw mut (*desc).set_ptr;
                                }
                                ider_i = 0 as ::core::ffi::c_int as int32_t;
                                while ider_i < ider_count {
                                    let mut ider: *mut ecs_event_id_record_t = iders[ider_i
                                        as usize];
                                    flecs_observers_invoke(
                                        world,
                                        &raw mut (*ider).self_0,
                                        &raw mut it,
                                        table,
                                        0 as ecs_entity_t,
                                    );
                                    if !(it.event_cur == evtx) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"it.event_cur == evtx\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1301 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_11: {
                                        if it.event_cur == evtx {} else {
                                            __assert_fail(
                                                b"it.event_cur == evtx\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1301 as ::core::ffi::c_uint,
                                                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    flecs_observers_invoke(
                                        world,
                                        &raw mut (*ider).self_up,
                                        &raw mut it,
                                        table,
                                        0 as ecs_entity_t,
                                    );
                                    if !(it.event_cur == evtx) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"it.event_cur == evtx\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1303 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_12: {
                                        if it.event_cur == evtx {} else {
                                            __assert_fail(
                                                b"it.event_cur == evtx\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/observable.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1303 as ::core::ffi::c_uint,
                                                b"void flecs_emit(ecs_world_t *, ecs_world_t *, ecs_event_desc_t *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    ider_i += 1;
                                }
                                it.ptrs = ::core::ptr::null_mut::<
                                    *mut ::core::ffi::c_void,
                                >();
                                if !(ider_count == 0 || count == 0 || !has_observed) {
                                    flecs_propagate_entities(
                                        world,
                                        &raw mut it,
                                        cr,
                                        it.entities,
                                        count,
                                        0 as ecs_entity_t,
                                        &raw mut iders as *mut *mut ecs_event_id_record_t,
                                        ider_count,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            i += 1;
        }
        can_forward = false_0 != 0;
        if !(!wcer.is_null() && er != wcer) {
            break;
        }
        er = wcer;
        it.event = event;
    }
    if count != 0
        && can_override_on_add as ::core::ffi::c_int
            | can_override_on_remove as ::core::ffi::c_int != 0
    {
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < id_count {
            let mut id_0: ecs_id_t = *id_array.offset(i as isize);
            let mut non_trivial_set: bool = true_0 != 0;
            if id_0 < FLECS_HI_COMPONENT_ID as ecs_id_t {
                non_trivial_set = (*world).non_trivial_set[id_0 as usize] != 0;
            }
            if non_trivial_set {
                let mut cr_0: *mut ecs_component_record_t = flecs_components_get(
                    world,
                    id_0,
                );
                if !cr_0.is_null() {
                    let mut ti_0: *const ecs_type_info_t = (*cr_0).type_info;
                    let mut cr_flags_0: ecs_flags32_t = (*cr_0).flags;
                    let mut id_can_override_on_add: bool = can_override_on_add;
                    let mut id_can_override_on_remove: bool = can_override_on_remove;
                    id_can_override_on_add = (id_can_override_on_add
                        as ::core::ffi::c_int
                        & (cr_flags_0 & EcsIdOnInstantiateDontInherit as ecs_flags32_t
                            == 0) as ::core::ffi::c_int) as bool;
                    id_can_override_on_remove = (id_can_override_on_remove
                        as ::core::ffi::c_int
                        & (cr_flags_0 & EcsIdOnInstantiateDontInherit as ecs_flags32_t
                            == 0) as ::core::ffi::c_int) as bool;
                    id_can_override_on_add = (id_can_override_on_add
                        as ::core::ffi::c_int
                        & (ti_0 != NULL as *const ecs_type_info_t) as ::core::ffi::c_int)
                        as bool;
                    id_can_override_on_remove = (id_can_override_on_remove
                        as ::core::ffi::c_int
                        & (ti_0 != NULL as *const ecs_type_info_t) as ::core::ffi::c_int)
                        as bool;
                    if id_can_override_on_add {
                        flecs_emit_on_set_for_override_on_add(
                            world,
                            er_onset,
                            evtx,
                            &raw mut it,
                            id_0,
                            cr_0,
                            table,
                        );
                    } else if id_can_override_on_remove {
                        flecs_emit_on_set_for_override_on_remove(
                            world,
                            er_onset,
                            evtx,
                            &raw mut it,
                            id_0,
                            cr_0,
                            table,
                        );
                    }
                }
            }
            i += 1;
        }
    }
    if measure_time {
        (*world).info.emit_time_total
            += ecs_time_measure(&raw mut t) as ::core::ffi::c_float;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_emit(
    mut stage: *mut ecs_world_t,
    mut desc: *mut ecs_event_desc_t,
) {
    let mut world: *mut ecs_world_t = ecs_get_world(stage as *const ::core::ffi::c_void)
        as uintptr_t as *mut ecs_world_t;
    let mut main_stage: *mut ecs_stage_t = *(*world)
        .stages
        .offset(0 as ::core::ffi::c_int as isize);
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1384 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1384 as ::core::ffi::c_uint,
                b"void ecs_emit(ecs_world_t *, ecs_event_desc_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*desc).param.is_null() && !(*desc).const_param.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"!(desc->param && desc->const_param)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1386 as int32_t,
            b"cannot set param and const_param at the same time\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(!(*desc).param.is_null() && !(*desc).const_param.is_null()) {} else {
            __assert_fail(
                b"!(desc->param && desc->const_param)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1386 as ::core::ffi::c_uint,
                b"void ecs_emit(ecs_world_t *, ecs_event_desc_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*desc).entity != 0 {
        if !(*desc).table.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"desc->table == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1389 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*desc).table.is_null() {} else {
                __assert_fail(
                    b"desc->table == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1389 as ::core::ffi::c_uint,
                    b"void ecs_emit(ecs_world_t *, ecs_event_desc_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*desc).offset == 0 as int32_t) {
            ecs_assert_log_(
                2 as int32_t,
                b"desc->offset == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1390 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if (*desc).offset == 0 as int32_t {} else {
                __assert_fail(
                    b"desc->offset == 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1390 as ::core::ffi::c_uint,
                    b"void ecs_emit(ecs_world_t *, ecs_event_desc_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*desc).count == 0 as int32_t) {
            ecs_assert_log_(
                2 as int32_t,
                b"desc->count == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1391 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if (*desc).count == 0 as int32_t {} else {
                __assert_fail(
                    b"desc->count == 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observable.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1391 as ::core::ffi::c_uint,
                    b"void ecs_emit(ecs_world_t *, ecs_event_desc_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        let mut r: *mut ecs_record_t = flecs_entities_get(world, (*desc).entity);
        (*desc).table = (*r).table;
        (*desc).offset = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
        (*desc).count = 1 as ::core::ffi::c_int as int32_t;
    }
    if (*desc).observable.is_null() {
        (*desc).observable = world as *mut ::core::ffi::c_void;
    }
    let mut fresh0: [ecs_id_t; 1] = [EcsAny];
    let mut default_ids: ecs_type_t = ecs_type_t {
        array: &raw mut fresh0 as *mut ecs_id_t,
        count: 1 as int32_t,
    };
    if (*desc).ids.is_null() || (*(*desc).ids).count == 0 {
        (*desc).ids = &raw mut default_ids;
    }
    if !(*desc).const_param.is_null() {
        (*desc).param = (*desc).const_param as uintptr_t as *mut ::core::ffi::c_void;
        (*desc).const_param = ::core::ptr::null::<::core::ffi::c_void>();
    }
    flecs_commands_begin(world, main_stage);
    flecs_emit(world, stage, desc);
    flecs_commands_end(world, main_stage);
    if (*desc).ids == &raw mut default_ids as *const ecs_type_t {
        (*desc).ids = ::core::ptr::null::<ecs_type_t>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_enqueue(
    mut world: *mut ecs_world_t,
    mut desc: *mut ecs_event_desc_t,
) {
    if !ecs_is_stage(world) {
        ecs_emit(world, desc);
        return;
    }
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    flecs_enqueue(world, stage, desc);
}

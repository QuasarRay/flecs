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
    fn flecs_sparse_get_dense(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn flecs_bcalloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn ecs_map_init_if(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_insert(map: *mut ecs_map_t, key: ecs_map_key_t, value: ecs_map_val_t);
    fn ecs_map_remove(map: *mut ecs_map_t, key: ecs_map_key_t) -> ecs_map_val_t;
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_iter_valid(iter: *mut ecs_map_iter_t) -> bool;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_commands_end(world: *mut ecs_world_t, stage: *mut ecs_stage_t) -> bool;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_flags(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> ecs_flags32_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsPolyID_: ecs_entity_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsObserver: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsThis: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsModule: ecs_entity_t;
    static EcsPrefab: ecs_entity_t;
    static EcsDisabled: ecs_entity_t;
    static EcsOnAdd: ecs_entity_t;
    static EcsOnRemove: ecs_entity_t;
    static EcsOnSet: ecs_entity_t;
    static EcsMonitor: ecs_entity_t;
    static EcsOnTableCreate: ecs_entity_t;
    static EcsOnTableDelete: ecs_entity_t;
    fn ecs_get_stage(world: *const ecs_world_t, stage_id: int32_t) -> *mut ecs_world_t;
    fn flecs_poly_is_(object: *const ::core::ffi::c_void, type_0: int32_t) -> bool;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_get_type(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ecs_type_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_get_name(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_id_is_tag(world: *const ecs_world_t, component: ecs_id_t) -> bool;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_term_is_initialized(term: *const ecs_term_t) -> bool;
    fn ecs_term_match_this(term: *const ecs_term_t) -> bool;
    fn ecs_each_id(world: *const ecs_world_t, component: ecs_id_t) -> ecs_iter_t;
    fn ecs_each_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_children(world: *const ecs_world_t, parent: ecs_entity_t) -> ecs_iter_t;
    fn ecs_children_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_query_init(
        world: *mut ecs_world_t,
        desc: *const ecs_query_desc_t,
    ) -> *mut ecs_query_t;
    fn ecs_query_fini(query: *mut ecs_query_t);
    fn ecs_query_find_var(
        query: *const ecs_query_t,
        name: *const ::core::ffi::c_char,
    ) -> int32_t;
    fn ecs_query_iter(
        world: *const ecs_world_t,
        query: *const ecs_query_t,
    ) -> ecs_iter_t;
    fn ecs_query_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_query_has_range(
        query: *const ecs_query_t,
        range: *mut ecs_table_range_t,
        it: *mut ecs_iter_t,
    ) -> bool;
    fn ecs_iter_fini(it: *mut ecs_iter_t);
    fn ecs_iter_set_var(it: *mut ecs_iter_t, var_id: int32_t, entity: ecs_entity_t);
    fn ecs_iter_set_var_as_range(
        it: *mut ecs_iter_t,
        var_id: int32_t,
        range: *const ecs_table_range_t,
    );
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
    fn ecs_table_has_id(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_table_lock(world: *mut ecs_world_t, table: *mut ecs_table_t);
    fn ecs_table_unlock(world: *mut ecs_world_t, table: *mut ecs_table_t);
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
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_entity_index_get_alive(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> uint64_t;
    fn flecs_table_cache_iter(
        cache: *const ecs_table_cache_t,
        out: *mut ecs_table_cache_iter_t,
        empty_flags: ecs_flags32_t,
    ) -> bool;
    fn flecs_table_cache_next(
        it: *mut ecs_table_cache_iter_t,
    ) -> *const ecs_table_cache_elem_t;
    fn flecs_table_edges_add_flags(
        table: *mut ecs_table_t,
        id: ecs_id_t,
        flags: ecs_flags32_t,
    );
    fn flecs_term_finalize(
        world: *const ecs_world_t,
        term: *mut ecs_term_t,
        ctx: *mut ecs_query_validator_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_query_trivial_has_range(
        q: *const ecs_query_t,
        it: *mut ecs_iter_t,
        world: *const ecs_world_t,
        table: *mut ecs_table_t,
        offset: int32_t,
        count: int32_t,
    ) -> ::core::ffi::c_int;
    fn flecs_commands_grow(stage: *mut ecs_stage_t);
    fn flecs_event_record_ensure(
        o: *mut ecs_observable_t,
        event: ecs_entity_t,
    ) -> *mut ecs_event_record_t;
    fn flecs_event_id_record_ensure(
        world: *mut ecs_world_t,
        er: *mut ecs_event_record_t,
        id: ecs_id_t,
    ) -> *mut ecs_event_id_record_t;
    fn flecs_event_id_record_remove(er: *mut ecs_event_record_t, id: ecs_id_t);
    static mut ecs_observer_t_mixins: ecs_mixins_t;
    fn flecs_poly_init_(
        object: *mut ::core::ffi::c_void,
        kind: int32_t,
        size: ecs_size_t,
        mixins: *mut ecs_mixins_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_poly_fini_(object: *mut ::core::ffi::c_void, kind: int32_t);
    fn flecs_poly_bind_(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        tag: ecs_entity_t,
    ) -> *mut EcsPoly;
    fn flecs_poly_modified_(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        tag: ecs_entity_t,
    );
    fn flecs_poly_get_(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        tag: ecs_entity_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_get_observable(object: *const ::core::ffi::c_void) -> *mut ecs_observable_t;
    fn flecs_poly_update_ctx(
        ctx: *mut *mut ::core::ffi::c_void,
        ctx_free: *mut ecs_ctx_free_t,
        value: *mut ::core::ffi::c_void,
        free_value: ecs_ctx_free_t,
        preserve_null: bool,
    );
    fn flecs_stage_set_system(
        stage: *mut ecs_stage_t,
        system: ecs_entity_t,
    ) -> ecs_entity_t;
    fn flecs_stage_from_readonly_world(world: *const ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_component_lock(world: *mut ecs_world_t, component: ecs_id_t);
    fn flecs_component_unlock(world: *mut ecs_world_t, component: ecs_id_t);
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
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
pub struct ecs_observer_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub query: ecs_query_desc_t,
    pub events: [ecs_entity_t; 8],
    pub yield_existing: bool,
    pub global_observer: bool,
    pub callback: ecs_iter_action_t,
    pub run: ecs_run_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub run_ctx_free: ecs_ctx_free_t,
    pub last_event_id: *mut int32_t,
    pub term_index_: int8_t,
    pub flags_: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPoly {
    pub poly: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_observer_impl_t {
    pub pub_0: ecs_observer_t,
    pub last_event_id: *mut int32_t,
    pub last_event_id_storage: int32_t,
    pub last_event_field: ecs_flags32_t,
    pub flags: ecs_flags32_t,
    pub term_index: int8_t,
    pub register_id: ecs_id_t,
    pub id: uint64_t,
    pub children: ecs_vec_t,
    pub not_query: *mut ecs_query_t,
    pub dtor: flecs_poly_dtor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_validator_ctx_t {
    pub world: *const ecs_world_t,
    pub desc: *const ecs_query_desc_t,
    pub query: *mut ecs_query_t,
    pub term: *mut ecs_term_t,
    pub term_index: int32_t,
}
pub type flecs_observers_invoke_mode_t = ::core::ffi::c_uint;
pub const FlecsObserversInvokeSkipUpNotify: flecs_observers_invoke_mode_t = 2;
pub const FlecsObserversInvokeUpNotifyOnly: flecs_observers_invoke_mode_t = 1;
pub const FlecsObserversInvokeAll: flecs_observers_invoke_mode_t = 0;
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const FLECS_EVENT_DESC_MAX: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const EcsWorldFini: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateDontInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_int;
pub const EcsIdHasOnAdd: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 16 as ::core::ffi::c_int;
pub const EcsIdHasOnRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_int;
pub const EcsIdHasOnSet: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 18 as ::core::ffi::c_int;
pub const EcsIdHasOnTableCreate: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 19 as ::core::ffi::c_int;
pub const EcsIdHasOnTableDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 20 as ::core::ffi::c_int;
pub const EcsIdSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsIdSingleton: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_int;
pub const EcsIdHasUpNotify: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const EcsIterSkip: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 18 as ::core::ffi::c_uint;
pub const EcsQueryMatchThis: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_uint;
pub const EcsQueryNested: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 29 as ::core::ffi::c_uint;
pub const EcsTermTransitive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsTermReflexive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_int;
pub const EcsTermIdInherited: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_int;
pub const EcsTermIsTrivial: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_int;
pub const EcsTermIsCacheable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_int;
pub const EcsTermIsMember: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_int;
pub const EcsTermIsToggle: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsTermIsSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_int;
pub const EcsTermDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_int;
pub const EcsObserverIsMulti: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_uint;
pub const EcsObserverIsMonitor: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_uint;
pub const EcsObserverIsDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsObserverIsParentDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_uint;
pub const EcsObserverBypassQuery: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_uint;
pub const EcsObserverYieldOnCreate: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_uint;
pub const EcsObserverYieldOnDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_uint;
pub const EcsObserverIsUpNotify: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_uint;
pub const EcsTableIsPrefab: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsTableHasModule: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_uint;
pub const EcsTableIsDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_uint;
pub const EcsTableHasOnAdd: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 16 as ::core::ffi::c_uint;
pub const EcsTableHasOnRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_uint;
pub const EcsTableEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const EcsTableHasUpNotify: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ecs_observer_t_magic: ::core::ffi::c_int = 0x65637362 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const EcsSelf: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 63 as ::core::ffi::c_int;
pub const EcsUp: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 62 as ::core::ffi::c_int;
pub const EcsTrav: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 61 as ::core::ffi::c_int;
pub const EcsCascade: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 60 as ::core::ffi::c_int;
pub const EcsDesc: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 59 as ::core::ffi::c_int;
pub const EcsIsVariable: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 58 as ::core::ffi::c_int;
pub const EcsIsEntity: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 57 as ::core::ffi::c_int;
pub const EcsIsName: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 56 as ::core::ffi::c_int;
pub const EcsTraverseFlags: ::core::ffi::c_ulonglong = EcsSelf | EcsUp | EcsTrav
    | EcsCascade | EcsDesc;
pub const EcsTermRefFlags: ::core::ffi::c_ulonglong = EcsTraverseFlags | EcsIsVariable
    | EcsIsEntity | EcsIsName;
pub const EcsQueryMatchPrefab: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsQueryMatchDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const EcsQueryTableOnly: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_uint;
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
pub const flecs_signed_int8_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_get_observer_event(
    mut term: *mut ecs_term_t,
    mut event: ecs_entity_t,
) -> ecs_entity_t {
    if !term.is_null()
        && (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
    {
        if event == EcsOnAdd || event == EcsOnSet {
            event = EcsOnRemove;
        } else if event == EcsOnRemove {
            event = EcsOnAdd;
        }
    }
    return event;
}
unsafe extern "C" fn flecs_id_flag_for_event(mut e: ecs_entity_t) -> ecs_flags32_t {
    if e == EcsOnAdd {
        return EcsIdHasOnAdd as ecs_flags32_t;
    }
    if e == EcsOnRemove {
        return EcsIdHasOnRemove as ecs_flags32_t;
    }
    if e == EcsOnSet {
        return EcsIdHasOnSet as ecs_flags32_t;
    }
    if e == EcsOnTableCreate {
        return EcsIdHasOnTableCreate as ecs_flags32_t;
    }
    if e == EcsOnTableDelete {
        return EcsIdHasOnTableDelete as ecs_flags32_t;
    }
    if e == EcsWildcard {
        return EcsIdHasOnAdd as ecs_flags32_t | EcsIdHasOnRemove as ecs_flags32_t
            | EcsIdHasOnSet as ecs_flags32_t | EcsIdHasOnTableCreate as ecs_flags32_t
            | EcsIdHasOnTableDelete as ecs_flags32_t;
    }
    return 0 as ecs_flags32_t;
}
unsafe extern "C" fn flecs_observer_set_table_flags(
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
    mut flags: ecs_flags32_t,
) {
    (*table).flags |= flags;
    if id != 0
        && (flags == EcsTableHasOnAdd as ecs_flags32_t
            || flags == EcsTableHasOnRemove as ecs_flags32_t
            || flags == EcsTableHasUpNotify as ecs_flags32_t)
    {
        flecs_table_edges_add_flags(table, id, flags);
    }
}
unsafe extern "C" fn flecs_observer_set_tables_flags(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
    mut flags: ecs_flags32_t,
) {
    if flags == 0 || (*world).flags & EcsWorldFini as ecs_flags32_t != 0 {
        return;
    }
    if id == 0 || id == EcsAny {
        let mut tables: *mut ecs_sparse_t = &raw mut (*world).store.tables;
        let mut count: int32_t = flecs_sparse_count(tables);
        let mut i: int32_t = 1 as int32_t;
        while i < count {
            flecs_observer_set_table_flags(
                flecs_sparse_get_dense(
                    tables,
                    ::core::mem::size_of::<ecs_table_t>() as ecs_size_t,
                    i,
                ) as *mut ecs_table_t,
                id,
                flags,
            );
            i += 1;
        }
    } else {
        let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
        if !cr.is_null() {
            let mut it: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
                elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                remaining: 0,
                cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                flags: 0,
            };
            flecs_table_cache_iter(
                &raw mut (*cr).cache,
                &raw mut it,
                EcsTableEmpty as ecs_flags32_t | EcsTableNotEmpty as ecs_flags32_t,
            );
            let mut elem: *const ecs_table_cache_elem_t = ::core::ptr::null::<
                ecs_table_cache_elem_t,
            >();
            loop {
                elem = flecs_table_cache_next(&raw mut it);
                if elem.is_null() {
                    break;
                }
                flecs_observer_set_table_flags((*elem).table, id, flags);
            }
        }
    };
}
unsafe extern "C" fn flecs_inc_observer_count(
    mut world: *mut ecs_world_t,
    mut event: ecs_entity_t,
    mut evt: *mut ecs_event_record_t,
    mut id: ecs_id_t,
    mut value: int32_t,
    mut up_notify: bool,
) {
    let mut idt: *mut ecs_event_id_record_t = flecs_event_id_record_ensure(
        world,
        evt,
        id,
    );
    if idt.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"idt != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            111 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !idt.is_null() {} else {
            __assert_fail(
                b"idt != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                111 as ::core::ffi::c_uint,
                b"void flecs_inc_observer_count(ecs_world_t *, ecs_entity_t, ecs_event_record_t *, ecs_id_t, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*idt).observer_count += value;
    let mut result: int32_t = (*idt).observer_count;
    let mut category_result: int32_t = 0;
    if up_notify {
        (*idt).up_notify_count += value;
        category_result = (*idt).up_notify_count;
    } else {
        category_result = result - (*idt).up_notify_count;
    }
    let mut flags: ecs_flags32_t = if up_notify as ::core::ffi::c_int != 0 {
        EcsIdHasUpNotify as ecs_flags32_t
    } else {
        flecs_id_flag_for_event(event)
    };
    if category_result == value && value > 0 as int32_t
        || category_result == 0 as int32_t && value < 0 as int32_t
    {
        let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
        if value > 0 as int32_t {
            flecs_observer_set_tables_flags(world, id, flags);
            if !cr.is_null() {
                (*cr).flags |= flags;
            }
            if !up_notify && (event == EcsOnSet || event == EcsWildcard) {
                if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
                    (*world).non_trivial_set[id as usize] = true_0 as ecs_flags8_t;
                }
                if id == EcsWildcard || id == EcsAny {
                    memset(
                        &raw mut (*world).non_trivial_set as *mut ecs_flags8_t
                            as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        (::core::mem::size_of::<bool>() as ecs_size_t as size_t)
                            .wrapping_mul(256 as ::core::ffi::c_int as size_t),
                    );
                }
            }
        } else if !cr.is_null() {
            (*cr).flags &= !flags;
        }
    }
    if result == 0 as int32_t {
        flecs_event_id_record_remove(evt, id);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(idt as *mut ::core::ffi::c_void);
    }
    if ((id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
    {
        let mut parent_event: ecs_entity_t = if event == EcsOnAdd {
            EcsOnSet
        } else {
            event
        };
        let mut parent_er: *mut ecs_event_record_t = if event == EcsOnAdd {
            flecs_event_record_ensure(&raw mut (*world).observable, EcsOnSet)
        } else {
            evt
        };
        flecs_inc_observer_count(
            world,
            parent_event,
            parent_er,
            FLECS_IDEcsParentID_ as ecs_id_t,
            value,
            up_notify,
        );
    }
}
unsafe extern "C" fn flecs_observer_id(mut id: ecs_id_t) -> ecs_id_t {
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsAny
        {
            id = ECS_PAIR
                | (EcsWildcard << 32 as ::core::ffi::c_int)
                    .wrapping_add(id as uint32_t as ecs_id_t);
        }
        if id as uint32_t as ecs_entity_t == EcsAny {
            id = ECS_PAIR
                | ((((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_id_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
        }
    }
    return id;
}
unsafe extern "C" fn flecs_observer_update_id(
    mut world: *mut ecs_world_t,
    mut o: *mut ecs_observer_t,
    mut offset: size_t,
    mut id: ecs_id_t,
    mut delta: int32_t,
) {
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    let mut term: *mut ecs_term_t = if !(*o).query.is_null() {
        (*(*o).query).terms.offset(0 as ::core::ffi::c_int as isize) as *mut ecs_term_t
    } else {
        ::core::ptr::null_mut::<ecs_term_t>()
    };
    let mut trav: ecs_entity_t = if !term.is_null() {
        (*term).trav
    } else {
        0 as ecs_entity_t
    };
    let mut up_notify: bool = (*impl_0).flags & EcsObserverIsUpNotify as ecs_flags32_t
        != 0 as ecs_flags32_t;
    let mut i: int32_t = 0 as int32_t;
    while i < (*o).event_count {
        let mut event: ecs_entity_t = flecs_get_observer_event(
            term,
            (*o).events[i as usize],
        );
        let mut j: int32_t = 0;
        j = 0 as ::core::ffi::c_int as int32_t;
        while j < i {
            if event == flecs_get_observer_event(term, (*o).events[j as usize]) {
                break;
            }
            j += 1;
        }
        if !(i != j) {
            let mut er: *mut ecs_event_record_t = flecs_event_record_ensure(
                (*o).observable,
                event,
            );
            let mut idt: *mut ecs_event_id_record_t = flecs_event_id_record_ensure(
                world,
                er,
                id,
            );
            let mut observers: *mut ecs_map_t = (idt as uintptr_t)
                .wrapping_add(offset as uintptr_t) as *mut ::core::ffi::c_void
                as *mut ecs_map_t;
            if delta > 0 as int32_t {
                ecs_map_init_if(observers, &raw mut (*world).allocator);
                ecs_map_insert(
                    observers,
                    (*impl_0).id as ecs_map_key_t,
                    o as uintptr_t as ecs_map_val_t,
                );
            } else {
                ecs_map_remove(observers, (*impl_0).id as ecs_map_key_t);
                if if !observers.is_null() {
                    (*observers).count() as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                } == 0
                {
                    ecs_map_fini(observers);
                }
            }
            flecs_inc_observer_count(world, event, er, id, delta, up_notify);
            if trav != 0 && id != FLECS_IDEcsParentID_ {
                flecs_inc_observer_count(
                    world,
                    event,
                    er,
                    ECS_PAIR
                        | (trav << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                    delta,
                    up_notify,
                );
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_observer_update_registration(
    mut world: *mut ecs_world_t,
    mut o: *mut ecs_observer_t,
    mut delta: int32_t,
) {
    let mut q: *mut ecs_query_t = (*o).query;
    if !q.is_null() && (*q).term_count == 0 {
        return;
    }
    let mut term: *mut ecs_term_t = if !q.is_null() {
        (*q).terms.offset(0 as ::core::ffi::c_int as isize) as *mut ecs_term_t
    } else {
        ::core::ptr::null_mut::<ecs_term_t>()
    };
    let mut flags: ecs_flags64_t = (if !term.is_null() {
        (*term).src.id as ::core::ffi::c_ulonglong & EcsTermRefFlags
    } else {
        EcsSelf
    }) as ecs_flags64_t;
    let mut id: ecs_id_t = flecs_observer_id(
        (*(o as uintptr_t as *mut ecs_observer_impl_t)).register_id,
    );
    if flags as ::core::ffi::c_ulonglong & (EcsSelf | EcsUp) != 0 {
        let mut offset: size_t = if flags as ::core::ffi::c_ulonglong & EcsSelf != 0 {
            if flags as ::core::ffi::c_ulonglong & EcsUp != 0 {
                40 as size_t
            } else {
                0 as size_t
            }
        } else {
            80 as size_t
        };
        flecs_observer_update_id(world, o, offset, id, delta);
    }
    if !term.is_null() && (*term).trav == EcsChildOf
        && (*q).flags & EcsQueryTableOnly as ecs_flags32_t != 0
    {
        flecs_observer_update_id(
            world,
            o,
            0 as size_t,
            FLECS_IDEcsParentID_ as ecs_id_t,
            delta,
        );
        flecs_observer_update_id(
            world,
            o,
            0 as size_t,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            delta,
        );
    }
}
unsafe extern "C" fn flecs_ignore_observer(
    mut o: *mut ecs_observer_t,
    mut table: *mut ecs_table_t,
) -> bool {
    if o.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            257 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !o.is_null() {} else {
            __assert_fail(
                b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                257 as ::core::ffi::c_uint,
                b"_Bool flecs_ignore_observer(ecs_observer_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            258 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                258 as ::core::ffi::c_uint,
                b"_Bool flecs_ignore_observer(ecs_observer_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    if (*impl_0).flags
        & (EcsObserverIsDisabled as ecs_flags32_t
            | EcsObserverIsParentDisabled as ecs_flags32_t) != 0
    {
        return true_0 != 0;
    }
    let mut table_flags: ecs_flags32_t = (*table).flags;
    let mut query_flags: ecs_flags32_t = (*impl_0).flags;
    let mut result: bool = table_flags & EcsTableIsPrefab as ecs_flags32_t != 0
        && query_flags & EcsQueryMatchPrefab as ecs_flags32_t == 0;
    result = result as ::core::ffi::c_int != 0
        || table_flags & EcsTableIsDisabled as ecs_flags32_t != 0
            && query_flags & EcsQueryMatchDisabled as ecs_flags32_t == 0;
    return result;
}
unsafe extern "C" fn flecs_default_uni_observer_run_callback(mut it: *mut ecs_iter_t) {
    let mut o: *mut ecs_observer_t = (*it).ctx as *mut ecs_observer_t;
    (*it).ctx = (*o).ctx;
    (*it).callback = (*o).callback;
    (*o).callback.expect("non-null function pointer")(it);
}
unsafe extern "C" fn flecs_term_ref_is_named_var(
    mut ref_0: *const ecs_term_ref_t,
) -> bool {
    return (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && !(*ref_0).name.is_null();
}
unsafe extern "C" fn flecs_observer_query_has_range(
    mut query: *const ecs_query_t,
    mut range: *mut ecs_table_range_t,
    mut term: *const ecs_term_t,
    mut event_id: ecs_id_t,
    mut it: *mut ecs_iter_t,
) -> bool {
    let mut first_var: bool = flecs_term_ref_is_named_var(&raw const (*term).first);
    let mut second_var: bool = flecs_term_ref_is_named_var(&raw const (*term).second);
    if !first_var && !second_var {
        return ecs_query_has_range(query, range, it);
    }
    let mut world: *mut ecs_world_t = (*query).world;
    let mut first: ecs_entity_t = 0 as ecs_entity_t;
    let mut second: ecs_entity_t = 0 as ecs_entity_t;
    if first_var {
        first = flecs_entity_index_get_alive(
            &raw mut (*world).store.entity_index,
            if event_id as ::core::ffi::c_ulonglong
                & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                == ECS_PAIR as ::core::ffi::c_ulonglong
                || event_id as ::core::ffi::c_ulonglong
                    & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
            {
                ((event_id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as uint64_t
            } else {
                event_id as uint64_t
            },
        ) as ecs_entity_t;
        if first == 0 {
            return false_0 != 0;
        }
    }
    if second_var {
        if !(event_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || event_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        {
            return false_0 != 0;
        }
        second = flecs_entity_index_get_alive(
            &raw mut (*world).store.entity_index,
            event_id as uint32_t as uint64_t,
        ) as ecs_entity_t;
        if second == 0 {
            return false_0 != 0;
        }
    }
    *it = ecs_query_iter((*query).stage, query);
    ecs_iter_set_var_as_range(it, 0 as int32_t, range);
    if first_var {
        ecs_iter_set_var(it, ecs_query_find_var(query, (*term).first.name), first);
    }
    if second_var {
        ecs_iter_set_var(it, ecs_query_find_var(query, (*term).second.name), second);
    }
    return ecs_query_next(it);
}
unsafe extern "C" fn flecs_observer_invoke(
    mut o: *mut ecs_observer_t,
    mut it: *mut ecs_iter_t,
) {
    if (*o).run.is_some() {
        (*it).next = Some(
            flecs_default_next_callback as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
        ) as ecs_iter_next_action_t;
        (*it).callback = (*o).callback;
        (*it).interrupted_by = 0 as ecs_entity_t;
        if (*(o as uintptr_t as *mut ecs_observer_impl_t)).flags
            & EcsObserverBypassQuery as ecs_flags32_t != 0
        {
            (*it).ctx = o as *mut ::core::ffi::c_void;
        } else {
            (*it).ctx = (*o).ctx;
        }
        (*o).run.expect("non-null function pointer")(it);
    } else {
        let mut callback: ecs_iter_action_t = (*o).callback;
        (*it).callback = callback;
        callback.expect("non-null function pointer")(it);
    };
}
unsafe extern "C" fn flecs_uni_observer_invoke(
    mut world: *mut ecs_world_t,
    mut o: *mut ecs_observer_t,
    mut it: *mut ecs_iter_t,
    mut table: *mut ecs_table_t,
    mut trav: ecs_entity_t,
) {
    if flecs_ignore_observer(o, table) {
        return;
    }
    if ecs_should_log(3 as int32_t) {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            (*it).system,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_log_(
            3 as int32_t,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            377 as int32_t,
            b"observer: invoke %s\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
    }
    ecs_log_push_(3 as int32_t);
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    (*it).system = (*o).entity;
    (*it).ctx = (*o).ctx;
    (*it).callback_ctx = (*o).callback_ctx;
    (*it).run_ctx = (*o).run_ctx;
    (*it).term_index = (*impl_0).term_index;
    let mut event: ecs_entity_t = (*it).event;
    let mut event_cur: int32_t = (*it).event_cur;
    let mut old_system: ecs_entity_t = flecs_stage_set_system(
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        (*o).entity,
    );
    let mut set_fields_cur: ecs_flags32_t = (*it).set_fields;
    (*it).set_fields = 1 as ecs_flags32_t;
    let mut query: *mut ecs_query_t = (*o).query;
    (*it).query = query;
    if query.is_null() {
        (*it).event = event;
        flecs_observer_invoke(o, it);
    } else {
        let mut term: *mut ecs_term_t = (*query)
            .terms
            .offset(0 as ::core::ffi::c_int as isize) as *mut ecs_term_t;
        if !(trav == 0 as ecs_entity_t
            || *(*it).sources.offset(0 as ::core::ffi::c_int as isize)
                != 0 as ecs_entity_t)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"trav == 0 || it->sources[0] != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                406 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if trav == 0 as ecs_entity_t
                || *(*it).sources.offset(0 as ::core::ffi::c_int as isize)
                    != 0 as ecs_entity_t
            {} else {
                __assert_fail(
                    b"trav == 0 || it->sources[0] != 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    406 as ::core::ffi::c_uint,
                    b"void flecs_uni_observer_invoke(ecs_world_t *, ecs_observer_t *, ecs_iter_t *, ecs_table_t *, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if trav != 0 && (*term).trav != trav {
            return;
        }
        let mut is_filter: bool = (*term).inout as ::core::ffi::c_int
            == EcsInOutNone as ::core::ffi::c_int;
        if is_filter as ::core::ffi::c_int != 0 {
            (*it).flags = ((*it).flags as ::core::ffi::c_uint
                | (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint)
                as ecs_flags32_t;
        } else {
            (*it).flags = ((*it).flags as ::core::ffi::c_uint
                & !((1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint))
                as ecs_flags32_t;
        };
        (*it).ref_fields = (*query).fixed_fields | (*query).row_fields;
        let mut row_fields: ecs_flags32_t = (*it).row_fields;
        (*it).row_fields = (*query).row_fields;
        (*it).event = flecs_get_observer_event(term, event);
        let mut match_this: bool = (*query).flags & EcsQueryMatchThis as ecs_flags32_t
            != 0;
        if match_this {
            flecs_observer_invoke(o, it);
            (*query).eval_count += 1;
        } else {
            let mut observer_src: ecs_entity_t = ((*term).src.id
                as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_entity_t;
            if !(observer_src != 0 as ecs_entity_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"observer_src != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    428 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if observer_src != 0 as ecs_entity_t {} else {
                    __assert_fail(
                        b"observer_src != 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        428 as ::core::ffi::c_uint,
                        b"void flecs_uni_observer_invoke(ecs_world_t *, ecs_observer_t *, ecs_iter_t *, ecs_table_t *, ecs_entity_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut entities: *const ecs_entity_t = (*it).entities;
            let mut i: int32_t = 0;
            let mut count: int32_t = (*it).count;
            let mut src: ecs_entity_t = *(*it)
                .sources
                .offset(0 as ::core::ffi::c_int as isize);
            let mut old_table: *mut ecs_table_t = (*it).table;
            let mut old_column: int16_t = *(*it)
                .columns
                .offset(0 as ::core::ffi::c_int as isize);
            (*it).entities = ::core::ptr::null::<ecs_entity_t>();
            (*it).count = 0 as ::core::ffi::c_int as int32_t;
            (*it).table = ::core::ptr::null_mut::<ecs_table_t>();
            *((*it).columns as uintptr_t as *mut int16_t)
                .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int)
                as int16_t;
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut e: ecs_entity_t = *entities.offset(i as isize);
                if observer_src == e {
                    if src == 0 {
                        *(*it).sources.offset(0 as ::core::ffi::c_int as isize) = e;
                    }
                    flecs_observer_invoke(o, it);
                    (*query).eval_count += 1;
                    *(*it).sources.offset(0 as ::core::ffi::c_int as isize) = src;
                    break;
                } else {
                    i += 1;
                }
            }
            (*it).entities = entities;
            (*it).count = count;
            (*it).table = old_table;
            *((*it).columns as uintptr_t as *mut int16_t)
                .offset(0 as ::core::ffi::c_int as isize) = old_column;
        }
        (*it).row_fields = row_fields;
    }
    flecs_stage_set_system(
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        old_system,
    );
    (*it).event = event;
    (*it).event_cur = event_cur;
    (*it).set_fields = set_fields_cur;
    ecs_log_pop_(3 as int32_t);
    (*world).info.observers_ran_total += 1;
}
unsafe extern "C" fn flecs_observer_lock_table(
    mut it: *const ecs_iter_t,
    mut table: *mut ecs_table_t,
) -> *mut ecs_table_t {
    if (*it).event == EcsOnAdd || (*it).event == EcsOnRemove || (*it).event == EcsOnSet {
        return table;
    }
    return ::core::ptr::null_mut::<ecs_table_t>();
}
unsafe extern "C" fn flecs_observers_invoke_intern(
    mut world: *mut ecs_world_t,
    mut observers: *mut ecs_map_t,
    mut it: *mut ecs_iter_t,
    mut table: *mut ecs_table_t,
    mut trav: ecs_entity_t,
    mut mode: flecs_observers_invoke_mode_t,
) {
    if if !observers.is_null() {
        ((*observers).bucket_shift() as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        false_0
    } != 0
    {
        let mut lock_table: *mut ecs_table_t = flecs_observer_lock_table(it, table);
        ecs_table_lock((*it).world, lock_table);
        let mut oit: ecs_map_iter_t = ecs_map_iter(observers);
        while ecs_map_next(&raw mut oit) {
            let mut o: *mut ecs_observer_t = *oit
                .res
                .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void as *mut ecs_observer_t;
            let mut up_notify: bool = (*(o as uintptr_t as *mut ecs_observer_impl_t))
                .flags & EcsObserverIsUpNotify as ecs_flags32_t != 0 as ecs_flags32_t;
            if mode as ::core::ffi::c_uint
                == FlecsObserversInvokeUpNotifyOnly as ::core::ffi::c_int
                    as ::core::ffi::c_uint && !up_notify
            {
                continue;
            }
            if mode as ::core::ffi::c_uint
                == FlecsObserversInvokeSkipUpNotify as ::core::ffi::c_int
                    as ::core::ffi::c_uint && up_notify as ::core::ffi::c_int != 0
            {
                continue;
            }
            if !((*it).table == table) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"it->table == table\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    529 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if (*it).table == table {} else {
                    __assert_fail(
                        b"it->table == table\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        529 as ::core::ffi::c_uint,
                        b"void flecs_observers_invoke_intern(ecs_world_t *, ecs_map_t *, ecs_iter_t *, ecs_table_t *, ecs_entity_t, flecs_observers_invoke_mode_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            flecs_uni_observer_invoke(world, o, it, table, trav);
            if !ecs_map_iter_valid(&raw mut oit) {
                ecs_assert_log_(
                    1 as int32_t,
                    b"ecs_map_iter_valid(&oit)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    534 as int32_t,
                    b"observer list modified while notifying: cannot create observer from observer\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if ecs_map_iter_valid(&raw mut oit) {} else {
                    __assert_fail(
                        b"ecs_map_iter_valid(&oit)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        534 as ::core::ffi::c_uint,
                        b"void flecs_observers_invoke_intern(ecs_world_t *, ecs_map_t *, ecs_iter_t *, ecs_table_t *, ecs_entity_t, flecs_observers_invoke_mode_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
        ecs_table_unlock((*it).world, lock_table);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observers_invoke(
    mut world: *mut ecs_world_t,
    mut observers: *mut ecs_map_t,
    mut it: *mut ecs_iter_t,
    mut table: *mut ecs_table_t,
    mut trav: ecs_entity_t,
) {
    flecs_observers_invoke_intern(
        world,
        observers,
        it,
        table,
        trav,
        FlecsObserversInvokeAll,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observers_invoke_up_notify(
    mut world: *mut ecs_world_t,
    mut observers: *mut ecs_map_t,
    mut it: *mut ecs_iter_t,
    mut table: *mut ecs_table_t,
    mut trav: ecs_entity_t,
) {
    flecs_observers_invoke_intern(
        world,
        observers,
        it,
        table,
        trav,
        FlecsObserversInvokeUpNotifyOnly,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observers_invoke_skip_up_notify(
    mut world: *mut ecs_world_t,
    mut observers: *mut ecs_map_t,
    mut it: *mut ecs_iter_t,
    mut table: *mut ecs_table_t,
    mut trav: ecs_entity_t,
) {
    flecs_observers_invoke_intern(
        world,
        observers,
        it,
        table,
        trav,
        FlecsObserversInvokeSkipUpNotify,
    );
}
unsafe extern "C" fn flecs_multi_observer_invoke_user_it(
    mut o: *mut ecs_observer_t,
    mut it: *mut ecs_iter_t,
    mut user_it: *mut ecs_iter_t,
    mut lock_table: *mut ecs_table_t,
) {
    let mut world: *mut ecs_world_t = (*it).world;
    let mut pivot_term: int8_t = (*it).term_index;
    let mut pivot_field: int8_t = (*(*(*o).query).terms.offset(pivot_term as isize))
        .field_index;
    let mut pivot_field_bit: ecs_flags32_t = (1 as ::core::ffi::c_int as ecs_flags32_t)
        << pivot_field as ::core::ffi::c_int;
    if !(pivot_field as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"pivot_field >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            591 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if pivot_field as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"pivot_field >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                591 as ::core::ffi::c_uint,
                b"void flecs_multi_observer_invoke_user_it(ecs_observer_t *, ecs_iter_t *, ecs_iter_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((pivot_field as ::core::ffi::c_int)
        < (*user_it).field_count as ::core::ffi::c_int)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"pivot_field < user_it->field_count\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            592 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (pivot_field as ::core::ffi::c_int)
            < (*user_it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"pivot_field < user_it->field_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                592 as ::core::ffi::c_uint,
                b"void flecs_multi_observer_invoke_user_it(ecs_observer_t *, ecs_iter_t *, ecs_iter_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *(*user_it).ids.offset(pivot_field as isize) = (*it).event_id;
    let ref mut fresh4 = *(*user_it).trs.offset(pivot_field as isize);
    *fresh4 = *(*it).trs.offset(0 as ::core::ffi::c_int as isize);
    *(*user_it).sources.offset(pivot_field as isize) = *(*it)
        .sources
        .offset(0 as ::core::ffi::c_int as isize);
    *((*user_it).columns as uintptr_t as *mut int16_t).offset(pivot_field as isize) = (if *(*it)
        .sources
        .offset(0 as ::core::ffi::c_int as isize) != 0
        || (*user_it).set_fields & pivot_field_bit == 0
    {
        -(1 as ::core::ffi::c_int)
    } else {
        *(*it).columns.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
    }) as int16_t;
    (*user_it).term_index = pivot_term;
    (*user_it).stage = (*it).stage;
    (*user_it).ctx = (*o).ctx;
    (*user_it).callback_ctx = (*o).callback_ctx;
    (*user_it).run_ctx = (*o).run_ctx;
    (*user_it).param = (*it).param;
    (*user_it).callback = (*o).callback;
    (*user_it).system = (*o).entity;
    (*user_it).event = (*it).event;
    (*user_it).event_id = (*it).event_id;
    (*user_it).other_table = (*it).other_table;
    let mut old_system: ecs_entity_t = flecs_stage_set_system(
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        (*o).entity,
    );
    ecs_table_lock((*it).world, lock_table);
    if (*o).run.is_some() {
        let mut next: ecs_iter_next_action_t = (*user_it).next;
        (*user_it).next = Some(
            flecs_default_next_callback as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
        ) as ecs_iter_next_action_t;
        (*o).run.expect("non-null function pointer")(user_it);
        (*user_it).next = next;
        (*user_it).interrupted_by = 0 as ecs_entity_t;
    } else {
        (*user_it).callback.expect("non-null function pointer")(user_it);
    }
    ecs_table_unlock((*it).world, lock_table);
    flecs_stage_set_system(
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        old_system,
    );
}
unsafe extern "C" fn flecs_multi_observer_invoke_fixed_src(
    mut o: *mut ecs_observer_t,
    mut it: *mut ecs_iter_t,
) {
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    let mut pivot_field_bit: ecs_flags32_t = (1 as ::core::ffi::c_int as ecs_flags32_t)
        << (*(*(*o).query).terms.offset((*it).term_index as isize)).field_index
            as ::core::ffi::c_int;
    let mut match_0: bool = false_0 != 0;
    let mut user_it: ecs_iter_t = ecs_query_iter((*it).stage, (*o).query);
    while ecs_query_next(&raw mut user_it) {
        match_0 = true_0 != 0;
        *(*impl_0).last_event_id.offset(0 as ::core::ffi::c_int as isize) = (*it)
            .event_cur;
        (*impl_0).last_event_field = pivot_field_bit;
        flecs_multi_observer_invoke_user_it(
            o,
            it,
            &raw mut user_it,
            flecs_observer_lock_table(it, user_it.table),
        );
        user_it.flags = (user_it.flags as ::core::ffi::c_uint | EcsIterSkip)
            as ecs_flags32_t;
    }
    if !match_0 {
        (*(*o).query).eval_count -= 1;
    }
}
unsafe extern "C" fn flecs_multi_observer_invoke(mut it: *mut ecs_iter_t) {
    let mut current_block: u64;
    let mut o: *mut ecs_observer_t = (*it).ctx as *mut ecs_observer_t;
    if o.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            658 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !o.is_null() {} else {
            __assert_fail(
                b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                658 as ::core::ffi::c_uint,
                b"void flecs_multi_observer_invoke(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = o as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637362 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_observer_t_magic\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            658 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637362 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637362)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                658 as ::core::ffi::c_uint,
                b"void flecs_multi_observer_invoke(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    let mut world: *mut ecs_world_t = (*it).world;
    let mut pivot_term: int8_t = (*it).term_index;
    let mut term: *mut ecs_term_t = (*(*o).query).terms.offset(pivot_term as isize)
        as *mut ecs_term_t;
    let mut pivot_field: int8_t = (*term).field_index;
    let mut pivot_field_bit: ecs_flags32_t = (1 as ::core::ffi::c_int as ecs_flags32_t)
        << pivot_field as ::core::ffi::c_int;
    if *(*impl_0).last_event_id.offset(0 as ::core::ffi::c_int as isize)
        == (*it).event_cur && (*impl_0).last_event_field & pivot_field_bit == 0
    {
        return;
    }
    let mut is_not: bool = (*term).oper as ::core::ffi::c_int
        == EcsNot as ::core::ffi::c_int;
    if !is_not && !ecs_term_match_this(term)
        && (*(*o).query).flags & EcsQueryMatchThis as ecs_flags32_t != 0
    {
        flecs_multi_observer_invoke_fixed_src(o, it);
        return;
    }
    let mut table: *mut ecs_table_t = (*it).table;
    let mut prev_table: *mut ecs_table_t = (*it).other_table;
    if is_not {
        table = (*it).other_table;
        prev_table = (*it).table;
    }
    let mut lock_table: *mut ecs_table_t = flecs_observer_lock_table(it, table);
    table = if !table.is_null() { table } else { &raw mut (*world).store.root };
    prev_table = if !prev_table.is_null() {
        prev_table
    } else {
        &raw mut (*world).store.root
    };
    let mut user_it: ecs_iter_t = ecs_iter_t {
        stage: ::core::ptr::null_mut::<ecs_world_t>(),
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        offset: 0,
        count: 0,
        entities: ::core::ptr::null::<ecs_entity_t>(),
        ptrs: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        trs: ::core::ptr::null_mut::<*const ecs_table_record_t>(),
        columns: ::core::ptr::null::<int16_t>(),
        sizes: ::core::ptr::null::<ecs_size_t>(),
        table: ::core::ptr::null_mut::<ecs_table_t>(),
        other_table: ::core::ptr::null_mut::<ecs_table_t>(),
        ids: ::core::ptr::null_mut::<ecs_id_t>(),
        sources: ::core::ptr::null_mut::<ecs_entity_t>(),
        constrained_vars: 0,
        set_fields: 0,
        ref_fields: 0,
        row_fields: 0,
        up_fields: 0,
        system: 0,
        event: 0,
        event_id: 0,
        event_cur: 0,
        field_count: 0,
        term_index: 0,
        query: ::core::ptr::null::<ecs_query_t>(),
        param: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        delta_time: 0.,
        delta_system_time: 0.,
        frame_offset: 0,
        flags: 0,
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
    let mut match_0: bool = false;
    if is_not {
        let mut range: ecs_table_range_t = ecs_table_range_t {
            table: table,
            offset: 0,
            count: 0,
        };
        match_0 = flecs_observer_query_has_range(
            (*o).query,
            &raw mut range,
            term,
            (*it).event_id,
            &raw mut user_it,
        );
        if match_0 {
            user_it.flags = (user_it.flags as ::core::ffi::c_uint | EcsIterSkip)
                as ecs_flags32_t;
            ecs_iter_fini(&raw mut user_it);
            let mut prev_range: ecs_table_range_t = ecs_table_range_t {
                table: prev_table,
                offset: (*it).offset,
                count: (*it).count,
            };
            match_0 = flecs_observer_query_has_range(
                (*impl_0).not_query,
                &raw mut prev_range,
                term,
                (*it).event_id,
                &raw mut user_it,
            );
        }
    } else {
        let mut trivial: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        if (*impl_0).flags & EcsObserverIsMonitor as ecs_flags32_t == 0 {
            trivial = flecs_query_trivial_has_range(
                (*o).query,
                &raw mut user_it,
                (*it).stage,
                table,
                (*it).offset,
                (*it).count,
            );
        }
        if trivial >= 0 as ::core::ffi::c_int {
            match_0 = trivial != 0 as ::core::ffi::c_int;
        } else {
            let mut range_0: ecs_table_range_t = ecs_table_range_t {
                table: table,
                offset: (*it).offset,
                count: (*it).count,
            };
            match_0 = flecs_observer_query_has_range(
                (*o).query,
                &raw mut range_0,
                term,
                (*it).event_id,
                &raw mut user_it,
            );
        }
    }
    if match_0 {
        if (*impl_0).flags & EcsObserverIsMonitor as ecs_flags32_t != 0 {
            let mut table_it: ecs_iter_t = ecs_iter_t {
                stage: ::core::ptr::null_mut::<ecs_world_t>(),
                world: ::core::ptr::null_mut::<ecs_world_t>(),
                offset: 0,
                count: 0,
                entities: ::core::ptr::null::<ecs_entity_t>(),
                ptrs: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                trs: ::core::ptr::null_mut::<*const ecs_table_record_t>(),
                columns: ::core::ptr::null::<int16_t>(),
                sizes: ::core::ptr::null::<ecs_size_t>(),
                table: ::core::ptr::null_mut::<ecs_table_t>(),
                other_table: ::core::ptr::null_mut::<ecs_table_t>(),
                ids: ::core::ptr::null_mut::<ecs_id_t>(),
                sources: ::core::ptr::null_mut::<ecs_entity_t>(),
                constrained_vars: 0,
                set_fields: 0,
                ref_fields: 0,
                row_fields: 0,
                up_fields: 0,
                system: 0,
                event: 0,
                event_id: 0,
                event_cur: 0,
                field_count: 0,
                term_index: 0,
                query: ::core::ptr::null::<ecs_query_t>(),
                param: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                delta_time: 0.,
                delta_system_time: 0.,
                frame_offset: 0,
                flags: 0,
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
            let mut prev_range_0: ecs_table_range_t = ecs_table_range_t {
                table: prev_table,
                offset: 0,
                count: 0,
            };
            if flecs_observer_query_has_range(
                (*o).query,
                &raw mut prev_range_0,
                term,
                (*it).event_id,
                &raw mut table_it,
            ) {
                user_it.flags = (user_it.flags as ::core::ffi::c_uint | EcsIterSkip)
                    as ecs_flags32_t;
                table_it.flags = (table_it.flags as ::core::ffi::c_uint | EcsIterSkip)
                    as ecs_flags32_t;
                ecs_iter_fini(&raw mut table_it);
                ecs_iter_fini(&raw mut user_it);
                current_block = 2075222203805544988;
            } else {
                current_block = 2122094917359643297;
            }
        } else {
            current_block = 2122094917359643297;
        }
        match current_block {
            2075222203805544988 => {}
            _ => {
                *(*impl_0).last_event_id.offset(0 as ::core::ffi::c_int as isize) = (*it)
                    .event_cur;
                (*impl_0).last_event_field = pivot_field_bit;
                flecs_multi_observer_invoke_user_it(o, it, &raw mut user_it, lock_table);
                user_it.flags = (user_it.flags as ::core::ffi::c_uint | EcsIterSkip)
                    as ecs_flags32_t;
                ecs_iter_fini(&raw mut user_it);
            }
        }
    } else {
        (*(*o).query).eval_count -= 1;
    };
}
unsafe extern "C" fn flecs_multi_observer_invoke_no_query(mut it: *mut ecs_iter_t) {
    let mut o: *mut ecs_observer_t = (*it).ctx as *mut ecs_observer_t;
    if o.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            779 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !o.is_null() {} else {
            __assert_fail(
                b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                779 as ::core::ffi::c_uint,
                b"void flecs_multi_observer_invoke_no_query(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = o as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637362 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_observer_t_magic\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            779 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637362 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637362)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                779 as ::core::ffi::c_uint,
                b"void flecs_multi_observer_invoke_no_query(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut world: *mut ecs_world_t = (*it).world;
    let mut user_it: ecs_iter_t = *it;
    user_it.ctx = (*o).ctx;
    user_it.callback_ctx = (*o).callback_ctx;
    user_it.run_ctx = (*o).run_ctx;
    user_it.param = (*it).param;
    user_it.callback = (*o).callback;
    user_it.system = (*o).entity;
    user_it.event = (*it).event;
    let mut old_system: ecs_entity_t = flecs_stage_set_system(
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        (*o).entity,
    );
    let mut lock_table: *mut ecs_table_t = flecs_observer_lock_table(it, (*it).table);
    ecs_table_lock((*it).world, lock_table);
    if (*o).run.is_some() {
        user_it.next = Some(
            flecs_default_next_callback as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
        ) as ecs_iter_next_action_t;
        (*o).run.expect("non-null function pointer")(&raw mut user_it);
    } else {
        user_it.callback.expect("non-null function pointer")(&raw mut user_it);
    }
    ecs_table_unlock((*it).world, lock_table);
    flecs_stage_set_system(
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        old_system,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_default_next_callback(mut it: *mut ecs_iter_t) -> bool {
    if (*it).interrupted_by != 0 {
        return false_0 != 0
    } else {
        if !((*it).system != 0 as ecs_entity_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"it->system != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                816 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*it).system != 0 as ecs_entity_t {} else {
                __assert_fail(
                    b"it->system != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    816 as ::core::ffi::c_uint,
                    b"_Bool flecs_default_next_callback(ecs_iter_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        (*it).interrupted_by = (*it).system;
        return true_0 != 0;
    };
}
unsafe extern "C" fn flecs_multi_observer_builtin_run(mut it: *mut ecs_iter_t) {
    let mut o: *mut ecs_observer_t = (*it).ctx as *mut ecs_observer_t;
    let mut run: ecs_run_action_t = (*o).run;
    if run.is_some() {
        if (*(o as uintptr_t as *mut ecs_observer_impl_t)).flags
            & EcsObserverBypassQuery as ecs_flags32_t != 0
        {
            (*it).next = Some(
                flecs_default_next_callback
                    as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
            ) as ecs_iter_next_action_t;
            (*it).callback = Some(
                flecs_multi_observer_invoke
                    as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
            ) as ecs_iter_action_t;
            (*it).interrupted_by = 0 as ecs_entity_t;
            (*it).run_ctx = (*o).run_ctx;
            run.expect("non-null function pointer")(it);
            return;
        }
    }
    flecs_multi_observer_invoke(it);
}
unsafe extern "C" fn flecs_observer_yield_existing(
    mut world: *mut ecs_world_t,
    mut o: *mut ecs_observer_t,
    mut yield_on_remove: bool,
) {
    let mut run: ecs_run_action_t = (*o).run;
    if run.is_none() {
        run = Some(
            flecs_multi_observer_invoke_no_query
                as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ) as ecs_run_action_t;
    }
    flecs_commands_begin(world, flecs_stage_from_readonly_world(world));
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = (*o).event_count as ::core::ffi::c_int;
    let mut current_block_23: u64;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        let mut event: ecs_entity_t = (*o).events[i as usize];
        if event == EcsOnRemove {
            if !yield_on_remove {
                current_block_23 = 715039052867723359;
            } else {
                current_block_23 = 11650488183268122163;
            }
        } else if yield_on_remove {
            current_block_23 = 715039052867723359;
        } else {
            current_block_23 = 11650488183268122163;
        }
        match current_block_23 {
            11650488183268122163 => {
                let mut it: ecs_iter_t = ecs_iter_t {
                    stage: ::core::ptr::null_mut::<ecs_world_t>(),
                    world: ::core::ptr::null_mut::<ecs_world_t>(),
                    offset: 0,
                    count: 0,
                    entities: ::core::ptr::null::<ecs_entity_t>(),
                    ptrs: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                    trs: ::core::ptr::null_mut::<*const ecs_table_record_t>(),
                    columns: ::core::ptr::null::<int16_t>(),
                    sizes: ::core::ptr::null::<ecs_size_t>(),
                    table: ::core::ptr::null_mut::<ecs_table_t>(),
                    other_table: ::core::ptr::null_mut::<ecs_table_t>(),
                    ids: ::core::ptr::null_mut::<ecs_id_t>(),
                    sources: ::core::ptr::null_mut::<ecs_entity_t>(),
                    constrained_vars: 0,
                    set_fields: 0,
                    ref_fields: 0,
                    row_fields: 0,
                    up_fields: 0,
                    system: 0,
                    event: 0,
                    event_id: 0,
                    event_cur: 0,
                    field_count: 0,
                    term_index: 0,
                    query: ::core::ptr::null::<ecs_query_t>(),
                    param: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    delta_time: 0.,
                    delta_system_time: 0.,
                    frame_offset: 0,
                    flags: 0,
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
                if !(*o).query.is_null() {
                    it = ecs_query_iter(ecs_get_stage(world, 0 as int32_t), (*o).query);
                } else {
                    it = ecs_each_id(
                        ecs_get_stage(world, 0 as int32_t),
                        (*(o as uintptr_t as *mut ecs_observer_impl_t)).register_id,
                    );
                }
                it.system = (*o).entity;
                it.ctx = o as *mut ::core::ffi::c_void;
                it.callback = Some(
                    flecs_default_uni_observer_run_callback
                        as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
                ) as ecs_iter_action_t;
                it.callback_ctx = (*o).callback_ctx;
                it.run_ctx = (*o).run_ctx;
                it.event = (*o).events[i as usize];
                while if !(*o).query.is_null() {
                    ecs_query_next(&raw mut it) as ::core::ffi::c_int
                } else {
                    ecs_each_next(&raw mut it) as ::core::ffi::c_int
                } != 0
                {
                    it.event_id = *it.ids.offset(0 as ::core::ffi::c_int as isize);
                    (*world).event_id += 1;
                    it.event_cur = (*world).event_id;
                    let mut next: ecs_iter_next_action_t = it.next;
                    it.next = Some(
                        flecs_default_next_callback
                            as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
                    ) as ecs_iter_next_action_t;
                    run.expect("non-null function pointer")(&raw mut it);
                    it.next = next;
                    it.interrupted_by = 0 as ecs_entity_t;
                }
            }
            _ => {}
        }
        i += 1;
    }
    flecs_commands_end(world, flecs_stage_from_readonly_world(world));
}
unsafe extern "C" fn flecs_uni_observer_init(
    mut world: *mut ecs_world_t,
    mut o: *mut ecs_observer_t,
    mut component_id: ecs_id_t,
    mut desc: *const ecs_observer_desc_t,
) -> ::core::ffi::c_int {
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    (*impl_0).last_event_id = (*desc).last_event_id;
    if (*impl_0).last_event_id.is_null() {
        (*impl_0).last_event_id = &raw mut (*impl_0).last_event_id_storage;
    }
    (*impl_0).register_id = component_id;
    if ecs_id_is_tag(world, component_id) {
        let mut e: int32_t = 0;
        let mut count: int32_t = (*o).event_count;
        let mut has_on_add: bool = false_0 != 0;
        e = 0 as ::core::ffi::c_int as int32_t;
        while e < count {
            if (*o).events[e as usize] == EcsOnAdd {
                has_on_add = true_0 != 0;
            }
            e += 1;
        }
        e = 0 as ::core::ffi::c_int as int32_t;
        while e < count {
            if (*o).events[e as usize] == EcsOnSet {
                if has_on_add {
                    (*o).events[e as usize] = 0 as ecs_entity_t;
                } else {
                    (*o).events[e as usize] = EcsOnAdd;
                }
            }
            e += 1;
        }
    }
    flecs_observer_update_registration(world, o, 1 as int32_t);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_observer_add_child(
    mut world: *mut ecs_world_t,
    mut o: *mut ecs_observer_t,
    mut child_desc: *const ecs_observer_desc_t,
) -> ::core::ffi::c_int {
    if (*child_desc).query.flags & (1 as ecs_flags32_t) << 29 as ::core::ffi::c_uint == 0
    {
        ecs_assert_log_(
            7 as int32_t,
            b"child_desc->query.flags & EcsQueryNested\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            946 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*child_desc).query.flags & (1 as ecs_flags32_t) << 29 as ::core::ffi::c_uint
            != 0
        {} else {
            __assert_fail(
                b"child_desc->query.flags & (1u << 29u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                946 as ::core::ffi::c_uint,
                b"int flecs_observer_add_child(ecs_world_t *, ecs_observer_t *, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut child_observer: *mut ecs_observer_t = flecs_observer_init(
        world,
        0 as ecs_entity_t,
        child_desc,
    );
    if child_observer.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    let ref mut fresh3 = *(ecs_vec_append(
        &raw mut (*world).allocator,
        &raw mut (*impl_0).children,
        ::core::mem::size_of::<*mut ecs_observer_t>() as ecs_size_t,
    ) as *mut *mut ecs_observer_t)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh3 = child_observer;
    (*child_observer).entity = (*o).entity;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_multi_observer_init(
    mut world: *mut ecs_world_t,
    mut o: *mut ecs_observer_t,
    mut desc: *const ecs_observer_desc_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    (*impl_0).last_event_id = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<int32_t>() as ecs_size_t) as *mut int32_t;
    (*impl_0).flags = ((*impl_0).flags as ::core::ffi::c_uint | EcsObserverIsMulti)
        as ecs_flags32_t;
    ecs_vec_init_w_dbg_info(
        &raw mut (*world).allocator,
        &raw mut (*impl_0).children,
        ::core::mem::size_of::<*mut ecs_observer_t>() as ecs_size_t,
        2 as int32_t,
        b"vec<ecs_observer_t*>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut query: *mut ecs_query_t = (*o).query;
    let mut child_desc: ecs_observer_desc_t = *desc;
    child_desc.last_event_id = (*impl_0).last_event_id;
    child_desc.run = None;
    child_desc.callback = Some(
        flecs_multi_observer_builtin_run as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    child_desc.ctx = o as *mut ::core::ffi::c_void;
    child_desc.ctx_free = None;
    child_desc.query.expr = ::core::ptr::null::<::core::ffi::c_char>();
    child_desc.callback_ctx = NULL;
    child_desc.callback_ctx_free = None;
    child_desc.run_ctx = NULL;
    child_desc.run_ctx_free = None;
    child_desc.yield_existing = false_0 != 0;
    child_desc.flags_ = (child_desc.flags_ as ::core::ffi::c_uint
        & !(EcsObserverYieldOnCreate | EcsObserverYieldOnDelete)) as ecs_flags32_t;
    memset(
        &raw mut child_desc.entity as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t,
    );
    memset(
        &raw mut child_desc.query.terms as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[ecs_term_t; 32]>() as ecs_size_t as size_t,
    );
    memset(
        &raw mut child_desc.query as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_query_desc_t>() as ecs_size_t as size_t,
    );
    memcpy(
        &raw mut child_desc.events as *mut ecs_entity_t as *mut ::core::ffi::c_void,
        &raw mut (*o).events as *mut ecs_entity_t as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t)
            .wrapping_mul((*o).event_count as size_t),
    );
    child_desc.query.flags = (child_desc.query.flags as ::core::ffi::c_uint
        | EcsQueryNested) as ecs_flags32_t;
    let mut i: ::core::ffi::c_int = 0;
    let mut term_count: ::core::ffi::c_int = (*query).term_count as ::core::ffi::c_int;
    let mut optional_only: bool = (*query).flags & EcsQueryMatchThis as ecs_flags32_t
        != 0;
    let mut has_not: bool = false_0 != 0;
    i = 0 as ::core::ffi::c_int;
    while i < term_count {
        if (*(*query).terms.offset(i as isize)).oper as ::core::ffi::c_int
            != EcsOptional as ::core::ffi::c_int
        {
            if ecs_term_match_this(
                (*query).terms.offset(i as isize) as *mut ecs_term_t,
            ) {
                optional_only = false_0 != 0;
            }
        }
        if (*(*query).terms.offset(i as isize)).oper as ::core::ffi::c_int
            == EcsNot as ::core::ffi::c_int
            && (*(*query).terms.offset(i as isize)).inout as ::core::ffi::c_int
                != EcsInOutFilter as ::core::ffi::c_int
        {
            has_not = true_0 != 0;
        }
        i += 1;
    }
    let mut only_table_events: bool = true_0 != 0;
    i = 0 as ::core::ffi::c_int;
    while (i as int32_t) < (*o).event_count {
        let mut e: ecs_entity_t = (*o).events[i as usize];
        if e != EcsOnTableCreate && e != EcsOnTableDelete {
            only_table_events = false_0 != 0;
            break;
        } else {
            i += 1;
        }
    }
    if (*query).flags & EcsQueryMatchPrefab as ecs_flags32_t != 0 {
        child_desc.query.flags = (child_desc.query.flags as ::core::ffi::c_uint
            | EcsQueryMatchPrefab) as ecs_flags32_t;
    }
    if (*query).flags & EcsQueryMatchDisabled as ecs_flags32_t != 0 {
        child_desc.query.flags = (child_desc.query.flags as ::core::ffi::c_uint
            | EcsQueryMatchDisabled) as ecs_flags32_t;
    }
    if (*query).flags & EcsQueryTableOnly as ecs_flags32_t != 0 {
        child_desc.query.flags = (child_desc.query.flags as ::core::ffi::c_uint
            | EcsQueryTableOnly) as ecs_flags32_t;
    }
    let mut self_term_handled: bool = false_0 != 0;
    i = 0 as ::core::ffi::c_int;
    's_188: loop {
        if !(i < term_count) {
            current_block = 10809827304263610514;
            break;
        }
        if !((*(*query).terms.offset(i as isize)).inout as ::core::ffi::c_int
            == EcsInOutFilter as ::core::ffi::c_int && !only_table_events)
        {
            let mut term: *mut ecs_term_t = (&raw mut child_desc.query.terms
                as *mut ecs_term_t)
                .offset(0 as ::core::ffi::c_int as isize) as *mut ecs_term_t;
            child_desc.term_index_ = (*(*query).terms.offset(i as isize)).field_index;
            *term = *(*query).terms.offset(i as isize);
            if !(!ecs_term_match_this(term)
                && (*term).src.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0)
            {
                let mut oper: int16_t = (*term).oper;
                let mut id: ecs_id_t = (*term).id;
                if only_table_events {
                    if ecs_term_match_this(term) as ::core::ffi::c_int != 0
                        && (*term).src.id as ::core::ffi::c_ulonglong & EcsTraverseFlags
                            == EcsSelf
                    {
                        if oper as ::core::ffi::c_int == EcsAnd as ::core::ffi::c_int {
                            if !self_term_handled {
                                self_term_handled = true_0 != 0;
                                current_block = 9627623479216730126;
                            } else {
                                current_block = 14832935472441733737;
                            }
                        } else {
                            current_block = 9627623479216730126;
                        }
                    } else {
                        current_block = 9627623479216730126;
                    }
                } else {
                    current_block = 9627623479216730126;
                }
                match current_block {
                    14832935472441733737 => {}
                    _ => {
                        if oper as ::core::ffi::c_int == EcsAndFrom as ::core::ffi::c_int
                            || oper as ::core::ffi::c_int
                                == EcsOrFrom as ::core::ffi::c_int
                        {
                            let mut type_0: *const ecs_type_t = ecs_get_type(
                                world,
                                id as ecs_entity_t,
                            );
                            if !type_0.is_null() {
                                let mut ti: int32_t = 0;
                                let mut ti_count: int32_t = (*type_0).count;
                                let mut ti_ids: *mut ecs_id_t = (*type_0).array;
                                (*term).oper = EcsAnd as ::core::ffi::c_int as int16_t;
                                ti = 0 as ::core::ffi::c_int as int32_t;
                                while ti < ti_count {
                                    let mut ti_id: ecs_id_t = *ti_ids.offset(ti as isize);
                                    let mut cr: *mut ecs_component_record_t = flecs_components_get(
                                        world,
                                        ti_id,
                                    );
                                    if !((*cr).flags
                                        & EcsIdOnInstantiateDontInherit as ecs_flags32_t != 0)
                                    {
                                        (*term).first.name = ::core::ptr::null::<
                                            ::core::ffi::c_char,
                                        >();
                                        (*term).first.id = *ti_ids.offset(ti as isize)
                                            as ecs_entity_t;
                                        (*term).id = *ti_ids.offset(ti as isize);
                                        if flecs_observer_add_child(world, o, &raw mut child_desc)
                                            != 0
                                        {
                                            current_block = 14386420397467666428;
                                            break 's_188;
                                        }
                                    }
                                    ti += 1;
                                }
                            }
                        } else {
                            if oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int
                            {
                                (*term).oper = EcsAnd as ::core::ffi::c_int as int16_t;
                            }
                            if optional_only {
                                (*term).id = EcsAny as ecs_id_t;
                                (*term).first.id = EcsAny;
                                (*term).src.id = (EcsThis as ::core::ffi::c_ulonglong
                                    | EcsIsVariable | EcsSelf) as ecs_entity_t;
                                (*term).second.id = 0 as ecs_entity_t;
                                current_block = 6367734732029634840;
                            } else if (*term).oper as ::core::ffi::c_int
                                == EcsOptional as ::core::ffi::c_int
                            {
                                if only_table_events as ::core::ffi::c_int != 0
                                    || (*desc).events[0 as ::core::ffi::c_int as usize]
                                        == EcsMonitor
                                {
                                    current_block = 14832935472441733737;
                                } else {
                                    current_block = 6367734732029634840;
                                }
                            } else {
                                current_block = 6367734732029634840;
                            }
                            match current_block {
                                14832935472441733737 => {}
                                _ => {
                                    if flecs_observer_add_child(world, o, &raw mut child_desc)
                                        != 0
                                    {
                                        current_block = 14386420397467666428;
                                        break;
                                    }
                                    if optional_only {
                                        current_block = 10809827304263610514;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    match current_block {
        14386420397467666428 => return -(1 as ::core::ffi::c_int),
        _ => {
            if has_not {
                let mut not_desc: ecs_query_desc_t = (*desc).query;
                not_desc.expr = ::core::ptr::null::<::core::ffi::c_char>();
                memcpy(
                    &raw mut not_desc.terms as *mut ecs_term_t
                        as *mut ::core::ffi::c_void,
                    (*(*o).query).terms as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<ecs_term_t>() as ecs_size_t as size_t)
                        .wrapping_mul(term_count as size_t),
                );
                i = 0 as ::core::ffi::c_int;
                while i < term_count {
                    if not_desc.terms[i as usize].oper as ::core::ffi::c_int
                        == EcsNot as ::core::ffi::c_int
                    {
                        not_desc.terms[i as usize].oper = EcsOptional
                            as ::core::ffi::c_int as int16_t;
                    }
                    i += 1;
                }
                let ref mut fresh2 = (*(o as uintptr_t as *mut ecs_observer_impl_t))
                    .not_query;
                *fresh2 = ecs_query_init(world, &raw mut not_desc);
            }
            return 0 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn flecs_observer_poly_fini(mut ptr: *mut ::core::ffi::c_void) {
    flecs_observer_fini(ptr as *mut ecs_observer_t);
}
unsafe extern "C" fn flecs_observer_init_trivial(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_query_desc_t,
    mut term: *mut ecs_term_t,
    mut flags: *mut ecs_flags32_t,
) -> bool {
    if !(*desc).expr.is_null() || (*desc).order_by_callback.is_some()
        || (*desc).group_by_callback.is_some()
        || !ecs_term_is_initialized(
            (&raw const (*desc).terms as *const ecs_term_t)
                .offset(0 as ::core::ffi::c_int as isize) as *const ecs_term_t,
        )
        || ecs_term_is_initialized(
            (&raw const (*desc).terms as *const ecs_term_t)
                .offset(1 as ::core::ffi::c_int as isize) as *const ecs_term_t,
        ) as ::core::ffi::c_int != 0
    {
        return false_0 != 0;
    }
    *term = (*desc).terms[0 as ::core::ffi::c_int as usize];
    let mut ctx: ecs_query_validator_ctx_t = ecs_query_validator_ctx_t {
        world: world,
        desc: desc,
        query: ::core::ptr::null_mut::<ecs_query_t>(),
        term: term,
        term_index: 0,
    };
    if flecs_term_finalize(world, term, &raw mut ctx) != 0 {
        return false_0 != 0;
    }
    let mut wildcard: bool = ecs_id_is_wildcard((*term).id);
    let mut disabled: bool = (*term).id == EcsDisabled;
    let mut prefab: bool = (*term).id == EcsPrefab;
    let mut special: bool = wildcard as ::core::ffi::c_int != 0
        || disabled as ::core::ffi::c_int != 0 || prefab as ::core::ffi::c_int != 0;
    if (*term).oper as ::core::ffi::c_int != EcsAnd as ::core::ffi::c_int
        || !ecs_term_match_this(term)
        || (*term).src.id as ::core::ffi::c_ulonglong & EcsTraverseFlags != EcsSelf
        || (*term).trav != 0
        || (((*term).id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
        || (*term).flags_ as ::core::ffi::c_uint
            & (EcsTermIsToggle | EcsTermDontFragment | EcsTermIsSparse
                | EcsTermTransitive | EcsTermReflexive | EcsTermIdInherited
                | EcsTermIsMember) != 0
        || !special
            && ((*term).flags_ as ::core::ffi::c_uint & EcsTermIsTrivial == 0
                || (*term).inout as ::core::ffi::c_int != 0)
        || wildcard as ::core::ffi::c_int != 0 && (*term).id != EcsAny
            && (*term).flags_ as ::core::ffi::c_uint & EcsTermIsCacheable == 0
    {
        return false_0 != 0;
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, (*term).id);
    let mut cr_flags: ecs_flags32_t = if !cr.is_null() {
        (*cr).flags
    } else {
        flecs_component_get_flags(world, (*term).id)
    };
    if cr_flags & (EcsIdSparse as ecs_flags32_t | EcsIdDontFragment as ecs_flags32_t)
        != 0
    {
        return false_0 != 0;
    }
    if (*desc).terms[0 as ::core::ffi::c_int as usize].src.id == 0
        && (*desc).terms[0 as ::core::ffi::c_int as usize].src.name.is_null()
        && cr_flags & EcsIdSingleton as ecs_flags32_t != 0
    {
        return false_0 != 0;
    }
    *flags = (*desc).flags;
    if disabled {
        *flags = (*flags as ::core::ffi::c_uint | EcsQueryMatchDisabled)
            as ecs_flags32_t;
    }
    if prefab {
        *flags = (*flags as ::core::ffi::c_uint | EcsQueryMatchPrefab) as ecs_flags32_t;
    }
    flecs_component_lock(world, (*term).id);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observer_init(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut desc: *const ecs_observer_desc_t,
) -> *mut ecs_observer_t {
    let mut current_block: u64;
    if !flecs_poly_is_(world as *const ::core::ffi::c_void, 0x65637377 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"flecs_poly_is(world, ecs_world_t)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1241 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if flecs_poly_is_(
            world as *const ::core::ffi::c_void,
            0x65637377 as int32_t,
        ) {} else {
            __assert_fail(
                b"flecs_poly_is_(world, (0x65637377))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1241 as ::core::ffi::c_uint,
                b"ecs_observer_t *flecs_observer_init(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc).callback.is_some() || (*desc).run.is_some()) {
        ecs_assert_log_(
            1 as int32_t,
            b"desc->callback != NULL || desc->run != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1244 as int32_t,
            b"cannot create observer: must at least specify callback or run\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*desc).callback.is_some() || (*desc).run.is_some() {} else {
            __assert_fail(
                b"desc->callback != ((void*)0) || desc->run != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1244 as ::core::ffi::c_uint,
                b"ecs_observer_t *flecs_observer_init(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_observer_impl_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*world).allocator,
            ::core::mem::size_of::<ecs_observer_impl_t>() as ecs_size_t,
        ),
        b"ecs_observer_impl_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_observer_impl_t;
    if impl_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"impl != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1248 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !impl_0.is_null() {} else {
            __assert_fail(
                b"impl != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1248 as ::core::ffi::c_uint,
                b"ecs_observer_t *flecs_observer_init(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*world).observable.last_observer_id = (*world)
        .observable
        .last_observer_id
        .wrapping_add(1);
    (*impl_0).id = (*world).observable.last_observer_id;
    flecs_poly_init_(
        impl_0 as *mut ::core::ffi::c_void,
        ecs_observer_t_magic as int32_t,
        ::core::mem::size_of::<ecs_observer_t>() as ecs_size_t,
        &raw mut ecs_observer_t_mixins,
    );
    let mut o: *mut ecs_observer_t = &raw mut (*impl_0).pub_0;
    (*o).world = world;
    (*impl_0).dtor = Some(
        flecs_observer_poly_fini as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
    ) as flecs_poly_dtor_t;
    let mut query_desc: ecs_query_desc_t = (*desc).query;
    query_desc.entity = 0 as ecs_entity_t;
    query_desc.cache_kind = EcsQueryCacheNone;
    if (query_desc.expr.is_null()
        || *query_desc.expr.offset(0 as ::core::ffi::c_int as isize) == 0)
        && !ecs_term_is_initialized(
            (&raw mut query_desc.terms as *mut ecs_term_t)
                .offset(0 as ::core::ffi::c_int as isize) as *mut ecs_term_t,
        )
    {
        query_desc.expr = ::core::ptr::null::<::core::ffi::c_char>();
        query_desc.terms[0 as ::core::ffi::c_int as usize].id = EcsAny as ecs_id_t;
    }
    let mut trivial_term: ecs_term_t = ecs_term_t {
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
    };
    let mut terms: *mut ecs_term_t = &raw mut trivial_term;
    let mut term_count: int32_t = 1 as int32_t;
    let mut query_flags: ecs_flags32_t = 0 as ecs_flags32_t;
    let mut trivial: bool = (*desc).events[0 as ::core::ffi::c_int as usize]
        != EcsMonitor
        && flecs_observer_init_trivial(
            world,
            &raw mut query_desc,
            &raw mut trivial_term,
            &raw mut query_flags,
        ) as ::core::ffi::c_int != 0;
    if !trivial {
        (*o).query = ecs_query_init(world, &raw mut query_desc);
        let mut query: *mut ecs_query_t = (*o).query;
        if query.is_null() {
            flecs_observer_fini(o);
            return ::core::ptr::null_mut::<ecs_observer_t>();
        }
        terms = (*query).terms;
        term_count = (*query).term_count as int32_t;
        query_flags = (*query).flags;
    }
    if !(term_count > 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"term_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1289 as int32_t,
            b"observer must have at least one term\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if term_count > 0 as int32_t {} else {
            __assert_fail(
                b"term_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1289 as ::core::ffi::c_uint,
                b"ecs_observer_t *flecs_observer_init(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut var_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while (i as int32_t) < term_count {
        let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        if !ecs_term_match_this(term) {
            if (*term).src.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 {
                var_count += 1;
            }
        }
        i += 1;
    }
    if !(term_count > var_count as int32_t) {
        ecs_assert_log_(
            6 as int32_t,
            b"term_count > var_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1305 as int32_t,
            b"observers with only non-$this variable sources are not yet supported\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if term_count > var_count as int32_t {} else {
            __assert_fail(
                b"term_count > var_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1305 as ::core::ffi::c_uint,
                b"ecs_observer_t *flecs_observer_init(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*o).run = (*desc).run;
    (*o).callback = (*desc).callback;
    (*o).ctx = (*desc).ctx;
    (*o).callback_ctx = (*desc).callback_ctx;
    (*o).run_ctx = (*desc).run_ctx;
    (*o).ctx_free = (*desc).ctx_free;
    (*o).callback_ctx_free = (*desc).callback_ctx_free;
    (*o).run_ctx_free = (*desc).run_ctx_free;
    (*o).observable = flecs_get_observable(world as *const ::core::ffi::c_void);
    (*o).entity = entity;
    (*o).world = world;
    (*impl_0).term_index = (*desc).term_index_;
    (*impl_0).flags = ((*impl_0).flags as ::core::ffi::c_uint
        | ((*desc).flags_
            | query_flags
                & (EcsQueryMatchPrefab as ecs_flags32_t
                    | EcsQueryMatchDisabled as ecs_flags32_t)) as ::core::ffi::c_uint)
        as ecs_flags32_t;
    if (*desc).yield_existing as ::core::ffi::c_int != 0
        && (*desc).flags_
            & ((1 as ecs_flags32_t) << 8 as ::core::ffi::c_uint
                | (1 as ecs_flags32_t) << 9 as ::core::ffi::c_uint) != 0
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!(desc->yield_existing && (desc->flags_ & (EcsObserverYieldOnCreate|EcsObserverYieldOnDelete)))\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1327 as int32_t,
            b"cannot set yield_existing and YieldOn* flags at the same time\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !((*desc).yield_existing as ::core::ffi::c_int != 0
            && (*desc).flags_
                & ((1 as ecs_flags32_t) << 8 as ::core::ffi::c_uint
                    | (1 as ecs_flags32_t) << 9 as ::core::ffi::c_uint) != 0)
        {} else {
            __assert_fail(
                b"!(desc->yield_existing && (desc->flags_ & ((1u << 8u)|(1u << 9u))))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1327 as ::core::ffi::c_uint,
                b"ecs_observer_t *flecs_observer_init(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    i = 0 as ::core::ffi::c_int;
    while i < FLECS_EVENT_DESC_MAX {
        let mut event: ecs_entity_t = (*desc).events[i as usize];
        if event == 0 {
            break;
        }
        if event == EcsMonitor {
            if !(i == 0 as ::core::ffi::c_int) {
                ecs_assert_log_(
                    2 as int32_t,
                    b"i == 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1340 as int32_t,
                    b"monitor observers can only have a single Monitor event\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if i == 0 as ::core::ffi::c_int {} else {
                    __assert_fail(
                        b"i == 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1340 as ::core::ffi::c_uint,
                        b"ecs_observer_t *flecs_observer_init(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*o).events[0 as ::core::ffi::c_int as usize] = EcsOnAdd;
            (*o).events[1 as ::core::ffi::c_int as usize] = EcsOnRemove;
            (*o).event_count += 1;
            (*impl_0).flags = ((*impl_0).flags as ::core::ffi::c_uint
                | EcsObserverIsMonitor) as ecs_flags32_t;
            if (*desc).yield_existing {
                (*impl_0).flags = ((*impl_0).flags as ::core::ffi::c_uint
                    | EcsObserverYieldOnCreate) as ecs_flags32_t;
                (*impl_0).flags = ((*impl_0).flags as ::core::ffi::c_uint
                    | EcsObserverYieldOnDelete) as ecs_flags32_t;
            }
        } else {
            (*o).events[i as usize] = event;
            if (*desc).yield_existing {
                if event == EcsOnRemove {
                    (*impl_0).flags = ((*impl_0).flags as ::core::ffi::c_uint
                        | EcsObserverYieldOnDelete) as ecs_flags32_t;
                } else {
                    (*impl_0).flags = ((*impl_0).flags as ::core::ffi::c_uint
                        | EcsObserverYieldOnCreate) as ecs_flags32_t;
                }
            }
        }
        (*o).event_count += 1;
        i += 1;
    }
    if !((*o).event_count != 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"o->event_count != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1366 as int32_t,
            b"observer must have at least one event\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_6: {
        if (*o).event_count != 0 as int32_t {} else {
            __assert_fail(
                b"o->event_count != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1366 as ::core::ffi::c_uint,
                b"ecs_observer_t *flecs_observer_init(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut multi: bool = false_0 != 0;
    if term_count == 1 as int32_t && (*desc).last_event_id.is_null() {
        let mut term_0: *mut ecs_term_t = terms.offset(0 as ::core::ffi::c_int as isize)
            as *mut ecs_term_t;
        multi = (multi as ::core::ffi::c_int
            | ((*term_0).oper as ::core::ffi::c_int == EcsAndFrom as ::core::ffi::c_int
                || (*term_0).oper as ::core::ffi::c_int
                    == EcsOrFrom as ::core::ffi::c_int) as ::core::ffi::c_int) as bool;
        multi = (multi as ::core::ffi::c_int
            | ((*term_0).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int)
                as ::core::ffi::c_int) as bool;
    }
    if term_count == 1 as int32_t
        && (*desc).query.flags & EcsQueryNested as ecs_flags32_t == 0
    {
        let mut term_1: *mut ecs_term_t = terms.offset(0 as ::core::ffi::c_int as isize)
            as *mut ecs_term_t;
        multi = (multi as ::core::ffi::c_int
            | (flecs_term_ref_is_named_var(&raw mut (*term_1).first)
                as ::core::ffi::c_int != 0
                || flecs_term_ref_is_named_var(&raw mut (*term_1).second)
                    as ::core::ffi::c_int != 0) as ::core::ffi::c_int) as bool;
    }
    let mut is_monitor: bool = (*impl_0).flags & EcsObserverIsMonitor as ecs_flags32_t
        != 0;
    if term_count == 1 as int32_t && !is_monitor && !multi {
        let mut term_2: *mut ecs_term_t = terms.offset(0 as ::core::ffi::c_int as isize)
            as *mut ecs_term_t;
        (*term_2).field_index = flecs_ito_(
            ::core::mem::size_of::<int8_t>() as size_t,
            flecs_signed_int8_t__ != 0,
            ((*desc).term_index_ as ::core::ffi::c_int) < 0 as ::core::ffi::c_int,
            (*desc).term_index_ as uint64_t,
            b"illegal conversion from value (desc->term_index_) to type int8_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int8_t;
        if flecs_uni_observer_init(world, o, (*term_2).id, desc) != 0 {
            current_block = 10412501659145272424;
        } else {
            current_block = 14851765859726653900;
        }
    } else if flecs_multi_observer_init(world, o, desc) != 0 {
        current_block = 10412501659145272424;
    } else {
        current_block = 14851765859726653900;
    }
    match current_block {
        10412501659145272424 => return ::core::ptr::null_mut::<ecs_observer_t>(),
        _ => {
            if (*impl_0).flags & EcsObserverYieldOnCreate as ecs_flags32_t != 0 {
                flecs_observer_yield_existing(world, o, false_0 != 0);
            }
            return o;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_observer_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_observer_desc_t,
) -> ecs_entity_t {
    let mut current_block: u64;
    let mut entity: ecs_entity_t = 0 as ecs_entity_t;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1414 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1414 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_init(ecs_world_t *, const ecs_observer_desc_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1414 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1414 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_init(ecs_world_t *, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1415 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1415 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_init(ecs_world_t *, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc)._canary == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1417 as int32_t,
            b"ecs_observer_desc_t was not initialized to zero\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*desc)._canary == 0 as int32_t {} else {
            __assert_fail(
                b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1417 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_init(ecs_world_t *, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldFini)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1419 as int32_t,
            b"cannot create observer while world is being deleted\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*world).flags & (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int == 0
        {} else {
            __assert_fail(
                b"!(world->flags & (1u << 4))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1419 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_init(ecs_world_t *, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entity_created: bool = false_0 != 0;
    entity = (*desc).entity;
    if entity == 0 && !(*desc).global_observer {
        let mut fresh0: ecs_entity_desc_t = ecs_entity_desc_t {
            _canary: 0 as int32_t,
            id: 0,
            parent: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            sep: ::core::ptr::null::<::core::ffi::c_char>(),
            root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
            symbol: ::core::ptr::null::<::core::ffi::c_char>(),
            use_low_id: false,
        };
        entity = ecs_entity_init(world, &raw mut fresh0);
        entity_created = true_0 != 0;
    }
    if entity == 0 {
        let mut o: *mut ecs_observer_t = flecs_observer_init(world, entity, desc);
        if o.is_null() {
            current_block = 5842905402401193825;
        } else {
            let ref mut fresh1 = *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*world).observable.global_observers,
                ::core::mem::size_of::<*mut ecs_observer_t>() as ecs_size_t,
            ) as *mut *mut ecs_observer_t)
                .offset(0 as ::core::ffi::c_int as isize);
            *fresh1 = o;
            current_block = 13826291924415791078;
        }
    } else {
        let mut poly: *mut EcsPoly = flecs_poly_bind_(world, entity, EcsObserver);
        if !(*poly).poly.is_null() {
            ecs_assert_log_(
                1 as int32_t,
                b"poly->poly == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1441 as int32_t,
                b"entity %s already is an observer, use ecs_observer_update() to modify\0"
                    as *const u8 as *const ::core::ffi::c_char,
                flecs_errstr(
                    ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        entity,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if (*poly).poly.is_null() {} else {
                __assert_fail(
                    b"poly->poly == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1441 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_observer_init(ecs_world_t *, const ecs_observer_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut o_0: *mut ecs_observer_t = flecs_observer_init(world, entity, desc);
        if o_0.is_null() {
            current_block = 5842905402401193825;
        } else {
            if !((*o_0).entity == entity) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"o->entity == entity\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1448 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if (*o_0).entity == entity {} else {
                    __assert_fail(
                        b"o->entity == entity\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1448 as ::core::ffi::c_uint,
                        b"ecs_entity_t ecs_observer_init(ecs_world_t *, const ecs_observer_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*poly).poly = o_0 as *mut ::core::ffi::c_void;
            if ecs_has_id(world, entity, EcsDisabled as ecs_id_t) {
                flecs_observer_set_disable_bit(
                    world,
                    entity,
                    EcsObserverIsDisabled as ecs_flags32_t,
                    true_0 != 0,
                );
            }
            if !ecs_get_name(world, entity).is_null() {
                ecs_log_(
                    0 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1460 as int32_t,
                    b"#[green]observer#[reset] %s created\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ecs_get_name(world, entity),
                );
            }
            flecs_poly_modified_(world, entity, EcsObserver);
            current_block = 13826291924415791078;
        }
    }
    match current_block {
        13826291924415791078 => return entity,
        _ => {
            if entity_created {
                ecs_delete(world, entity);
            }
            return 0 as ecs_entity_t;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_observer_update(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut desc: *const ecs_observer_desc_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1481 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1481 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_update(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1481 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1481 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_update(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1482 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1482 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_update(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc)._canary == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1484 as int32_t,
            b"ecs_observer_desc_t was not initialized to zero\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*desc)._canary == 0 as int32_t {} else {
            __assert_fail(
                b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1484 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_update(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1485 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if entity != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1485 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_update(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc).entity == 0 || (*desc).entity == entity) {
        ecs_assert_log_(
            2 as int32_t,
            b"!desc->entity || desc->entity == entity\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1487 as int32_t,
            b"ecs_observer_desc_t::entity does not match observer entity\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if (*desc).entity == 0 || (*desc).entity == entity {} else {
            __assert_fail(
                b"!desc->entity || desc->entity == entity\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1487 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_update(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldFini)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1489 as int32_t,
            b"cannot update observer while world is being deleted\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if (*world).flags & (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int == 0
        {} else {
            __assert_fail(
                b"!(world->flags & (1u << 4))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1489 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_update(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut o: *mut ecs_observer_t = flecs_poly_get_(world, entity, EcsObserver)
        as *mut ecs_observer_t;
    if o.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1494 as int32_t,
            b"entity %s is not an observer, use ecs_observer_init() to create it\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    entity,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_6: {
        if !o.is_null() {} else {
            __assert_fail(
                b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1494 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_observer_update(ecs_world_t *, ecs_entity_t, const ecs_observer_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_poly_update_ctx(
        &raw mut (*o).ctx,
        &raw mut (*o).ctx_free,
        (*desc).ctx,
        (*desc).ctx_free,
        true_0 != 0,
    );
    flecs_poly_update_ctx(
        &raw mut (*o).callback_ctx,
        &raw mut (*o).callback_ctx_free,
        (*desc).callback_ctx,
        (*desc).callback_ctx_free,
        false_0 != 0,
    );
    flecs_poly_update_ctx(
        &raw mut (*o).run_ctx,
        &raw mut (*o).run_ctx_free,
        (*desc).run_ctx,
        (*desc).run_ctx_free,
        false_0 != 0,
    );
    if (*desc).run.is_some() {
        (*o).run = (*desc).run;
        if (*desc).callback.is_none() {
            (*o).callback = None;
        }
    }
    if (*desc).callback.is_some() {
        (*o).callback = (*desc).callback;
        if (*desc).run.is_none() {
            (*o).run = None;
        }
    }
    flecs_poly_modified_(world, entity, EcsObserver);
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_observer_get(
    mut world: *const ecs_world_t,
    mut observer: ecs_entity_t,
) -> *const ecs_observer_t {
    return flecs_poly_get_(world, observer, EcsObserver) as *mut ecs_observer_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observer_fini(mut o: *mut ecs_observer_t) {
    if o.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1535 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !o.is_null() {} else {
            __assert_fail(
                b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1535 as ::core::ffi::c_uint,
                b"void flecs_observer_fini(ecs_observer_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut world: *mut ecs_world_t = (*o).world;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1538 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1538 as ::core::ffi::c_uint,
                b"void flecs_observer_fini(ecs_observer_t *)\0" as *const u8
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
            b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1538 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*hdr).type_0 == 0x65637377 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1538 as ::core::ffi::c_uint,
                b"void flecs_observer_fini(ecs_observer_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    if (*impl_0).flags & EcsObserverYieldOnDelete as ecs_flags32_t != 0 {
        flecs_observer_yield_existing(world, o, true_0 != 0);
    }
    if (*impl_0).flags & EcsObserverIsMulti as ecs_flags32_t != 0 {
        let mut children: *mut *mut ecs_observer_t = ecs_vec_first(
            &raw mut (*impl_0).children,
        ) as *mut *mut ecs_observer_t;
        let mut i: int32_t = 0;
        let mut children_count: int32_t = ecs_vec_count(&raw mut (*impl_0).children);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < children_count {
            flecs_observer_fini(*children.offset(i as isize));
            i += 1;
        }
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*impl_0).last_event_id as *mut ::core::ffi::c_void);
    } else {
        flecs_observer_update_registration(world, o, -(1 as int32_t));
    }
    ecs_vec_fini(
        &raw mut (*world).allocator,
        &raw mut (*impl_0).children,
        ::core::mem::size_of::<*mut ecs_observer_t>() as ecs_size_t,
    );
    if !(*o).query.is_null() {
        ecs_query_fini((*o).query);
    } else if (*impl_0).register_id != 0 {
        flecs_component_unlock(world, (*impl_0).register_id);
    }
    if !(*impl_0).not_query.is_null() {
        ecs_query_fini((*impl_0).not_query);
    }
    if (*o).ctx_free.is_some() {
        (*o).ctx_free.expect("non-null function pointer")((*o).ctx);
    }
    if (*o).callback_ctx_free.is_some() {
        (*o).callback_ctx_free.expect("non-null function pointer")((*o).callback_ctx);
    }
    if (*o).run_ctx_free.is_some() {
        (*o).run_ctx_free.expect("non-null function pointer")((*o).run_ctx);
    }
    flecs_poly_fini_(o as *mut ::core::ffi::c_void, ecs_observer_t_magic as int32_t);
    flecs_bfree_w_dbg_info(
        if !o.is_null() {
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_observer_impl_t>() as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        o as *mut ::core::ffi::c_void,
        b"ecs_observer_impl_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observer_set_disable_bit(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut bit: ecs_flags32_t,
    mut cond: bool,
) {
    let mut poly: *const EcsPoly = ecs_get_id(
        world,
        e,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsObserver as uint32_t as ecs_id_t),
    ) as *const EcsPoly;
    if poly.is_null() || (*poly).poly.is_null() {
        return;
    }
    let mut o: *mut ecs_observer_t = (*poly).poly as *mut ecs_observer_t;
    let mut impl_0: *mut ecs_observer_impl_t = o as uintptr_t
        as *mut ecs_observer_impl_t;
    if (*impl_0).flags & EcsObserverIsMulti as ecs_flags32_t != 0 {
        let mut children: *mut *mut ecs_observer_t = ecs_vec_first(
            &raw mut (*impl_0).children,
        ) as *mut *mut ecs_observer_t;
        let mut i: int32_t = 0;
        let mut children_count: int32_t = ecs_vec_count(&raw mut (*impl_0).children);
        if children_count != 0 {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < children_count {
                if cond as ::core::ffi::c_int != 0 {
                    (*(*children.offset(i as isize) as uintptr_t
                        as *mut ecs_observer_impl_t))
                        .flags |= bit;
                } else {
                    (*(*children.offset(i as isize) as uintptr_t
                        as *mut ecs_observer_impl_t))
                        .flags &= !bit;
                };
                i += 1;
            }
        }
    } else {
        if o.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"o != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1610 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !o.is_null() {} else {
                __assert_fail(
                    b"o != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1610 as ::core::ffi::c_uint,
                    b"void flecs_observer_set_disable_bit(ecs_world_t *, ecs_entity_t, ecs_flags32_t, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut hdr: *const ecs_header_t = o as *const ecs_header_t;
        let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
        if !((*hdr).type_0 == 0x65637362 as int32_t) {
            ecs_assert_log_(
                2 as int32_t,
                b"hdr->type == ecs_observer_t_magic\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1610 as int32_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                type_name,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*hdr).type_0 == 0x65637362 as int32_t {} else {
                __assert_fail(
                    b"hdr->type == (0x65637362)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/observer.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1610 as ::core::ffi::c_uint,
                    b"void flecs_observer_set_disable_bit(ecs_world_t *, ecs_entity_t, ecs_flags32_t, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if cond as ::core::ffi::c_int != 0 {
            (*impl_0).flags |= bit;
        } else {
            (*impl_0).flags &= !bit;
        };
    };
}
unsafe extern "C" fn flecs_observer_disable_module(
    mut world: *mut ecs_world_t,
    mut module: ecs_entity_t,
    mut should_disable: bool,
) {
    let mut child_it: ecs_iter_t = ecs_children(world, module);
    while ecs_children_next(&raw mut child_it) {
        let mut table: *mut ecs_table_t = child_it.table;
        let mut table_disabled: bool = (*table).flags
            & EcsTableIsDisabled as ecs_flags32_t != 0;
        let mut i: int32_t = 0;
        if ecs_table_has_id(world, table, EcsModule as ecs_id_t) as ::core::ffi::c_int
            != 0 && !table_disabled
        {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < child_it.count {
                flecs_observer_disable_module(
                    world,
                    *child_it.entities.offset(i as isize),
                    should_disable,
                );
                i += 1;
            }
        } else {
            if !ecs_table_has_id(world, table, EcsObserver as ecs_id_t) {
                continue;
            }
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < child_it.count {
                flecs_observer_set_disable_bit(
                    world,
                    *child_it.entities.offset(i as isize),
                    EcsObserverIsParentDisabled as ecs_flags32_t,
                    should_disable,
                );
                i += 1;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_observer_table_disable(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
    mut count: int32_t,
    mut should_disable: bool,
) {
    let mut is_module: bool = (*table).flags & EcsTableHasModule as ecs_flags32_t != 0
        && ecs_table_has_id(world, table, EcsModule as ecs_id_t) as ::core::ffi::c_int
            != 0;
    if !is_module && !ecs_table_has_id(world, table, EcsObserver as ecs_id_t) {
        return;
    }
    let mut entities: *const ecs_entity_t = (ecs_table_entities
        as unsafe extern "C" fn(*const ecs_table_t) -> *const ecs_entity_t)(table)
        .offset(row as isize) as *const ecs_entity_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut e: ecs_entity_t = *entities.offset(i as isize);
        flecs_observer_set_disable_bit(
            world,
            e,
            EcsObserverIsDisabled as ecs_flags32_t,
            should_disable,
        );
        if is_module {
            flecs_observer_disable_module(world, e, should_disable);
        }
        i += 1;
    }
}

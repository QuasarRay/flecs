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
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_ensure(map: *mut ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_remove(map: *mut ecs_map_t, key: ecs_map_key_t) -> ecs_map_val_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_default_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_components_ensure(
        world: *mut ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static FLECS_IDEcsIdentifierID_: ecs_entity_t;
    static FLECS_IDEcsPolyID_: ecs_entity_t;
    static EcsQuery: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsExclusive: ecs_entity_t;
    static EcsPairIsTag: ecs_entity_t;
    static EcsSymbol: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsDisabled: ecs_entity_t;
    static EcsPreStore: ecs_entity_t;
    static EcsOnStore: ecs_entity_t;
    fn ecs_new(world: *mut ecs_world_t) -> ecs_entity_t;
    fn ecs_new_w_id(world: *mut ecs_world_t, component: ecs_id_t) -> ecs_entity_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_remove_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_ensure_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_ref_init_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> ecs_ref_t;
    fn ecs_ref_get_id(
        world: *const ecs_world_t,
        ref_0: *mut ecs_ref_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_modified_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    );
    fn ecs_set_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
        ptr: *const ::core::ffi::c_void,
    );
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_get_target(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        rel: ecs_entity_t,
        index: int32_t,
    ) -> ecs_entity_t;
    fn ecs_get_parent(world: *const ecs_world_t, entity: ecs_entity_t) -> ecs_entity_t;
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
    fn ecs_iter_fini(it: *mut ecs_iter_t);
    fn ecs_iter_set_var(it: *mut ecs_iter_t, var_id: int32_t, entity: ecs_entity_t);
    fn ecs_iter_get_var(it: *mut ecs_iter_t, var_id: int32_t) -> ecs_entity_t;
    fn ecs_iter_get_var_count(it: *const ecs_iter_t) -> int32_t;
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_get_id(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
        offset: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_has_id(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_search(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
        component_out: *mut ecs_id_t,
    ) -> int32_t;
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
    fn FlecsTimerImport(world: *mut ecs_world_t);
    fn FlecsPipelineImport(world: *mut ecs_world_t);
    fn ecs_system_init(
        world: *mut ecs_world_t,
        desc: *const ecs_system_desc_t,
    ) -> ecs_entity_t;
    fn ecs_system_update(
        world: *mut ecs_world_t,
        system: ecs_entity_t,
        desc: *const ecs_system_desc_t,
    ) -> ecs_entity_t;
    static mut EcsMetric: ecs_entity_t;
    static mut FLECS_IDEcsMetricID_: ecs_entity_t;
    static mut EcsCounter: ecs_entity_t;
    static mut FLECS_IDEcsMetricValueID_: ecs_entity_t;
    static mut FLECS_IDEcsMetricSourceID_: ecs_entity_t;
    fn FlecsMetricsImport(world: *mut ecs_world_t);
    static mut FLECS_IDEcsAlertID_: ecs_entity_t;
    static mut FLECS_IDEcsAlertInstanceID_: ecs_entity_t;
    static mut FLECS_IDEcsAlertsActiveID_: ecs_entity_t;
    static mut EcsAlertInfo: ecs_entity_t;
    static mut FLECS_IDEcsAlertInfoID_: ecs_entity_t;
    static mut FLECS_IDEcsAlertWarningID_: ecs_entity_t;
    static mut EcsAlertWarning: ecs_entity_t;
    static mut EcsAlertError: ecs_entity_t;
    static mut FLECS_IDEcsAlertErrorID_: ecs_entity_t;
    static mut EcsAlertCritical: ecs_entity_t;
    static mut FLECS_IDEcsAlertCriticalID_: ecs_entity_t;
    fn ecs_script_vars_init(world: *mut ecs_world_t) -> *mut ecs_script_vars_t;
    fn ecs_script_vars_fini(vars: *mut ecs_script_vars_t);
    fn ecs_script_vars_from_iter(
        it: *const ecs_iter_t,
        vars: *mut ecs_script_vars_t,
        offset: ::core::ffi::c_int,
    );
    fn ecs_script_string_interpolate(
        world: *mut ecs_world_t,
        str: *const ::core::ffi::c_char,
        vars: *const ecs_script_vars_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_doc_set_name(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    );
    fn ecs_doc_set_brief(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        description: *const ::core::ffi::c_char,
    );
    static FLECS_IDEcsPrimitiveID_: ecs_entity_t;
    static FLECS_IDEcsMemberID_: ecs_entity_t;
    static FLECS_IDEcsMemberRangesID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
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
pub struct ecs_system_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub query: ecs_query_desc_t,
    pub phase: ecs_entity_t,
    pub callback: ecs_iter_action_t,
    pub run: ecs_run_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub run_ctx_free: ecs_ctx_free_t,
    pub interval: ::core::ffi::c_float,
    pub rate: int32_t,
    pub tick_source: ecs_entity_t,
    pub multi_threaded: bool,
    pub immediate: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricValue {
    pub value: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricSource {
    pub entity: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsAlertInstance {
    pub message: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsAlertsActive {
    pub info_count: int32_t,
    pub warning_count: int32_t,
    pub error_count: int32_t,
    pub alerts: ecs_map_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_alert_severity_filter_t {
    pub severity: ecs_entity_t,
    pub with: ecs_id_t,
    pub var: *const ::core::ffi::c_char,
    pub _var_index: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_alert_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub query: ecs_query_desc_t,
    pub message: *const ::core::ffi::c_char,
    pub doc_name: *const ::core::ffi::c_char,
    pub brief: *const ::core::ffi::c_char,
    pub severity: ecs_entity_t,
    pub severity_filters: [ecs_alert_severity_filter_t; 4],
    pub retain_period: ::core::ffi::c_float,
    pub member: ecs_entity_t,
    pub id: ecs_id_t,
    pub var: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsAlert {
    pub message: *mut ::core::ffi::c_char,
    pub instances: ecs_map_t,
    pub retain_period: ::core::ffi::c_float,
    pub severity_filters: ecs_vec_t,
    pub id: ecs_id_t,
    pub member: ecs_entity_t,
    pub offset: int32_t,
    pub size: int32_t,
    pub kind: ecs_primitive_kind_t,
    pub ranges: ecs_ref_t,
    pub var_id: int32_t,
}
pub type ecs_primitive_kind_t = ::core::ffi::c_uint;
pub const EcsPrimitiveKindLast: ecs_primitive_kind_t = 18;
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
pub struct EcsPrimitive {
    pub kind: ecs_primitive_kind_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMember {
    pub type_0: ecs_entity_t,
    pub count: int32_t,
    pub unit: ecs_entity_t,
    pub offset: int32_t,
    pub use_offset: bool,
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
pub struct EcsAlertTimeout {
    pub inactive_time: ::core::ffi::c_float,
    pub expire_time: ::core::ffi::c_float,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMemberRanges {
    pub value: ecs_member_value_range_t,
    pub warning: ecs_member_value_range_t,
    pub error: ecs_member_value_range_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_member_value_range_t {
    pub min: ::core::ffi::c_double,
    pub max: ::core::ffi::c_double,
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
pub const EcsIterNoData: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsQueryMatchThis: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut FLECS_IDFlecsAlertsID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsAlertTimeoutID_: ecs_entity_t = 0;
unsafe extern "C" fn EcsAlert_ctor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsAlert = (_ptr as *mut EcsAlert).offset(i as isize)
            as *mut EcsAlert;
        memset(
            ptr as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<EcsAlert>() as ecs_size_t as size_t,
        );
        ecs_map_init(
            &raw mut (*ptr).instances,
            ::core::ptr::null_mut::<ecs_allocator_t>(),
        );
        ecs_vec_init_w_dbg_info(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*ptr).severity_filters,
            ::core::mem::size_of::<ecs_alert_severity_filter_t>() as ecs_size_t,
            0 as int32_t,
            b"vec<ecs_alert_severity_filter_t>\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        i += 1;
    }
}
unsafe extern "C" fn EcsAlert_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsAlert = (_ptr as *mut EcsAlert).offset(i as isize)
            as *mut EcsAlert;
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*ptr).message as *mut ::core::ffi::c_void);
        ecs_map_fini(&raw mut (*ptr).instances);
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*ptr).severity_filters,
            ::core::mem::size_of::<ecs_alert_severity_filter_t>() as ecs_size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn EcsAlert_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsAlert = (_dst_ptr as *mut EcsAlert).offset(i as isize)
            as *mut EcsAlert;
        let mut src: *mut EcsAlert = (_src_ptr as *mut EcsAlert).offset(i as isize)
            as *mut EcsAlert;
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*dst).message as *mut ::core::ffi::c_void);
        (*dst).message = (*src).message;
        (*src).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
        ecs_map_fini(&raw mut (*dst).instances);
        (*dst).instances = (*src).instances;
        (*src).instances = {
            let mut init = ecs_map_t {
                count_bucket_shift: [0; 4],
                buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
                bucket_count: 0,
                allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
                change_count: 0,
                last_iterated: 0,
            };
            init.set_count(0);
            init.set_bucket_shift(0);
            init
        };
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*dst).severity_filters,
            ::core::mem::size_of::<ecs_alert_severity_filter_t>() as ecs_size_t,
        );
        (*dst).severity_filters = (*src).severity_filters;
        (*src).severity_filters = ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        };
        (*dst).retain_period = (*src).retain_period;
        (*dst).id = (*src).id;
        (*dst).member = (*src).member;
        (*dst).offset = (*src).offset;
        (*dst).size = (*src).size;
        (*dst).kind = (*src).kind;
        (*dst).ranges = (*src).ranges;
        (*dst).var_id = (*src).var_id;
        i += 1;
    }
}
unsafe extern "C" fn EcsAlertsActive_ctor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsAlertsActive = (_ptr as *mut EcsAlertsActive)
            .offset(i as isize) as *mut EcsAlertsActive;
        ecs_map_init(&raw mut (*ptr).alerts, ::core::ptr::null_mut::<ecs_allocator_t>());
        (*ptr).info_count = 0 as ::core::ffi::c_int as int32_t;
        (*ptr).warning_count = 0 as ::core::ffi::c_int as int32_t;
        (*ptr).error_count = 0 as ::core::ffi::c_int as int32_t;
        i += 1;
    }
}
unsafe extern "C" fn EcsAlertsActive_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsAlertsActive = (_ptr as *mut EcsAlertsActive)
            .offset(i as isize) as *mut EcsAlertsActive;
        ecs_map_fini(&raw mut (*ptr).alerts);
        i += 1;
    }
}
unsafe extern "C" fn EcsAlertsActive_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsAlertsActive = (_dst_ptr as *mut EcsAlertsActive)
            .offset(i as isize) as *mut EcsAlertsActive;
        let mut src: *mut EcsAlertsActive = (_src_ptr as *mut EcsAlertsActive)
            .offset(i as isize) as *mut EcsAlertsActive;
        ecs_map_fini(&raw mut (*dst).alerts);
        (*dst).alerts = (*src).alerts;
        (*dst).info_count = (*src).info_count;
        (*dst).warning_count = (*src).warning_count;
        (*dst).error_count = (*src).error_count;
        (*src).alerts = {
            let mut init = ecs_map_t {
                count_bucket_shift: [0; 4],
                buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
                bucket_count: 0,
                allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
                change_count: 0,
                last_iterated: 0,
            };
            init.set_count(0);
            init.set_bucket_shift(0);
            init
        };
        i += 1;
    }
}
unsafe extern "C" fn EcsAlertInstance_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsAlertInstance = (_ptr as *mut EcsAlertInstance)
            .offset(i as isize) as *mut EcsAlertInstance;
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*ptr).message as *mut ::core::ffi::c_void);
        i += 1;
    }
}
unsafe extern "C" fn EcsAlertInstance_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsAlertInstance = (_dst_ptr as *mut EcsAlertInstance)
            .offset(i as isize) as *mut EcsAlertInstance;
        let mut src: *mut EcsAlertInstance = (_src_ptr as *mut EcsAlertInstance)
            .offset(i as isize) as *mut EcsAlertInstance;
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*dst).message as *mut ::core::ffi::c_void);
        (*dst).message = (*src).message;
        (*src).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
        i += 1;
    }
}
unsafe extern "C" fn EcsAlertInstance_copy(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *const ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsAlertInstance = (_dst_ptr as *mut EcsAlertInstance)
            .offset(i as isize) as *mut EcsAlertInstance;
        let mut src: *const EcsAlertInstance = (_src_ptr as *const EcsAlertInstance)
            .offset(i as isize) as *const EcsAlertInstance;
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*dst).message as *mut ::core::ffi::c_void);
        (*dst).message = ecs_os_strdup_((*src).message);
        i += 1;
    }
}
unsafe extern "C" fn flecs_alerts_add_alert_to_src(
    mut world: *mut ecs_world_t,
    mut source: ecs_entity_t,
    mut alert: ecs_entity_t,
    mut alert_instance: ecs_entity_t,
) {
    let mut active: *mut EcsAlertsActive = ecs_ensure_id(
        world,
        source,
        FLECS_IDEcsAlertsActiveID_ as ecs_id_t,
        ::core::mem::size_of::<EcsAlertsActive>() as size_t,
    ) as *mut EcsAlertsActive;
    if active.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"active != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            113 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !active.is_null() {} else {
            __assert_fail(
                b"active != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                113 as ::core::ffi::c_uint,
                b"void flecs_alerts_add_alert_to_src(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut severity: ecs_entity_t = ecs_get_target(
        world,
        alert,
        FLECS_IDEcsAlertID_,
        0 as int32_t,
    );
    if severity == EcsAlertInfo {
        (*active).info_count += 1;
    } else if severity == EcsAlertWarning {
        (*active).warning_count += 1;
    } else if severity == EcsAlertError {
        (*active).error_count += 1;
    }
    let mut ptr: *mut ecs_entity_t = ecs_map_ensure(
        &raw mut (*active).alerts,
        alert as ecs_map_key_t,
    ) as *mut ecs_entity_t;
    if ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            125 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !ptr.is_null() {} else {
            __assert_fail(
                b"ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                125 as ::core::ffi::c_uint,
                b"void flecs_alerts_add_alert_to_src(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *ptr.offset(0 as ::core::ffi::c_int as isize) = alert_instance;
    ecs_modified_id(world, source, FLECS_IDEcsAlertsActiveID_ as ecs_id_t);
}
unsafe extern "C" fn flecs_alerts_remove_alert_from_src(
    mut world: *mut ecs_world_t,
    mut source: ecs_entity_t,
    mut alert: ecs_entity_t,
) {
    let mut active: *mut EcsAlertsActive = ecs_ensure_id(
        world,
        source,
        FLECS_IDEcsAlertsActiveID_ as ecs_id_t,
        ::core::mem::size_of::<EcsAlertsActive>() as size_t,
    ) as *mut EcsAlertsActive;
    if active.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"active != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            137 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !active.is_null() {} else {
            __assert_fail(
                b"active != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                137 as ::core::ffi::c_uint,
                b"void flecs_alerts_remove_alert_from_src(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_map_remove(&raw mut (*active).alerts, alert as ecs_map_key_t);
    let mut severity: ecs_entity_t = ecs_get_target(
        world,
        alert,
        FLECS_IDEcsAlertID_,
        0 as int32_t,
    );
    if severity == EcsAlertInfo {
        (*active).info_count -= 1;
    } else if severity == EcsAlertWarning {
        (*active).warning_count -= 1;
    } else if severity == EcsAlertError {
        (*active).error_count -= 1;
    }
    if if !(&raw mut (*active).alerts).is_null() {
        (*active).alerts.count() as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        ecs_remove_id(world, source, FLECS_IDEcsAlertsActiveID_ as ecs_id_t);
    } else {
        ecs_modified_id(world, source, FLECS_IDEcsAlertsActiveID_ as ecs_id_t);
    };
}
unsafe extern "C" fn flecs_alert_get_severity(
    mut world: *mut ecs_world_t,
    mut it: *mut ecs_iter_t,
    mut alert: *mut EcsAlert,
) -> ecs_entity_t {
    let mut i: int32_t = 0;
    let mut filter_count: int32_t = ecs_vec_count(&raw mut (*alert).severity_filters);
    let mut filters: *mut ecs_alert_severity_filter_t = ecs_vec_first(
        &raw mut (*alert).severity_filters,
    ) as *mut ecs_alert_severity_filter_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < filter_count {
        let mut filter: *mut ecs_alert_severity_filter_t = filters.offset(i as isize)
            as *mut ecs_alert_severity_filter_t;
        if (*filter).var.is_null() {
            if ecs_table_has_id(world, (*it).table, (*filters.offset(i as isize)).with) {
                return (*filters.offset(i as isize)).severity;
            }
        } else {
            let mut src: ecs_entity_t = ecs_iter_get_var(it, (*filter)._var_index);
            if src != 0 && src != EcsWildcard {
                if ecs_has_id(world, src, (*filters.offset(i as isize)).with) {
                    return (*filters.offset(i as isize)).severity;
                }
            }
        }
        i += 1;
    }
    return 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_alert_out_of_range_kind(
    mut alert: *mut EcsAlert,
    mut ranges: *const EcsMemberRanges,
    mut value_ptr: *const ::core::ffi::c_void,
) -> ecs_entity_t {
    let mut value: ::core::ffi::c_double = 0 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    match (*alert).kind as ::core::ffi::c_uint {
        4 => {
            value = *(value_ptr as *const uint8_t) as ::core::ffi::c_double;
        }
        5 => {
            value = *(value_ptr as *const uint16_t) as ::core::ffi::c_double;
        }
        6 => {
            value = *(value_ptr as *const uint32_t) as ::core::ffi::c_double;
        }
        7 => {
            value = *(value_ptr as *const uint64_t) as ::core::ffi::c_double;
        }
        8 => {
            value = *(value_ptr as *const int8_t) as ::core::ffi::c_double;
        }
        9 => {
            value = *(value_ptr as *const int16_t) as ::core::ffi::c_double;
        }
        10 => {
            value = *(value_ptr as *const int32_t) as ::core::ffi::c_double;
        }
        11 => {
            value = *(value_ptr as *const int64_t) as ::core::ffi::c_double;
        }
        12 => {
            value = *(value_ptr as *const ::core::ffi::c_float) as ::core::ffi::c_double;
        }
        13 => {
            value = *(value_ptr as *const ::core::ffi::c_double);
        }
        1 | 2 | 3 | 14 | 15 | 16 | 17 | 18 | _ => return 0 as ecs_entity_t,
    }
    let mut has_error: bool = !(memcmp(
        &raw const (*ranges).error.min as *const ::core::ffi::c_void,
        &raw const (*ranges).error.max as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>(),
    ) == 0 as ::core::ffi::c_int);
    let mut has_warning: bool = !(memcmp(
        &raw const (*ranges).warning.min as *const ::core::ffi::c_void,
        &raw const (*ranges).warning.max as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>(),
    ) == 0 as ::core::ffi::c_int);
    if has_error as ::core::ffi::c_int != 0
        && (value < (*ranges).error.min || value > (*ranges).error.max)
    {
        return EcsAlertError
    } else if has_warning as ::core::ffi::c_int != 0
        && (value < (*ranges).warning.min || value > (*ranges).warning.max)
    {
        return EcsAlertWarning
    } else {
        return 0 as ecs_entity_t
    };
}
unsafe extern "C" fn MonitorAlerts(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut alert: *mut EcsAlert = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsAlert>() as size_t,
        0 as int8_t,
    ) as *mut EcsAlert;
    let mut poly: *mut EcsPoly = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsPoly>() as size_t,
        1 as int8_t,
    ) as *mut EcsPoly;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut a: ecs_entity_t = *(*it).entities.offset(i as isize);
        let mut default_severity: ecs_entity_t = ecs_get_target(
            world,
            a,
            FLECS_IDEcsAlertID_,
            0 as int32_t,
        );
        let mut q: *mut ecs_query_t = (*poly.offset(i as isize)).poly
            as *mut ecs_query_t;
        if !q.is_null() {
            if q.is_null() {
                ecs_assert_log_(
                    2 as int32_t,
                    b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    242 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !q.is_null() {} else {
                    __assert_fail(
                        b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        242 as ::core::ffi::c_uint,
                        b"void MonitorAlerts(ecs_iter_t *)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut hdr: *const ecs_header_t = q as *const ecs_header_t;
            let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
            if !((*hdr).type_0 == 0x65637375 as int32_t) {
                ecs_assert_log_(
                    2 as int32_t,
                    b"hdr->type == ecs_query_t_magic\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    242 as int32_t,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    type_name,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if (*hdr).type_0 == 0x65637375 as int32_t {} else {
                    __assert_fail(
                        b"hdr->type == (0x65637375)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        242 as ::core::ffi::c_uint,
                        b"void MonitorAlerts(ecs_iter_t *)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut member_id: ecs_id_t = (*alert.offset(i as isize)).id;
            let mut ranges: *const EcsMemberRanges = ::core::ptr::null::<
                EcsMemberRanges,
            >();
            if member_id != 0 {
                ranges = ecs_ref_get_id(
                    (*it).world,
                    &raw mut (*alert.offset(i as isize)).ranges,
                    FLECS_IDEcsMemberRangesID_ as ecs_id_t,
                ) as *mut EcsMemberRanges;
            }
            let mut rit: ecs_iter_t = ecs_query_iter(world, q);
            rit.flags = (rit.flags as ::core::ffi::c_uint | EcsIterNoData)
                as ecs_flags32_t;
            while ecs_query_next(&raw mut rit) {
                let mut severity: ecs_entity_t = flecs_alert_get_severity(
                    (*it).world,
                    &raw mut rit,
                    alert.offset(i as isize) as *mut EcsAlert,
                );
                if severity == 0 {
                    severity = default_severity;
                }
                let mut member_data: *const ::core::ffi::c_void = ::core::ptr::null::<
                    ::core::ffi::c_void,
                >();
                let mut member_src: ecs_entity_t = 0 as ecs_entity_t;
                if !ranges.is_null() {
                    if (*alert.offset(i as isize)).var_id != 0 {
                        member_src = ecs_iter_get_var(
                            &raw mut rit,
                            (*alert.offset(i as isize)).var_id,
                        );
                        if member_src == 0 || member_src == EcsWildcard {
                            continue;
                        }
                    }
                    if member_src == 0 {
                        member_data = ecs_table_get_id(
                            world,
                            rit.table,
                            member_id,
                            rit.offset,
                        );
                    } else {
                        member_data = ecs_get_id(world, member_src, member_id);
                    }
                    if member_data.is_null() {
                        continue;
                    }
                    member_data = (member_data as uintptr_t)
                        .wrapping_add((*alert.offset(i as isize)).offset as uintptr_t)
                        as *mut ::core::ffi::c_void;
                }
                let mut j: int32_t = 0;
                let mut alert_src_count: int32_t = rit.count;
                let mut current_block_55: u64;
                j = 0 as ::core::ffi::c_int as int32_t;
                while j < alert_src_count {
                    let mut src_severity: ecs_entity_t = severity;
                    let mut e: ecs_entity_t = *rit.entities.offset(j as isize);
                    if !member_data.is_null() {
                        let mut range_severity: ecs_entity_t = flecs_alert_out_of_range_kind(
                            alert.offset(i as isize) as *mut EcsAlert,
                            ranges,
                            member_data,
                        );
                        if member_src == 0 {
                            member_data = (member_data as uintptr_t)
                                .wrapping_add((*alert.offset(i as isize)).size as uintptr_t)
                                as *mut ::core::ffi::c_void;
                        }
                        if range_severity == 0 {
                            current_block_55 = 1836292691772056875;
                        } else {
                            if range_severity < src_severity {
                                src_severity = range_severity;
                            }
                            current_block_55 = 2122094917359643297;
                        }
                    } else {
                        current_block_55 = 2122094917359643297;
                    }
                    match current_block_55 {
                        2122094917359643297 => {
                            let mut aptr: *mut ecs_entity_t = ecs_map_ensure(
                                &raw mut (*alert.offset(i as isize)).instances,
                                e as ecs_map_key_t,
                            ) as *mut ecs_entity_t;
                            if aptr.is_null() {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"aptr != NULL\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    306 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_1: {
                                if !aptr.is_null() {} else {
                                    __assert_fail(
                                        b"aptr != ((void*)0)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        306 as ::core::ffi::c_uint,
                                        b"void MonitorAlerts(ecs_iter_t *)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            if *aptr.offset(0 as ::core::ffi::c_int as isize) == 0 {
                                let mut ai: ecs_entity_t = ecs_new_w_id(
                                    world,
                                    ECS_PAIR
                                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                                            .wrapping_add(a as uint32_t as ecs_id_t),
                                );
                                let mut fresh10: EcsAlertInstance = EcsAlertInstance {
                                    message: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                };
                                ecs_set_id(
                                    world,
                                    ai,
                                    FLECS_IDEcsAlertInstanceID_ as ecs_id_t,
                                    ::core::mem::size_of::<EcsAlertInstance>() as size_t,
                                    &raw mut fresh10 as *const ::core::ffi::c_void,
                                );
                                let mut fresh11: EcsMetricSource = EcsMetricSource {
                                    entity: e,
                                };
                                ecs_set_id(
                                    world,
                                    ai,
                                    FLECS_IDEcsMetricSourceID_ as ecs_id_t,
                                    ::core::mem::size_of::<EcsMetricSource>() as size_t,
                                    &raw mut fresh11 as *const ::core::ffi::c_void,
                                );
                                let mut fresh12: EcsMetricValue = EcsMetricValue {
                                    value: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                                };
                                ecs_set_id(
                                    world,
                                    ai,
                                    FLECS_IDEcsMetricValueID_ as ecs_id_t,
                                    ::core::mem::size_of::<EcsMetricValue>() as size_t,
                                    &raw mut fresh12 as *const ::core::ffi::c_void,
                                );
                                ecs_add_id(
                                    world,
                                    ai,
                                    ECS_PAIR
                                        | (FLECS_IDEcsAlertID_ << 32 as ::core::ffi::c_int)
                                            .wrapping_add(src_severity as uint32_t as ecs_id_t),
                                );
                                let mut fresh13: uint64_t = 0 as ::core::ffi::c_int
                                    as uint64_t;
                                if !(memcmp(
                                    &raw mut (*alert.offset(i as isize)).retain_period
                                        as *const ::core::ffi::c_void,
                                    &raw mut fresh13 as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_float>(),
                                ) == 0 as ::core::ffi::c_int)
                                {
                                    let mut fresh14: EcsAlertTimeout = EcsAlertTimeout {
                                        inactive_time: 0 as ::core::ffi::c_int
                                            as ::core::ffi::c_float,
                                        expire_time: (*alert.offset(i as isize)).retain_period,
                                    };
                                    ecs_set_id(
                                        world,
                                        ai,
                                        FLECS_IDEcsAlertTimeoutID_ as ecs_id_t,
                                        ::core::mem::size_of::<EcsAlertTimeout>() as size_t,
                                        &raw mut fresh14 as *const ::core::ffi::c_void,
                                    );
                                }
                                flecs_alerts_add_alert_to_src((*it).world, e, a, ai);
                                *aptr.offset(0 as ::core::ffi::c_int as isize) = ai;
                            } else if ecs_vec_count(
                                &raw mut (*alert.offset(i as isize)).severity_filters,
                            ) != 0 || !member_data.is_null()
                            {
                                let mut cur_severity: ecs_entity_t = ecs_get_target(
                                    world,
                                    *aptr.offset(0 as ::core::ffi::c_int as isize),
                                    FLECS_IDEcsAlertID_,
                                    0 as int32_t,
                                );
                                if cur_severity != src_severity {
                                    ecs_add_id(
                                        world,
                                        *aptr.offset(0 as ::core::ffi::c_int as isize),
                                        ECS_PAIR
                                            | (FLECS_IDEcsAlertID_ << 32 as ::core::ffi::c_int)
                                                .wrapping_add(src_severity as uint32_t as ecs_id_t),
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn MonitorAlertInstances(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut alert_instance: *mut EcsAlertInstance = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsAlertInstance>() as size_t,
        0 as int8_t,
    ) as *mut EcsAlertInstance;
    let mut source: *mut EcsMetricSource = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricSource>() as size_t,
        1 as int8_t,
    ) as *mut EcsMetricSource;
    let mut value: *mut EcsMetricValue = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricValue>() as size_t,
        2 as int8_t,
    ) as *mut EcsMetricValue;
    let mut timeout: *mut EcsAlertTimeout = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsAlertTimeout>() as size_t,
        3 as int8_t,
    ) as *mut EcsAlertTimeout;
    let mut childof_pair: ecs_id_t = 0;
    if ecs_search(
        (*it).world,
        (*it).table,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        &raw mut childof_pair,
    ) == -(1 as int32_t)
    {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            349 as int32_t,
            b"alert instances must be a child of an alert\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut parent: ecs_entity_t = ecs_get_alive(
        world,
        childof_pair as uint32_t as ecs_entity_t,
    );
    if !(parent != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"parent != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            354 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if parent != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"parent != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                354 as ::core::ffi::c_uint,
                b"void MonitorAlertInstances(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_has_id(world, parent, FLECS_IDEcsAlertID_ as ecs_id_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"ecs_has(world, parent, EcsAlert)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            356 as int32_t,
            b"alert entity does not have Alert component\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_has_id(world, parent, FLECS_IDEcsAlertID_ as ecs_id_t) {} else {
            __assert_fail(
                b"ecs_has_id(world, parent, FLECS_IDEcsAlertID_)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                356 as ::core::ffi::c_uint,
                b"void MonitorAlertInstances(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut alert: *mut EcsAlert = ecs_ensure_id(
        world,
        parent,
        FLECS_IDEcsAlertID_ as ecs_id_t,
        ::core::mem::size_of::<EcsAlert>() as size_t,
    ) as *mut EcsAlert;
    let mut poly: *const EcsPoly = ecs_get_id(
        world,
        parent,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsQuery as uint32_t as ecs_id_t),
    ) as *const EcsPoly;
    if poly.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"poly != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            361 as int32_t,
            b"alert entity does not have (Poly, Query) component\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !poly.is_null() {} else {
            __assert_fail(
                b"poly != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                361 as ::core::ffi::c_uint,
                b"void MonitorAlertInstances(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut query: *mut ecs_query_t = (*poly).poly as *mut ecs_query_t;
    if query.is_null() {
        return;
    }
    if query.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            368 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !query.is_null() {} else {
            __assert_fail(
                b"query != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                368 as ::core::ffi::c_uint,
                b"void MonitorAlertInstances(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = query as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637375 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_query_t_magic\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            368 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*hdr).type_0 == 0x65637375 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637375)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                368 as ::core::ffi::c_uint,
                b"void MonitorAlertInstances(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut member_id: ecs_id_t = (*alert).id;
    let mut ranges: *const EcsMemberRanges = ::core::ptr::null::<EcsMemberRanges>();
    if member_id != 0 {
        ranges = ecs_ref_get_id(
            (*it).world,
            &raw mut (*alert).ranges,
            FLECS_IDEcsMemberRangesID_ as ecs_id_t,
        ) as *mut EcsMemberRanges;
    }
    let mut vars: *mut ecs_script_vars_t = ecs_script_vars_init((*it).stage);
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    let mut current_block_83: u64;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut ai: ecs_entity_t = *(*it).entities.offset(i as isize);
        let mut e: ecs_entity_t = (*source.offset(i as isize)).entity;
        if !ecs_is_alive(world, e) {
            ecs_delete(world, ai);
        } else {
            let mut rit: ecs_iter_t = ecs_query_iter(world, query);
            rit.flags = (rit.flags as ::core::ffi::c_uint | EcsIterNoData)
                as ecs_flags32_t;
            ecs_iter_set_var(&raw mut rit, 0 as int32_t, e);
            if ecs_query_next(&raw mut rit) {
                let mut match_0: bool = true_0 != 0;
                if !ranges.is_null() {
                    let mut member_src: ecs_entity_t = e;
                    if (*alert).var_id != 0 {
                        member_src = ecs_iter_get_var(&raw mut rit, (*alert).var_id);
                    }
                    let mut member_data: *const ::core::ffi::c_void = ecs_get_id(
                        world,
                        member_src,
                        member_id,
                    );
                    if member_data.is_null() {
                        match_0 = false_0 != 0;
                    } else {
                        member_data = (member_data as uintptr_t)
                            .wrapping_add((*alert).offset as uintptr_t)
                            as *mut ::core::ffi::c_void;
                        if flecs_alert_out_of_range_kind(alert, ranges, member_data)
                            == 0 as ecs_entity_t
                        {
                            match_0 = false_0 != 0;
                        }
                    }
                }
                if match_0 {
                    (*value.offset(i as isize)).value
                        += (*it).delta_system_time as ::core::ffi::c_double;
                    let mut generate_message: bool = !(*alert).message.is_null();
                    if generate_message {
                        if !(*alert_instance.offset(i as isize)).message.is_null() {
                            generate_message = ecs_iter_get_var_count(&raw mut rit)
                                > 1 as int32_t;
                        }
                    }
                    if generate_message {
                        if !(*alert_instance.offset(i as isize)).message.is_null() {
                            ecs_os_api
                                .free_
                                .expect(
                                    "non-null function pointer",
                                )(
                                (*alert_instance.offset(i as isize)).message
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        ecs_script_vars_from_iter(
                            &raw mut rit,
                            vars,
                            0 as ::core::ffi::c_int,
                        );
                        let ref mut fresh7 = (*alert_instance.offset(i as isize))
                            .message;
                        *fresh7 = ecs_script_string_interpolate(
                            world,
                            (*alert).message,
                            vars,
                        );
                    }
                    if !timeout.is_null() {
                        let mut fresh8: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                        if !(memcmp(
                            &raw mut (*timeout.offset(i as isize)).inactive_time
                                as *const ::core::ffi::c_void,
                            &raw mut fresh8 as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_float>(),
                        ) == 0 as ::core::ffi::c_int)
                        {
                            flecs_alerts_add_alert_to_src(world, e, parent, ai);
                            ecs_remove_id(world, ai, EcsDisabled as ecs_id_t);
                        }
                        (*timeout.offset(i as isize)).inactive_time = 0
                            as ::core::ffi::c_int as ::core::ffi::c_float;
                    }
                    ecs_iter_fini(&raw mut rit);
                    current_block_83 = 14434620278749266018;
                } else {
                    ecs_iter_fini(&raw mut rit);
                    current_block_83 = 15462640364611497761;
                }
            } else {
                current_block_83 = 15462640364611497761;
            }
            match current_block_83 {
                14434620278749266018 => {}
                _ => {
                    if !timeout.is_null() {
                        let mut fresh9: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
                        if memcmp(
                            &raw mut (*timeout.offset(i as isize)).inactive_time
                                as *const ::core::ffi::c_void,
                            &raw mut fresh9 as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_float>(),
                        ) == 0 as ::core::ffi::c_int
                        {
                            flecs_alerts_remove_alert_from_src(world, e, parent);
                            ecs_add_id(world, ai, EcsDisabled as ecs_id_t);
                        }
                        let mut t: ::core::ffi::c_float = (*timeout.offset(i as isize))
                            .inactive_time;
                        (*timeout.offset(i as isize)).inactive_time
                            += (*it).delta_system_time;
                        if t < (*timeout.offset(i as isize)).expire_time {
                            current_block_83 = 14434620278749266018;
                        } else {
                            current_block_83 = 15514718523126015390;
                        }
                    } else {
                        current_block_83 = 15514718523126015390;
                    }
                    match current_block_83 {
                        14434620278749266018 => {}
                        _ => {
                            flecs_alerts_remove_alert_from_src(world, e, parent);
                            ecs_map_remove(
                                &raw mut (*alert).instances,
                                e as ecs_map_key_t,
                            );
                            ecs_delete(world, ai);
                        }
                    }
                }
            }
        }
        i += 1;
    }
    ecs_script_vars_fini(vars);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_alert_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_alert_desc_t,
) -> ecs_entity_t {
    let mut severity: ecs_entity_t = 0;
    let mut current_block: u64;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            490 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                490 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_alert_init(ecs_world_t *, const ecs_alert_desc_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            490 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                490 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_alert_init(ecs_world_t *, const ecs_alert_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            491 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                491 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_alert_init(ecs_world_t *, const ecs_alert_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc)._canary == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            493 as int32_t,
            b"ecs_alert_desc_t was not initialized to zero\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*desc)._canary == 0 as int32_t {} else {
            __assert_fail(
                b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                493 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_alert_init(ecs_world_t *, const ecs_alert_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc).query.entity == 0 || (*desc).entity == (*desc).query.entity) {
        ecs_assert_log_(
            2 as int32_t,
            b"!desc->query.entity || desc->entity == desc->query.entity\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            495 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*desc).query.entity == 0 || (*desc).entity == (*desc).query.entity {} else {
            __assert_fail(
                b"!desc->query.entity || desc->entity == desc->query.entity\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                495 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_alert_init(ecs_world_t *, const ecs_alert_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_entity_t = (*desc).entity;
    if result == 0 {
        result = ecs_new(world);
    }
    let mut private_desc: ecs_query_desc_t = (*desc).query;
    private_desc.entity = result;
    let mut q: *mut ecs_query_t = ecs_query_init(world, &raw mut private_desc);
    if q.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            507 as int32_t,
            b"failed to create alert query\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ecs_entity_t;
    }
    if (*q).flags & EcsQueryMatchThis as ecs_flags32_t == 0 {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            512 as int32_t,
            b"alert query must have at least one '$this' term\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_query_fini(q);
        return 0 as ecs_entity_t;
    }
    let mut alert: *mut EcsAlert = ecs_ensure_id(
        world,
        result,
        FLECS_IDEcsAlertID_ as ecs_id_t,
        ::core::mem::size_of::<EcsAlert>() as size_t,
    ) as *mut EcsAlert;
    if alert.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"alert != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            519 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !alert.is_null() {} else {
            __assert_fail(
                b"alert != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                519 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_alert_init(ecs_world_t *, const ecs_alert_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*alert).message = ecs_os_strdup_((*desc).message);
    (*alert).retain_period = (*desc).retain_period;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(i < 4 as int32_t) {
            current_block = 17747245473264231573;
            break;
        }
        if (*desc).severity_filters[i as usize].with != 0 {
            if (*desc).severity_filters[i as usize].severity == 0 {
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    528 as int32_t,
                    b"severity filter must have severity\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                current_block = 9154127429590304175;
                break;
            } else {
                let mut sf: *mut ecs_alert_severity_filter_t = ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    &raw mut (*alert).severity_filters,
                    ::core::mem::size_of::<ecs_alert_severity_filter_t>() as ecs_size_t,
                ) as *mut ecs_alert_severity_filter_t;
                *sf = (*desc).severity_filters[i as usize];
                if !(*sf).var.is_null() {
                    (*sf)._var_index = ecs_query_find_var(q, (*sf).var);
                    if (*sf)._var_index == -(1 as int32_t) {
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            539 as int32_t,
                            b"unresolved variable '%s' in alert severity filter\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*sf).var,
                        );
                        current_block = 9154127429590304175;
                        break;
                    }
                }
            }
        }
        i += 1;
    }
    match current_block {
        17747245473264231573 => {
            if (*desc).member != 0 {
                (*alert).member = (*desc).member;
                if (*desc).id == 0 {
                    (*alert).id = ecs_get_parent(world, (*desc).member) as ecs_id_t;
                    if (*alert).id == 0 {
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            552 as int32_t,
                            b"ecs_alert_desc_t::member is not a member\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 9154127429590304175;
                    } else {
                        if !((*alert).id != 0 as ecs_id_t) {
                            ecs_assert_log_(
                                2 as int32_t,
                                b"alert->id != 0\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                556 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_5: {
                            if (*alert).id != 0 as ecs_id_t {} else {
                                __assert_fail(
                                    b"alert->id != 0\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    556 as ::core::ffi::c_uint,
                                    b"ecs_entity_t ecs_alert_init(ecs_world_t *, const ecs_alert_desc_t *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        current_block = 981995395831942902;
                    }
                } else {
                    (*alert).id = (*desc).id;
                    current_block = 981995395831942902;
                }
                match current_block {
                    9154127429590304175 => {}
                    _ => {
                        let mut cr: *mut ecs_component_record_t = flecs_components_ensure(
                            world,
                            (*alert).id,
                        );
                        if cr.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                562 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_6: {
                            if !cr.is_null() {} else {
                                __assert_fail(
                                    b"cr != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    562 as ::core::ffi::c_uint,
                                    b"ecs_entity_t ecs_alert_init(ecs_world_t *, const ecs_alert_desc_t *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        if (*cr).type_info.is_null() {
                            ecs_log_(
                                -(3 as int32_t),
                                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                564 as int32_t,
                                b"ecs_alert_desc_t::id must be a component\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            current_block = 9154127429590304175;
                        } else {
                            let mut type_0: ecs_entity_t = (*(*cr).type_info).component;
                            if type_0 != ecs_get_parent(world, (*desc).member) {
                                let mut type_name_0: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                                    world,
                                    0 as ecs_entity_t,
                                    type_0,
                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_log_(
                                    -(3 as int32_t),
                                    b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    572 as int32_t,
                                    b"member '%s' is not a member of '%s'\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    ecs_get_name(world, (*desc).member),
                                    type_name_0,
                                );
                                ecs_os_api
                                    .free_
                                    .expect(
                                        "non-null function pointer",
                                    )(type_name_0 as *mut ::core::ffi::c_void);
                                current_block = 9154127429590304175;
                            } else {
                                let mut member: *const EcsMember = ecs_get_id(
                                    world,
                                    (*alert).member,
                                    FLECS_IDEcsMemberID_ as ecs_id_t,
                                ) as *const EcsMember;
                                if member.is_null() {
                                    ecs_log_(
                                        -(3 as int32_t),
                                        b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        579 as int32_t,
                                        b"ecs_alert_desc_t::member is not a member\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    current_block = 9154127429590304175;
                                } else if (*member).type_0 == 0 {
                                    ecs_log_(
                                        -(3 as int32_t),
                                        b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        584 as int32_t,
                                        b"ecs_alert_desc_t::member must have a type\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    current_block = 9154127429590304175;
                                } else {
                                    let mut pr: *const EcsPrimitive = ecs_get_id(
                                        world,
                                        (*member).type_0,
                                        FLECS_IDEcsPrimitiveID_ as ecs_id_t,
                                    ) as *const EcsPrimitive;
                                    if pr.is_null() {
                                        ecs_log_(
                                            -(3 as int32_t),
                                            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            590 as int32_t,
                                            b"ecs_alert_desc_t::member must be of a primitive type\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        current_block = 9154127429590304175;
                                    } else if !ecs_has_id(
                                        world,
                                        (*desc).member,
                                        FLECS_IDEcsMemberRangesID_ as ecs_id_t,
                                    ) {
                                        ecs_log_(
                                            -(3 as int32_t),
                                            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            595 as int32_t,
                                            b"ecs_alert_desc_t::member must have warning/error ranges\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        current_block = 9154127429590304175;
                                    } else {
                                        let mut var_id: int32_t = 0 as int32_t;
                                        if !(*desc).var.is_null() {
                                            var_id = ecs_query_find_var(q, (*desc).var);
                                            if var_id == -(1 as int32_t) {
                                                ecs_log_(
                                                    -(3 as int32_t),
                                                    b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    603 as int32_t,
                                                    b"unresolved variable '%s' in alert member\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (*desc).var,
                                                );
                                                current_block = 9154127429590304175;
                                            } else {
                                                current_block = 1209030638129645089;
                                            }
                                        } else {
                                            current_block = 1209030638129645089;
                                        }
                                        match current_block {
                                            9154127429590304175 => {}
                                            _ => {
                                                (*alert).offset = (*member).offset;
                                                (*alert).size = (*(*cr).type_info).size as int32_t;
                                                (*alert).kind = (*pr).kind;
                                                (*alert).ranges = ecs_ref_init_id(
                                                    world,
                                                    (*desc).member,
                                                    FLECS_IDEcsMemberRangesID_ as ecs_id_t,
                                                );
                                                (*alert).var_id = var_id;
                                                current_block = 10369920510435091891;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                current_block = 10369920510435091891;
            }
            match current_block {
                9154127429590304175 => {}
                _ => {
                    ecs_modified_id(world, result, FLECS_IDEcsAlertID_ as ecs_id_t);
                    ecs_add_id(world, result, FLECS_IDEcsMetricID_ as ecs_id_t);
                    ecs_add_id(
                        world,
                        result,
                        ECS_PAIR
                            | (EcsMetric << 32 as ::core::ffi::c_int)
                                .wrapping_add(EcsCounter as uint32_t as ecs_id_t),
                    );
                    severity = (*desc).severity;
                    if severity == 0 {
                        severity = EcsAlertError;
                    }
                    ecs_add_id(
                        world,
                        result,
                        ECS_PAIR
                            | (FLECS_IDEcsAlertID_ << 32 as ::core::ffi::c_int)
                                .wrapping_add(severity as uint32_t as ecs_id_t),
                    );
                    if !(*desc).doc_name.is_null() {
                        ecs_doc_set_name(world, result, (*desc).doc_name);
                    }
                    if !(*desc).brief.is_null() {
                        ecs_doc_set_brief(world, result, (*desc).brief);
                    }
                    return result;
                }
            }
        }
        _ => {}
    }
    if result != 0 {
        ecs_delete(world, result);
    }
    return 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_alert_count(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut alert: ecs_entity_t,
) -> int32_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            660 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                660 as ::core::ffi::c_uint,
                b"int32_t ecs_get_alert_count(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            660 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                660 as ::core::ffi::c_uint,
                b"int32_t ecs_get_alert_count(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            661 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if entity != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                661 as ::core::ffi::c_uint,
                b"int32_t ecs_get_alert_count(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(alert == 0
        || ecs_has_id(world, alert, FLECS_IDEcsAlertID_ as ecs_id_t)
            as ::core::ffi::c_int != 0)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!alert || ecs_has(world, alert, EcsAlert)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            663 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if alert == 0
            || ecs_has_id(world, alert, FLECS_IDEcsAlertID_ as ecs_id_t)
                as ::core::ffi::c_int != 0
        {} else {
            __assert_fail(
                b"!alert || ecs_has_id(world, alert, FLECS_IDEcsAlertID_)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                663 as ::core::ffi::c_uint,
                b"int32_t ecs_get_alert_count(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut active: *const EcsAlertsActive = ecs_get_id(
        world,
        entity,
        FLECS_IDEcsAlertsActiveID_ as ecs_id_t,
    ) as *const EcsAlertsActive;
    if active.is_null() {
        return 0 as int32_t;
    }
    if alert != 0 {
        return (ecs_map_get(&raw const (*active).alerts, alert as ecs_map_key_t)
            != NULL as *mut ecs_map_val_t) as ::core::ffi::c_int;
    }
    return if !(&raw const (*active).alerts).is_null() {
        (*active).alerts.count() as int32_t
    } else {
        0 as int32_t
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_alert(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut alert: ecs_entity_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            684 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                684 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_alert(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            684 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                684 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_alert(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            685 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if entity != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                685 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_alert(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(alert != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"alert != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            686 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if alert != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"alert != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                686 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_alert(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut active: *const EcsAlertsActive = ecs_get_id(
        world,
        entity,
        FLECS_IDEcsAlertsActiveID_ as ecs_id_t,
    ) as *const EcsAlertsActive;
    if active.is_null() {
        return 0 as ecs_entity_t;
    }
    let mut ptr: *mut ecs_entity_t = ecs_map_get(
        &raw const (*active).alerts,
        alert as ecs_map_key_t,
    ) as *mut ecs_entity_t;
    if !ptr.is_null() {
        return *ptr.offset(0 as ::core::ffi::c_int as isize);
    }
    return 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn FlecsAlertsImport(mut world: *mut ecs_world_t) {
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
    desc.entity = FLECS_IDFlecsAlertsID_;
    FLECS_IDFlecsAlertsID_ = ecs_module_init(
        world,
        b"FlecsAlerts\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut desc,
    );
    ecs_set_scope(world, FLECS_IDFlecsAlertsID_);
    ecs_import_c(
        world,
        Some(FlecsPipelineImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsPipeline\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_import_c(
        world,
        Some(FlecsTimerImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsTimer\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_import_c(
        world,
        Some(FlecsMetricsImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsMetrics\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_set_name_prefix(world, b"Ecs\0" as *const u8 as *const ::core::ffi::c_char);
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
    edesc.id = FLECS_IDEcsAlertID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsAlert\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsAlert\0" as *const u8 as *const ::core::ffi::c_char;
    desc_0.entity = ecs_entity_init(world, &raw mut edesc);
    desc_0.type_0.size = ::core::mem::size_of::<EcsAlert>() as ecs_size_t;
    desc_0.type_0.alignment = ::core::mem::align_of::<EcsAlert>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsAlertID_ = ecs_component_init(world, &raw mut desc_0);
    if !(FLECS_IDEcsAlertID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsAlert) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            710 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsAlert\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if FLECS_IDEcsAlertID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsAlertID_ != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                710 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_remove_id(
        world,
        FLECS_IDEcsAlertID_,
        ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsSymbol as uint32_t as ecs_id_t),
    );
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
    edesc_0.id = FLECS_IDEcsAlertsActiveID_;
    edesc_0.use_low_id = true_0 != 0;
    edesc_0.name = b"EcsAlertsActive\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_0.symbol = b"EcsAlertsActive\0" as *const u8 as *const ::core::ffi::c_char;
    desc_1.entity = ecs_entity_init(world, &raw mut edesc_0);
    desc_1.type_0.size = ::core::mem::size_of::<EcsAlertsActive>() as ecs_size_t;
    desc_1.type_0.alignment = ::core::mem::align_of::<EcsAlertsActive>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsAlertsActiveID_ = ecs_component_init(world, &raw mut desc_1);
    if !(FLECS_IDEcsAlertsActiveID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsAlertsActive) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            712 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsAlertsActive\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if FLECS_IDEcsAlertsActiveID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsAlertsActiveID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                712 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_set_name_prefix(world, b"EcsAlert\0" as *const u8 as *const ::core::ffi::c_char);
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
    edesc_1.id = FLECS_IDEcsAlertInstanceID_;
    edesc_1.use_low_id = true_0 != 0;
    edesc_1.name = b"EcsAlertInstance\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_1.symbol = b"EcsAlertInstance\0" as *const u8 as *const ::core::ffi::c_char;
    desc_2.entity = ecs_entity_init(world, &raw mut edesc_1);
    desc_2.type_0.size = ::core::mem::size_of::<EcsAlertInstance>() as ecs_size_t;
    desc_2.type_0.alignment = ::core::mem::align_of::<EcsAlertInstance>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsAlertInstanceID_ = ecs_component_init(world, &raw mut desc_2);
    if !(FLECS_IDEcsAlertInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsAlertInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            715 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsAlertInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if FLECS_IDEcsAlertInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsAlertInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                715 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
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
    edesc_2.id = FLECS_IDEcsAlertTimeoutID_;
    edesc_2.use_low_id = true_0 != 0;
    edesc_2.name = b"EcsAlertTimeout\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_2.symbol = b"EcsAlertTimeout\0" as *const u8 as *const ::core::ffi::c_char;
    desc_3.entity = ecs_entity_init(world, &raw mut edesc_2);
    desc_3.type_0.size = ::core::mem::size_of::<EcsAlertTimeout>() as ecs_size_t;
    desc_3.type_0.alignment = ::core::mem::align_of::<EcsAlertTimeout>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsAlertTimeoutID_ = ecs_component_init(world, &raw mut desc_3);
    if !(FLECS_IDEcsAlertTimeoutID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsAlertTimeout) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            716 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsAlertTimeout\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if FLECS_IDEcsAlertTimeoutID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsAlertTimeoutID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                716 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_4: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_4.id = EcsAlertInfo;
    desc_4.name = b"EcsAlertInfo\0" as *const u8 as *const ::core::ffi::c_char;
    EcsAlertInfo = ecs_entity_init(world, &raw mut desc_4);
    FLECS_IDEcsAlertInfoID_ = EcsAlertInfo;
    if !(EcsAlertInfo != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsAlertInfo != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            718 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsAlertInfo\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if EcsAlertInfo != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsAlertInfo != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                718 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_5: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_5.id = EcsAlertWarning;
    desc_5.name = b"EcsAlertWarning\0" as *const u8 as *const ::core::ffi::c_char;
    EcsAlertWarning = ecs_entity_init(world, &raw mut desc_5);
    FLECS_IDEcsAlertWarningID_ = EcsAlertWarning;
    if !(EcsAlertWarning != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsAlertWarning != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            719 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsAlertWarning\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if EcsAlertWarning != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsAlertWarning != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                719 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_6: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_6.id = EcsAlertError;
    desc_6.name = b"EcsAlertError\0" as *const u8 as *const ::core::ffi::c_char;
    EcsAlertError = ecs_entity_init(world, &raw mut desc_6);
    FLECS_IDEcsAlertErrorID_ = EcsAlertError;
    if !(EcsAlertError != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsAlertError != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            720 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsAlertError\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if EcsAlertError != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsAlertError != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                720 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_7: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_7.id = EcsAlertCritical;
    desc_7.name = b"EcsAlertCritical\0" as *const u8 as *const ::core::ffi::c_char;
    EcsAlertCritical = ecs_entity_init(world, &raw mut desc_7);
    FLECS_IDEcsAlertCriticalID_ = EcsAlertCritical;
    if !(EcsAlertCritical != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsAlertCritical != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            721 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsAlertCritical\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_6: {
        if EcsAlertCritical != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsAlertCritical != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                721 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_add_id(world, FLECS_IDEcsAlertID_, EcsPairIsTag as ecs_id_t);
    ecs_add_id(world, FLECS_IDEcsAlertID_, EcsExclusive as ecs_id_t);
    let mut fresh0: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsAlertInstanceID_,
        members: [
            ecs_member_t {
                name: b"message\0" as *const u8 as *const ::core::ffi::c_char,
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
    ecs_struct_init(world, &raw mut fresh0);
    let mut fresh1: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            EcsAlert_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsAlert_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsAlert_move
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
    ecs_set_hooks_id(world, FLECS_IDEcsAlertID_, &raw mut fresh1);
    let mut fresh2: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            EcsAlertsActive_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsAlertsActive_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsAlertsActive_move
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
    ecs_set_hooks_id(world, FLECS_IDEcsAlertsActiveID_, &raw mut fresh2);
    let mut fresh3: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsAlertInstance_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: Some(
            EcsAlertInstance_copy
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        move_0: Some(
            EcsAlertInstance_move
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
    ecs_set_hooks_id(world, FLECS_IDEcsAlertInstanceID_, &raw mut fresh3);
    let mut fresh4: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsAlertsActiveID_,
        members: [
            ecs_member_t {
                name: b"info_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"warning_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"error_count\0" as *const u8 as *const ::core::ffi::c_char,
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
    let mut FLECS_IDMonitorAlertsID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_8: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
            expr: ::core::ptr::null::<::core::ffi::c_char>(),
            cache_kind: EcsQueryCacheDefault,
            flags: 0,
            order_by_callback: None,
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
        phase: 0,
        callback: None,
        run: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        interval: 0.,
        rate: 0,
        tick_source: 0,
        multi_threaded: false,
        immediate: false,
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
    edesc_3.id = FLECS_IDMonitorAlertsID_;
    edesc_3.name = b"MonitorAlerts\0" as *const u8 as *const ::core::ffi::c_char;
    desc_8.entity = ecs_entity_init(world, &raw mut edesc_3);
    desc_8.query.expr = b"Alert, (Poly, Query)\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_8.phase = EcsPreStore;
    desc_8.callback = Some(MonitorAlerts as unsafe extern "C" fn(*mut ecs_iter_t) -> ())
        as ecs_iter_action_t;
    FLECS_IDMonitorAlertsID_ = ecs_system_init(world, &raw mut desc_8);
    if !(FLECS_IDMonitorAlertsID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(MonitorAlerts) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            763 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"MonitorAlerts\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_7: {
        if FLECS_IDMonitorAlertsID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDMonitorAlertsID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                763 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut MonitorAlerts_0: ecs_entity_t = FLECS_IDMonitorAlertsID_;
    let mut FLECS_IDMonitorAlertInstancesID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_9: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
            expr: ::core::ptr::null::<::core::ffi::c_char>(),
            cache_kind: EcsQueryCacheDefault,
            flags: 0,
            order_by_callback: None,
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
        phase: 0,
        callback: None,
        run: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        interval: 0.,
        rate: 0,
        tick_source: 0,
        multi_threaded: false,
        immediate: false,
    };
    let mut edesc_4: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_4.id = FLECS_IDMonitorAlertInstancesID_;
    edesc_4.name = b"MonitorAlertInstances\0" as *const u8 as *const ::core::ffi::c_char;
    desc_9.entity = ecs_entity_init(world, &raw mut edesc_4);
    desc_9.query.expr = b"Instance, flecs.metrics.Source, flecs.metrics.Value, ?Timeout, ?Disabled\0"
        as *const u8 as *const ::core::ffi::c_char;
    desc_9.phase = EcsOnStore;
    desc_9.callback = Some(
        MonitorAlertInstances as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDMonitorAlertInstancesID_ = ecs_system_init(world, &raw mut desc_9);
    if !(FLECS_IDMonitorAlertInstancesID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(MonitorAlertInstances) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                as *const ::core::ffi::c_char,
            769 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"MonitorAlertInstances\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_8: {
        if FLECS_IDMonitorAlertInstancesID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDMonitorAlertInstancesID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/alerts.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                769 as ::core::ffi::c_uint,
                b"void FlecsAlertsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut MonitorAlertInstances_0: ecs_entity_t = FLECS_IDMonitorAlertInstancesID_;
    let mut fresh5: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
            expr: ::core::ptr::null::<::core::ffi::c_char>(),
            cache_kind: EcsQueryCacheDefault,
            flags: 0,
            order_by_callback: None,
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
        phase: 0,
        callback: None,
        run: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        interval: 0.5f64 as ::core::ffi::c_float,
        rate: 0,
        tick_source: 0,
        multi_threaded: false,
        immediate: true_0 != 0,
    };
    ecs_system_update(world, FLECS_IDMonitorAlertsID_, &raw mut fresh5);
    let mut fresh6: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
            expr: ::core::ptr::null::<::core::ffi::c_char>(),
            cache_kind: EcsQueryCacheDefault,
            flags: 0,
            order_by_callback: None,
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
        phase: 0,
        callback: None,
        run: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        interval: 0.5f64 as ::core::ffi::c_float,
        rate: 0,
        tick_source: 0,
        multi_threaded: false,
        immediate: false,
    };
    ecs_system_update(world, FLECS_IDMonitorAlertInstancesID_, &raw mut fresh6);
}

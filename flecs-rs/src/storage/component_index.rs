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
    fn abort() -> !;
    fn ecs_vec_fini(allocator: *mut ecs_allocator_t, vec: *mut ecs_vec_t, size: ecs_size_t);
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_init(
        result: *mut ecs_sparse_t,
        allocator: *mut ecs_allocator_t,
        page_allocator: *mut ecs_block_allocator_t,
        size: ecs_size_t,
    );
    fn flecs_sparse_fini(sparse: *mut ecs_sparse_t);
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn flecs_sparse_ids(sparse: *const ecs_sparse_t) -> *const uint64_t;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bcalloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn ecs_map_reclaim(map: *mut ecs_map_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get_deref_(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ::core::ffi::c_void;
    fn ecs_map_insert(map: *mut ecs_map_t, key: ecs_map_key_t, value: ecs_map_val_t);
    fn ecs_map_remove(map: *mut ecs_map_t, key: ecs_map_key_t) -> ecs_map_val_t;
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    fn flecs_allocator_get(a: *mut ecs_allocator_t, size: ecs_size_t)
        -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_entities_get(world: *const ecs_world_t, entity: ecs_entity_t) -> *mut ecs_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsParentDepth: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsInheritable: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsOrderedChildren: ecs_entity_t;
    static EcsOnAdd: ecs_entity_t;
    static EcsOnRemove: ecs_entity_t;
    static EcsOnSet: ecs_entity_t;
    static EcsOnTableCreate: ecs_entity_t;
    static EcsOnTableDelete: ecs_entity_t;
    static EcsSparse: ecs_entity_t;
    static EcsDontFragment: ecs_entity_t;
    fn ecs_get_stage(world: *const ecs_world_t, stage_id: int32_t) -> *mut ecs_world_t;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_strip_generation(e: ecs_entity_t) -> ecs_id_t;
    fn ecs_has_id(world: *const ecs_world_t, entity: ecs_entity_t, component: ecs_id_t) -> bool;
    fn ecs_owns_id(world: *const ecs_world_t, entity: ecs_entity_t, component: ecs_id_t) -> bool;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_str(world: *const ecs_world_t, component: ecs_id_t) -> *mut ::core::ffi::c_char;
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
    fn flecs_name_index_new(allocator: *mut ecs_allocator_t) -> *mut ecs_hashmap_t;
    fn flecs_name_index_free(map: *mut ecs_hashmap_t);
    fn flecs_entity_index_get_any(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> *mut ecs_record_t;
    fn flecs_entity_index_get_alive(index: *const ecs_entity_index_t, entity: uint64_t)
        -> uint64_t;
    fn ecs_table_cache_init(world: *mut ecs_world_t, cache: *mut ecs_table_cache_t);
    fn ecs_table_cache_fini(cache: *mut ecs_table_cache_t);
    fn ecs_table_cache_get(
        cache: *const ecs_table_cache_t,
        table: *const ecs_table_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_table_cache_iter(
        cache: *const ecs_table_cache_t,
        out: *mut ecs_table_cache_iter_t,
        empty_flags: ecs_flags32_t,
    ) -> bool;
    fn flecs_table_cache_next(it: *mut ecs_table_cache_iter_t) -> *const ecs_table_cache_elem_t;
    fn flecs_type_free(world: *mut ecs_world_t, type_0: *mut ecs_type_t);
    fn flecs_table_fini(world: *mut ecs_world_t, table: *mut ecs_table_t);
    fn flecs_table_get_childof_pr(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
    ) -> *mut ecs_pair_record_t;
    fn flecs_component_sparse_remove_all(world: *mut ecs_world_t, cr: *mut ecs_component_record_t);
    fn flecs_ordered_children_init(world: *mut ecs_world_t, cr: *mut ecs_component_record_t);
    fn flecs_ordered_children_fini(world: *mut ecs_world_t, cr: *mut ecs_component_record_t);
    fn flecs_add_flag(world: *mut ecs_world_t, entity: ecs_entity_t, flag: uint32_t);
    fn flecs_record_add_flag(record: *mut ecs_record_t, flag: uint32_t);
    fn flecs_observers_exist(
        observable: *const ecs_observable_t,
        id: ecs_id_t,
        event: ecs_entity_t,
    ) -> bool;
    fn flecs_up_notify_observers_exist(
        observable: *const ecs_observable_t,
        id: ecs_id_t,
        event: ecs_entity_t,
    ) -> bool;
    fn flecs_component_is_trait_locked(world: *mut ecs_world_t, component: ecs_id_t) -> bool;
    static EcsFlag: ecs_entity_t;
    fn flecs_assert_relation_unused(
        world: *mut ecs_world_t,
        rel: ecs_entity_t,
        trait_0: ecs_entity_t,
    );
    fn flecs_check_constraint_traits(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
        rel: ecs_entity_t,
        tgt: ecs_entity_t,
    ) -> ::core::ffi::c_int;
    fn flecs_determine_type_info_for_component(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_1(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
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
    unsafe extern "C" fn(*const ecs_stage_t, *const ecs_vec_t, *mut ::core::ffi::c_void) -> (),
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
pub type ecs_hash_value_action_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t>;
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
    pub __0: *mut ecs_table__t,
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
pub type ecs_on_validate_t =
    Option<unsafe extern "C" fn(*mut ecs_world_t, ecs_entity_t, *mut ::core::ffi::c_void) -> bool>;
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
pub type ecs_xtor_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, int32_t, *const ecs_type_info_t) -> ()>;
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
pub type ecs_os_api_malloc_t = Option<unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_free_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type ecs_os_api_realloc_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_calloc_t = Option<unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_strdup_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char>;
pub type ecs_os_thread_callback_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_thread_new_t = Option<
    unsafe extern "C" fn(ecs_os_thread_callback_t, *mut ::core::ffi::c_void) -> ecs_os_thread_t,
>;
pub type ecs_os_api_thread_join_t =
    Option<unsafe extern "C" fn(ecs_os_thread_t) -> *mut ::core::ffi::c_void>;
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
pub type ecs_os_api_cond_wait_t = Option<unsafe extern "C" fn(ecs_os_cond_t, ecs_os_mutex_t) -> ()>;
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
pub type ecs_os_api_dlopen_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ecs_os_dl_t>;
pub type ecs_os_api_dlproc_t =
    Option<unsafe extern "C" fn(ecs_os_dl_t, *const ::core::ffi::c_char) -> ecs_os_proc_t>;
pub type ecs_os_api_dlclose_t = Option<unsafe extern "C" fn(ecs_os_dl_t) -> ()>;
pub type ecs_os_api_module_to_path_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char>;
pub type ecs_os_api_fopen_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, *const ::core::ffi::c_char) -> *mut FILE,
>;
pub type ecs_os_api_fclose_t = Option<unsafe extern "C" fn(*mut FILE) -> ()>;
pub type ecs_os_api_fread_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t>;
pub type ecs_os_api_fwrite_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t>;
pub type ecs_os_api_mkdir_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>;
pub type ecs_os_api_remove_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>;
pub type ecs_os_api_perf_trace_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, *const ::core::ffi::c_char) -> (),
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
pub struct ecs_reachable_elem_t {
    pub tr: *const ecs_table_record_t,
    pub record: *mut ecs_record_t,
    pub src: ecs_entity_t,
    pub id: ecs_id_t,
    pub table: *mut ecs_table_t,
}
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const FLECS_HI_ID_RECORD_ID: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const EcsWorldInit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int;
pub const EcsWorldQuit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 3 as ::core::ffi::c_int;
pub const EcsWorldFini: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int;
pub const EcsEntityIsId: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const EcsEntityIsTarget: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
pub const EcsEntityIsTraversable: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 29 as ::core::ffi::c_int;
pub const EcsEntityIsBase: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 27 as ::core::ffi::c_int;
pub const EcsIdOnDeleteTargetDelete: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateInherit: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 7 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateDontInherit: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int;
pub const EcsIdExclusive: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 9 as ::core::ffi::c_int;
pub const EcsIdTraversable: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 10 as ::core::ffi::c_int;
pub const EcsIdPairIsTag: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 11 as ::core::ffi::c_int;
pub const EcsIdIsTransitive: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 14 as ::core::ffi::c_int;
pub const EcsIdHasOnAdd: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_int;
pub const EcsIdHasOnRemove: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 17 as ::core::ffi::c_int;
pub const EcsIdHasOnSet: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 18 as ::core::ffi::c_int;
pub const EcsIdHasOnTableCreate: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 19 as ::core::ffi::c_int;
pub const EcsIdHasOnTableDelete: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 20 as ::core::ffi::c_int;
pub const EcsIdSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 21 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const EcsIdMatchDontFragment: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 23 as ::core::ffi::c_int;
pub const EcsIdOrderedChildren: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const EcsIdHasUpNotify: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const EcsIdPrefabChildren: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 26 as ::core::ffi::c_int;
pub const EcsIdHasBases: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 27 as ::core::ffi::c_int;
pub const EcsIdMarkedForDelete: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
pub const EcsNonTrivialIdSparse: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 0 as ::core::ffi::c_int;
pub const EcsNonTrivialIdNonFragmenting: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_int;
pub const EcsTableIsPrefab: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint;
pub const EcsTableHasChildOf: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_uint;
pub const EcsTableHasParent: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_uint;
pub const EcsTableEmpty: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 26 as ::core::ffi::c_uint;
pub const EcsTableHasTraversable: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 27 as ::core::ffi::c_uint;
pub const EcsTableMarkedForDelete: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 29 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong =
    (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_COMPONENT_MASK: ::core::ffi::c_ulonglong = !ECS_ID_FLAGS_MASK;
unsafe extern "C" fn flecs_component_elem(
    mut head: *mut ecs_component_record_t,
    mut list: *mut ecs_id_record_elem_t,
    mut cr: *mut ecs_component_record_t,
) -> *mut ecs_id_record_elem_t {
    return ((*cr).pair as uintptr_t)
        .wrapping_add((list as uintptr_t).wrapping_sub((*head).pair as uintptr_t))
        as *mut ::core::ffi::c_void as *mut ecs_id_record_elem_t;
}
unsafe extern "C" fn flecs_component_elem_insert(
    mut head: *mut ecs_component_record_t,
    mut cr: *mut ecs_component_record_t,
    mut elem: *mut ecs_id_record_elem_t,
) {
    let mut head_elem: *mut ecs_id_record_elem_t = flecs_component_elem(cr, elem, head);
    let mut cur: *mut ecs_component_record_t = (*head_elem).next as *mut ecs_component_record_t;
    (*elem).next = cur as *mut ecs_component_record_t;
    (*elem).prev = head as *mut ecs_component_record_t;
    if !cur.is_null() {
        let mut cur_elem: *mut ecs_id_record_elem_t = flecs_component_elem(cr, elem, cur);
        (*cur_elem).prev = cr as *mut ecs_component_record_t;
    }
    (*head_elem).next = cr as *mut ecs_component_record_t;
}
unsafe extern "C" fn flecs_component_elem_remove(
    mut cr: *mut ecs_component_record_t,
    mut elem: *mut ecs_id_record_elem_t,
) {
    let mut prev: *mut ecs_component_record_t = (*elem).prev as *mut ecs_component_record_t;
    let mut next: *mut ecs_component_record_t = (*elem).next as *mut ecs_component_record_t;
    if prev.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"prev != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            50 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !prev.is_null() {
        } else {
            __assert_fail(
                b"prev != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                50 as ::core::ffi::c_uint,
                b"void flecs_component_elem_remove(ecs_component_record_t *, ecs_id_record_elem_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut prev_elem: *mut ecs_id_record_elem_t = flecs_component_elem(cr, elem, prev);
    (*prev_elem).next = next as *mut ecs_component_record_t;
    if !next.is_null() {
        let mut next_elem: *mut ecs_id_record_elem_t = flecs_component_elem(cr, elem, next);
        (*next_elem).prev = prev as *mut ecs_component_record_t;
    }
}
unsafe extern "C" fn flecs_insert_id_elem(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut wildcard: ecs_id_t,
    mut wcr: *mut ecs_component_record_t,
) {
    if !ecs_id_is_wildcard(wildcard) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_id_is_wildcard(wildcard)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            66 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_id_is_wildcard(wildcard) {
        } else {
            __assert_fail(
                b"ecs_id_is_wildcard(wildcard)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                66 as ::core::ffi::c_uint,
                b"void flecs_insert_id_elem(ecs_world_t *, ecs_component_record_t *, ecs_id_t, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if wcr.is_null() {
        wcr = flecs_components_ensure(world, wildcard);
    }
    if wcr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"wcr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            71 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !wcr.is_null() {
        } else {
            __assert_fail(
                b"wcr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                71 as ::core::ffi::c_uint,
                b"void flecs_insert_id_elem(ecs_world_t *, ecs_component_record_t *, ecs_id_t, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut pair: *mut ecs_pair_record_t = (*cr).pair;
    if pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            74 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !pair.is_null() {
        } else {
            __assert_fail(
                b"pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                74 as ::core::ffi::c_uint,
                b"void flecs_insert_id_elem(ecs_world_t *, ecs_component_record_t *, ecs_id_t, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if wildcard as uint32_t as ecs_entity_t == EcsWildcard {
        if !(((wildcard as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
            != EcsWildcard)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_PAIR_FIRST(wildcard) != EcsWildcard\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                78 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if ((wildcard as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                != EcsWildcard
            {
            } else {
                __assert_fail(
                    b"(((uint32_t)((wildcard & (~(0xFFull << 60))) >> 32))) != EcsWildcard\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    78 as ::core::ffi::c_uint,
                    b"void flecs_insert_id_elem(ecs_world_t *, ecs_component_record_t *, ecs_id_t, ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_component_elem_insert(wcr, cr, &raw mut (*pair).first);
    } else {
        if !(((wildcard as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
            == EcsWildcard)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_PAIR_FIRST(wildcard) == EcsWildcard\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                82 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if ((wildcard as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                == EcsWildcard
            {
            } else {
                __assert_fail(
                    b"(((uint32_t)((wildcard & (~(0xFFull << 60))) >> 32))) == EcsWildcard\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    82 as ::core::ffi::c_uint,
                    b"void flecs_insert_id_elem(ecs_world_t *, ecs_component_record_t *, ecs_id_t, ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_component_elem_insert(wcr, cr, &raw mut (*pair).second);
        if (*cr).flags & EcsIdTraversable as ecs_flags32_t != 0 {
            flecs_component_elem_insert(wcr, cr, &raw mut (*pair).trav);
        }
    };
}
unsafe extern "C" fn flecs_remove_id_elem(
    mut cr: *mut ecs_component_record_t,
    mut wildcard: ecs_id_t,
) {
    if !ecs_id_is_wildcard(wildcard) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_id_is_wildcard(wildcard)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            95 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_id_is_wildcard(wildcard) {
        } else {
            __assert_fail(
                b"ecs_id_is_wildcard(wildcard)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                95 as ::core::ffi::c_uint,
                b"void flecs_remove_id_elem(ecs_component_record_t *, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut pair: *mut ecs_pair_record_t = (*cr).pair;
    if pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            98 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !pair.is_null() {
        } else {
            __assert_fail(
                b"pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                98 as ::core::ffi::c_uint,
                b"void flecs_remove_id_elem(ecs_component_record_t *, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if wildcard as uint32_t as ecs_entity_t == EcsWildcard {
        if !(((wildcard as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
            != EcsWildcard)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_PAIR_FIRST(wildcard) != EcsWildcard\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                102 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if ((wildcard as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                != EcsWildcard
            {
            } else {
                __assert_fail(
                    b"(((uint32_t)((wildcard & (~(0xFFull << 60))) >> 32))) != EcsWildcard\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    102 as ::core::ffi::c_uint,
                    b"void flecs_remove_id_elem(ecs_component_record_t *, ecs_id_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_component_elem_remove(cr, &raw mut (*pair).first);
    } else {
        if !(((wildcard as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
            == EcsWildcard)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_PAIR_FIRST(wildcard) == EcsWildcard\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                106 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if ((wildcard as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                == EcsWildcard
            {
            } else {
                __assert_fail(
                    b"(((uint32_t)((wildcard & (~(0xFFull << 60))) >> 32))) == EcsWildcard\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    106 as ::core::ffi::c_uint,
                    b"void flecs_remove_id_elem(ecs_component_record_t *, ecs_id_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*pair).second.prev.is_null() {
            flecs_component_elem_remove(cr, &raw mut (*pair).second);
        }
        if (*cr).flags & EcsIdTraversable as ecs_flags32_t != 0 {
            flecs_component_elem_remove(cr, &raw mut (*pair).trav);
        }
    };
}
unsafe extern "C" fn flecs_component_hash(mut id: ecs_id_t) -> ecs_id_t {
    id = ecs_strip_generation(id as ecs_entity_t as ecs_entity_t);
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        let mut r: ecs_entity_t = ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t
            as ecs_entity_t;
        let mut t: ecs_entity_t = id as uint32_t as ecs_entity_t;
        if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            id = ECS_VALUE_PAIR
                | ((r as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(t as uint32_t as ecs_id_t);
        } else {
            if r == EcsAny {
                r = EcsWildcard;
            }
            if t == EcsAny {
                t = EcsWildcard;
            }
            id = ECS_PAIR
                | ((r as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(t as uint32_t as ecs_id_t);
        }
    }
    return id;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_init_sparse(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    if !ecs_id_is_wildcard((*cr).id) {
        if (*cr).sparse.is_null() {
            if (*cr).flags & EcsIdSparse as ecs_flags32_t != 0 {
                (*cr).sparse = flecs_balloc_w_dbg_info(
                    flecs_allocator_get(
                        &raw mut (*world).allocator,
                        ::core::mem::size_of::<ecs_sparse_t>() as ecs_size_t,
                    ),
                    b"ecs_sparse_t\0" as *const u8 as *const ::core::ffi::c_char,
                );
                if !(*cr).type_info.is_null() {
                    flecs_sparse_init(
                        (*cr).sparse as *mut ecs_sparse_t,
                        ::core::ptr::null_mut::<ecs_allocator_t>(),
                        ::core::ptr::null_mut::<ecs_block_allocator_t>(),
                        (*(*cr).type_info).size,
                    );
                } else {
                    flecs_sparse_init(
                        (*cr).sparse as *mut ecs_sparse_t,
                        ::core::ptr::null_mut::<ecs_allocator_t>(),
                        ::core::ptr::null_mut::<ecs_block_allocator_t>(),
                        0 as ecs_size_t,
                    );
                }
            }
        }
        if (*cr).id < FLECS_HI_COMPONENT_ID as ecs_id_t {
            (*world).non_trivial_lookup[(*cr).id as usize] =
                ((*world).non_trivial_lookup[(*cr).id as usize] as ::core::ffi::c_uint
                    | EcsNonTrivialIdSparse) as ecs_flags8_t;
        }
    } else if (*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || (*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        if (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
            if !(*cr).sparse.is_null() {
                if !(flecs_sparse_count((*cr).sparse as *const ecs_sparse_t) == 0 as int32_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"flecs_sparse_count(cr->sparse) == 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        166 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if flecs_sparse_count((*cr).sparse as *const ecs_sparse_t) == 0 as int32_t {
                    } else {
                        __assert_fail(
                            b"flecs_sparse_count(cr->sparse) == 0\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            166 as ::core::ffi::c_uint,
                            b"void flecs_component_init_sparse(ecs_world_t *, ecs_component_record_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                flecs_sparse_fini((*cr).sparse as *mut ecs_sparse_t);
            } else {
                (*cr).sparse = flecs_balloc_w_dbg_info(
                    flecs_allocator_get(
                        &raw mut (*world).allocator,
                        ::core::mem::size_of::<ecs_sparse_t>() as ecs_size_t,
                    ),
                    b"ecs_sparse_t\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if (*cr).flags & EcsIdExclusive as ecs_flags32_t != 0 {
                flecs_sparse_init(
                    (*cr).sparse as *mut ecs_sparse_t,
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    ::core::ptr::null_mut::<ecs_block_allocator_t>(),
                    ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                );
            } else {
                flecs_sparse_init(
                    (*cr).sparse as *mut ecs_sparse_t,
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    ::core::ptr::null_mut::<ecs_block_allocator_t>(),
                    ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
                );
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_record_init_dont_fragment(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    if !(*world).cr_non_fragmenting_head.is_null() {
        (*(*world).cr_non_fragmenting_head).non_fragmenting.prev =
            cr as *mut ecs_component_record_t;
    }
    (*cr).non_fragmenting.next = (*world).cr_non_fragmenting_head as *mut ecs_component_record_t;
    (*world).cr_non_fragmenting_head = cr;
    if (*cr).id < FLECS_HI_COMPONENT_ID as ecs_id_t {
        (*world).non_trivial_lookup[(*cr).id as usize] =
            ((*world).non_trivial_lookup[(*cr).id as usize] as ::core::ffi::c_uint
                | EcsNonTrivialIdNonFragmenting) as ecs_flags8_t;
        (*world).non_trivial_set[(*cr).id as usize] = true_0 as ecs_flags8_t;
    }
    flecs_component_init_sparse(world, cr);
}
unsafe extern "C" fn flecs_component_record_fini_dont_fragment(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    if (*world).cr_non_fragmenting_head == cr {
        (*world).cr_non_fragmenting_head =
            (*cr).non_fragmenting.next as *mut ecs_component_record_t;
    }
    if !(*cr).non_fragmenting.prev.is_null() {
        (*(*cr).non_fragmenting.prev).non_fragmenting.next = (*cr).non_fragmenting.next;
    }
    if !(*cr).non_fragmenting.next.is_null() {
        (*(*cr).non_fragmenting.next).non_fragmenting.prev = (*cr).non_fragmenting.prev;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_dont_fragment_with_invalidate(
    mut world: *mut ecs_world_t,
) {
    let mut cr: *mut ecs_component_record_t = (*world).cr_non_fragmenting_head;
    while !cr.is_null() {
        flecs_type_free(world, &raw mut (*cr).dont_fragment_with);
        (*cr).dont_fragment_with = ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        };
        cr = (*cr).non_fragmenting.next as *mut ecs_component_record_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_record_init_exclusive(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    flecs_component_init_sparse(world, cr);
}
unsafe extern "C" fn flecs_component_fini_sparse(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    if !(*cr).sparse.is_null() {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
            ecs_assert_log_(
                7 as int32_t,
                b"cr->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                242 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {
            } else {
                __assert_fail(
                    b"cr->flags & (1u << 21)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    242 as ::core::ffi::c_uint,
                    b"void flecs_component_fini_sparse(ecs_world_t *, ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
            flecs_component_sparse_remove_all(world, cr);
        }
        flecs_sparse_fini((*cr).sparse as *mut ecs_sparse_t);
        flecs_bfree_w_dbg_info(
            if !(*cr).sparse.is_null() {
                flecs_allocator_get(
                    &raw mut (*world).allocator,
                    ::core::mem::size_of::<ecs_sparse_t>() as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            (*cr).sparse,
            b"ecs_sparse_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn flecs_component_event_flags(
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
) -> ecs_flags32_t {
    let mut o: *const ecs_observable_t = &raw const (*world).observable;
    let mut result: ecs_flags32_t = 0 as ecs_flags32_t;
    result = (result as ::core::ffi::c_uint
        | (flecs_observers_exist(o, id, EcsOnAdd) as ::core::ffi::c_uint)
            .wrapping_mul(EcsIdHasOnAdd)) as ecs_flags32_t;
    result = (result as ::core::ffi::c_uint
        | (flecs_observers_exist(o, id, EcsOnRemove) as ::core::ffi::c_uint)
            .wrapping_mul(EcsIdHasOnRemove)) as ecs_flags32_t;
    result = (result as ::core::ffi::c_uint
        | (flecs_observers_exist(o, id, EcsOnSet) as ::core::ffi::c_uint)
            .wrapping_mul(EcsIdHasOnSet)) as ecs_flags32_t;
    result = (result as ::core::ffi::c_uint
        | (flecs_observers_exist(o, id, EcsOnTableCreate) as ::core::ffi::c_uint)
            .wrapping_mul(EcsIdHasOnTableCreate)) as ecs_flags32_t;
    result = (result as ::core::ffi::c_uint
        | (flecs_observers_exist(o, id, EcsOnTableDelete) as ::core::ffi::c_uint)
            .wrapping_mul(EcsIdHasOnTableDelete)) as ecs_flags32_t;
    result = (result as ::core::ffi::c_uint
        | (flecs_observers_exist(o, id, EcsWildcard) as ::core::ffi::c_uint).wrapping_mul(
            EcsIdHasOnAdd
                | EcsIdHasOnRemove
                | EcsIdHasOnSet
                | EcsIdHasOnTableCreate
                | EcsIdHasOnTableDelete,
        )) as ecs_flags32_t;
    let mut up_notify: bool = flecs_up_notify_observers_exist(o, id, EcsOnAdd);
    up_notify = up_notify as ::core::ffi::c_int
        | flecs_up_notify_observers_exist(o, id, EcsOnRemove) as ::core::ffi::c_int
        != 0;
    up_notify = up_notify as ::core::ffi::c_int
        | flecs_up_notify_observers_exist(o, id, EcsOnSet) as ::core::ffi::c_int
        != 0;
    result = (result as ::core::ffi::c_uint
        | (up_notify as ::core::ffi::c_uint).wrapping_mul(EcsIdHasUpNotify))
        as ecs_flags32_t;
    return result;
}
unsafe extern "C" fn flecs_component_get_flags_intern(
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
    mut rel: ecs_entity_t,
    mut tgt: ecs_entity_t,
    mut ti: *const ecs_type_info_t,
) -> ecs_flags32_t {
    let mut result: ecs_flags32_t = 0 as ecs_flags32_t;
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0 {
        if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        {
            return 0 as ecs_flags32_t;
        }
    }
    let mut r: *mut ecs_record_t = flecs_entity_index_get_any(
        &raw const (*world).store.entity_index,
        rel as uint64_t as uint64_t,
    );
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            294 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                294 as ::core::ffi::c_uint,
                b"ecs_flags32_t flecs_component_get_flags_intern(const ecs_world_t *, ecs_id_t, ecs_entity_t, ecs_entity_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    result = (*table).trait_flags;
    if tgt != 0 {
        if !ti.is_null() && (*ti).component == tgt {
            result = (result as ::core::ffi::c_uint & !EcsIdSparse) as ecs_flags32_t;
            result = (result as ::core::ffi::c_uint & !EcsIdDontFragment) as ecs_flags32_t;
            if ecs_owns_id(world, tgt, EcsSparse as ecs_id_t as ecs_id_t) {
                result = (result as ::core::ffi::c_uint | EcsIdSparse) as ecs_flags32_t;
            }
            if ecs_owns_id(world, tgt, EcsDontFragment as ecs_id_t as ecs_id_t) {
                result = (result as ::core::ffi::c_uint | EcsIdDontFragment) as ecs_flags32_t;
            }
        }
    } else if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
    {
        result = (result as ::core::ffi::c_uint
            & !(EcsIdExclusive | EcsIdTraversable | EcsIdPairIsTag | EcsIdIsTransitive))
            as ecs_flags32_t;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_get_flags(
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
) -> ecs_flags32_t {
    let mut cr: *const ecs_component_record_t = flecs_components_get(world, id);
    if !cr.is_null() {
        return (*cr).flags;
    }
    let mut ti: *const ecs_type_info_t = flecs_determine_type_info_for_component(world, id);
    let mut rel: ecs_entity_t = 0 as ecs_entity_t;
    let mut tgt: ecs_entity_t = 0 as ecs_entity_t;
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        rel = ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
        rel = flecs_entity_index_get_alive(
            &raw const (*world).store.entity_index,
            rel as uint64_t as uint64_t,
        ) as ecs_entity_t;
        if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        {
            tgt = id as uint32_t as ecs_entity_t;
            tgt = flecs_entity_index_get_alive(
                &raw const (*world).store.entity_index,
                tgt as uint64_t as uint64_t,
            ) as ecs_entity_t;
        }
    } else {
        rel = (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t;
        if !(rel != 0 as ecs_entity_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"rel != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                343 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if rel != 0 as ecs_entity_t {
            } else {
                __assert_fail(
                    b"rel != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    343 as ::core::ffi::c_uint,
                    b"ecs_flags32_t flecs_component_get_flags(const ecs_world_t *, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    return flecs_component_get_flags_intern(world, id, rel, tgt, ti);
}
unsafe extern "C" fn flecs_component_record_check_constraints(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut rel: ecs_entity_t,
    mut tgt: ecs_entity_t,
) {
    if (*cr).id & ECS_PAIR != 0
        && !((*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || (*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
    {
        return;
    }
    if (*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || (*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        if rel == EcsFlag {
            return;
        }
        if !(flecs_check_constraint_traits(world, cr, rel, tgt) != 0) {
            if tgt != 0 && !ecs_id_is_wildcard(tgt as ecs_id_t as ecs_id_t) {
                if rel == EcsIsA {
                    if flecs_component_is_trait_locked(world, tgt as ecs_id_t as ecs_id_t) {
                        if !ecs_has_id(world, tgt, EcsInheritable as ecs_id_t as ecs_id_t)
                            && !ecs_has_id(
                                world,
                                tgt,
                                ECS_PAIR
                                    | ((EcsIsA as ecs_id_t) << 32 as ::core::ffi::c_int)
                                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                            )
                        {
                            ecs_abort_(
                                1 as int32_t,
                                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                385 as int32_t,
                                b"cannot add '(IsA, %s)': '%s' is already queried for\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                flecs_errstr(ecs_get_path_w_sep(
                                    world,
                                    0 as ecs_entity_t,
                                    tgt,
                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                )),
                                flecs_errstr_1(ecs_get_path_w_sep(
                                    world,
                                    0 as ecs_entity_t,
                                    tgt,
                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                )),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                            abort();
                        }
                    }
                }
            }
        }
    } else {
        flecs_check_constraint_traits(world, cr, rel, tgt) != 0;
    };
}
unsafe extern "C" fn flecs_component_new(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
) -> *mut ecs_component_record_t {
    let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<ecs_component_record_t>();
    let mut cr_t: *mut ecs_component_record_t = ::core::ptr::null_mut::<ecs_component_record_t>();
    let mut hash: ecs_id_t = flecs_component_hash(id);
    cr = flecs_bcalloc_w_dbg_info(
        &raw mut (*world).allocators.component_record,
        b"ecs_component_record_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_component_record_t;
    if hash >= FLECS_HI_ID_RECORD_ID as ecs_id_t {
        ecs_map_insert(
            &raw mut (*world).id_index_hi,
            hash as ecs_map_key_t as ecs_map_key_t,
            cr as uintptr_t as ecs_map_val_t,
        );
    } else {
        let ref mut fresh0 = *(*world).id_index_lo.offset(hash as isize);
        *fresh0 = cr;
    }
    ecs_table_cache_init(world, &raw mut (*cr).cache);
    (*cr).id = id;
    (*cr).refcount = 1 as ::core::ffi::c_int as int32_t;
    let mut is_wildcard: bool = ecs_id_is_wildcard(id);
    let mut is_pair: bool = id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong;
    let mut is_value_pair: bool = id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong;
    let mut rel: ecs_entity_t = 0 as ecs_entity_t;
    let mut tgt: ecs_entity_t = 0 as ecs_entity_t;
    let mut tgt_table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
    let mut tgt_r: *mut ecs_record_t = ::core::ptr::null_mut::<ecs_record_t>();
    if is_pair {
        (*cr).pair = flecs_bcalloc_w_dbg_info(
            &raw mut (*world).allocators.pair_record,
            b"ecs_pair_record_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ecs_pair_record_t;
        (*(*cr).pair).reachable.current = -(1 as ::core::ffi::c_int) as int32_t;
        rel = ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
        if !is_value_pair {
            tgt = id as uint32_t as ecs_entity_t;
        }
        if !is_wildcard && rel != EcsFlag {
            let mut parent_id: ecs_id_t = ECS_PAIR
                | ((rel as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
            let mut cr_r: *mut ecs_component_record_t = flecs_components_ensure(world, parent_id);
            (*(*cr).pair).parent = cr_r;
            (*cr).flags = (*cr_r).flags;
            flecs_insert_id_elem(world, cr, parent_id, cr_r);
            if tgt != 0 {
                let mut wc_tgt: ecs_id_t = ECS_PAIR
                    | ((EcsWildcard as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(tgt as uint32_t as ecs_id_t);
                cr_t = flecs_components_ensure(world, wc_tgt);
                flecs_insert_id_elem(world, cr, wc_tgt, cr_t);
            }
        }
        if tgt != 0 {
            let mut alive_tgt: ecs_entity_t = flecs_entity_index_get_alive(
                &raw mut (*world).store.entity_index,
                tgt as uint64_t as uint64_t,
            ) as ecs_entity_t;
            if !(alive_tgt != 0 as ecs_entity_t) {
                ecs_assert_log_(
                    2 as int32_t,
                    b"alive_tgt != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    466 as int32_t,
                    b"target '%s' of pair '%s' is not alive\0" as *const u8
                        as *const ::core::ffi::c_char,
                    flecs_errstr(ecs_id_str(world, tgt as ecs_id_t as ecs_id_t)),
                    flecs_errstr_1(ecs_id_str(world, (*cr).id)),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if alive_tgt != 0 as ecs_entity_t {
                } else {
                    __assert_fail(
                        b"alive_tgt != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        466 as ::core::ffi::c_uint,
                        b"ecs_component_record_t *flecs_component_new(ecs_world_t *, ecs_id_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            tgt = alive_tgt;
            if tgt != EcsWildcard {
                tgt_r = flecs_entities_get(world, tgt);
                if tgt_r.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tgt_r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        472 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if !tgt_r.is_null() {
                    } else {
                        __assert_fail(
                            b"tgt_r != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            472 as ::core::ffi::c_uint,
                            b"ecs_component_record_t *flecs_component_new(ecs_world_t *, ecs_id_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                tgt_table = (*tgt_r).table;
                flecs_record_add_flag(tgt_r, EcsEntityIsTarget as uint32_t);
                if rel == EcsIsA {
                    flecs_record_add_flag(tgt_r, EcsEntityIsBase as uint32_t);
                }
                if rel == EcsChildOf {
                    if (*tgt_table).flags & EcsTableIsPrefab as ecs_flags32_t != 0 {
                        (*cr).flags = ((*cr).flags as ::core::ffi::c_uint | EcsIdPrefabChildren)
                            as ecs_flags32_t;
                    }
                    if ecs_table_has_id(
                        world,
                        tgt_table,
                        EcsOrderedChildren as ecs_id_t as ecs_id_t,
                    ) {
                        flecs_ordered_children_init(world, cr);
                    }
                    flecs_component_update_childof_depth(world, cr, tgt, tgt_r);
                    (*cr).flags = ((*cr).flags as ::core::ffi::c_uint
                        | (EcsIdOnDeleteTargetDelete
                            | EcsIdOnInstantiateDontInherit
                            | EcsIdTraversable
                            | EcsIdPairIsTag
                            | EcsIdExclusive)) as ecs_flags32_t;
                    if tgt != 0 && tgt != EcsWildcard {
                        if tgt_r.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"tgt_r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                511 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_1: {
                            if !tgt_r.is_null() {
                            } else {
                                __assert_fail(
                                    b"tgt_r != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    511 as ::core::ffi::c_uint,
                                    b"ecs_component_record_t *flecs_component_new(ecs_world_t *, ecs_id_t)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        flecs_record_add_flag(tgt_r, EcsEntityIsTraversable as uint32_t);
                    }
                }
            }
        }
    } else {
        rel = (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t;
        if !(rel != 0 as ecs_entity_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"rel != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                519 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if rel != 0 as ecs_entity_t {
            } else {
                __assert_fail(
                    b"rel != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    519 as ::core::ffi::c_uint,
                    b"ecs_component_record_t *flecs_component_new(ecs_world_t *, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    if rel != EcsWildcard && rel != EcsChildOf {
        rel = flecs_entity_index_get_alive(
            &raw mut (*world).store.entity_index,
            rel as uint64_t as uint64_t,
        ) as ecs_entity_t;
        (*cr).type_info = flecs_determine_type_info_for_component(world, id);
        (*cr).flags |= flecs_component_get_flags_intern(world, id, rel, tgt, (*cr).type_info);
        flecs_add_flag(world, rel, EcsEntityIsId as uint32_t);
        if tgt != 0 && tgt != EcsWildcard {
            if (*cr).flags & EcsIdTraversable as ecs_flags32_t != 0 {
                if tgt_r.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tgt_r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        537 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_3: {
                    if !tgt_r.is_null() {
                    } else {
                        __assert_fail(
                            b"tgt_r != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            537 as ::core::ffi::c_uint,
                            b"ecs_component_record_t *flecs_component_new(ecs_world_t *, ecs_id_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                flecs_record_add_flag(tgt_r, EcsEntityIsTraversable as uint32_t);
            }
        }
        if (*cr).flags & EcsIdSparse as ecs_flags32_t != 0 {
            flecs_component_init_sparse(world, cr);
        }
        if (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
            flecs_component_record_init_dont_fragment(world, cr);
            if !cr_t.is_null() {
                (*cr_t).flags = ((*cr_t).flags as ::core::ffi::c_uint | EcsIdMatchDontFragment)
                    as ecs_flags32_t;
            }
        }
    }
    (*cr).flags |= flecs_component_event_flags(world, id);
    flecs_component_record_check_constraints(world, cr, rel, tgt);
    if ecs_should_log(1 as int32_t) {
        let mut id_str: *mut ::core::ffi::c_char = ecs_id_str(world, id);
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            571 as int32_t,
            b"#[green]component record#[normal] %s #[green]created\0" as *const u8
                as *const ::core::ffi::c_char,
            id_str,
        );
        ecs_os_api.free_.expect("non-null function pointer")(id_str as *mut ::core::ffi::c_void);
    }
    (*cr).str_0 = ecs_id_str(world, (*cr).id);
    (*world).info.id_create_total += 1;
    (*world).info.component_id_count = ((*world).info.component_id_count as ::core::ffi::c_int
        + ((*cr).type_info != NULL as *const ecs_type_info_t) as ::core::ffi::c_int)
        as int32_t;
    (*world).info.tag_id_count = ((*world).info.tag_id_count as ::core::ffi::c_int
        + ((*cr).type_info == NULL as *const ecs_type_info_t) as ::core::ffi::c_int)
        as int32_t;
    (*world).info.pair_id_count = ((*world).info.pair_id_count as ::core::ffi::c_int
        + is_pair as ::core::ffi::c_int) as int32_t;
    (*world).cr_flag_count = ((*world).cr_flag_count as ::core::ffi::c_int
        + (is_pair as ::core::ffi::c_int != 0
            && ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                == EcsFlag) as ::core::ffi::c_int) as int32_t;
    return cr;
}
unsafe extern "C" fn flecs_component_assert_empty(mut cr: *mut ecs_component_record_t) {
    if !(ecs_vec_count(&raw mut (*cr).cache.records) == 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"flecs_table_cache_count(&cr->cache) == 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            594 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_vec_count(&raw mut (*cr).cache.records) == 0 as int32_t {
        } else {
            __assert_fail(
                b"ecs_vec_count(&(&cr->cache)->records) == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                594 as ::core::ffi::c_uint,
                b"void flecs_component_assert_empty(ecs_component_record_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
unsafe extern "C" fn flecs_component_free(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            601 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                601 as ::core::ffi::c_uint,
                b"void flecs_component_free(ecs_world_t *, ecs_component_record_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            601 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                601 as ::core::ffi::c_uint,
                b"void flecs_component_free(ecs_world_t *, ecs_component_record_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            602 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                602 as ::core::ffi::c_uint,
                b"void flecs_component_free(ecs_world_t *, ecs_component_record_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut id: ecs_id_t = (*cr).id;
    flecs_component_assert_empty(cr);
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        let mut rel: ecs_entity_t = ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t
            as ecs_entity_t;
        let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
        if !ecs_id_is_wildcard(id) {
            if ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                != EcsFlag
            {
                flecs_remove_id_elem(
                    cr,
                    ECS_PAIR
                        | ((rel as ecs_id_t) << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                );
                if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                {
                    flecs_remove_id_elem(
                        cr,
                        ECS_PAIR
                            | ((EcsWildcard as ecs_id_t) << 32 as ::core::ffi::c_int)
                                .wrapping_add(tgt as uint32_t as ecs_id_t),
                    );
                }
            }
        } else {
            ecs_log_push_(2 as int32_t);
            if ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                == EcsWildcard
            {
                let mut cur: *mut ecs_component_record_t =
                    ::core::ptr::null_mut::<ecs_component_record_t>();
                let mut next: *mut ecs_component_record_t =
                    (*(*cr).pair).second.next as *mut ecs_component_record_t;
                loop {
                    cur = next;
                    if cur.is_null() {
                        break;
                    }
                    flecs_component_assert_empty(cur);
                    next = (*(*cur).pair).second.next as *mut ecs_component_record_t;
                    flecs_component_release(world, cur);
                }
            } else {
                if !(id as uint32_t as ecs_entity_t == EcsWildcard) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"ECS_PAIR_SECOND(id) == EcsWildcard\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        634 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_2: {
                    if id as uint32_t as ecs_entity_t == EcsWildcard {
                    } else {
                        __assert_fail(
                            b"(((uint32_t)(id))) == EcsWildcard\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            634 as ::core::ffi::c_uint,
                            b"void flecs_component_free(ecs_world_t *, ecs_component_record_t *)\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut cur_0: *mut ecs_component_record_t =
                    ::core::ptr::null_mut::<ecs_component_record_t>();
                let mut next_0: *mut ecs_component_record_t =
                    (*(*cr).pair).first.next as *mut ecs_component_record_t;
                loop {
                    cur_0 = next_0;
                    if cur_0.is_null() {
                        break;
                    }
                    flecs_component_assert_empty(cur_0);
                    next_0 = (*(*cur_0).pair).first.next as *mut ecs_component_record_t;
                    flecs_component_release(world, cur_0);
                }
            }
            ecs_log_pop_(2 as int32_t);
        }
    }
    flecs_component_fini_sparse(world, cr);
    if (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
        flecs_component_record_fini_dont_fragment(world, cr);
    }
    flecs_type_free(world, &raw mut (*cr).dont_fragment_with);
    (*world).info.id_delete_total += 1;
    (*world).info.pair_id_count = ((*world).info.pair_id_count as ::core::ffi::c_int
        - (id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong) as ::core::ffi::c_int)
        as int32_t;
    (*world).info.component_id_count = ((*world).info.component_id_count as ::core::ffi::c_int
        - ((*cr).type_info != NULL as *const ecs_type_info_t) as ::core::ffi::c_int)
        as int32_t;
    (*world).info.tag_id_count = ((*world).info.tag_id_count as ::core::ffi::c_int
        - ((*cr).type_info == NULL as *const ecs_type_info_t) as ::core::ffi::c_int)
        as int32_t;
    (*world).cr_flag_count = ((*world).cr_flag_count as ::core::ffi::c_int
        - ((id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
            && ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                == EcsFlag) as ::core::ffi::c_int) as int32_t;
    ecs_table_cache_fini(&raw mut (*cr).cache);
    if !(*cr).pair.is_null() {
        flecs_ordered_children_fini(world, cr);
        flecs_name_index_free((*(*cr).pair).name_index);
        ecs_vec_fini(
            &raw mut (*world).allocator,
            &raw mut (*(*cr).pair).reachable.ids,
            ::core::mem::size_of::<ecs_reachable_elem_t>() as ecs_size_t,
        );
        flecs_bfree_w_dbg_info(
            &raw mut (*world).allocators.pair_record,
            (*cr).pair as *mut ::core::ffi::c_void,
            b"ecs_pair_record_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let mut hash: ecs_id_t = flecs_component_hash(id);
    if hash >= FLECS_HI_ID_RECORD_ID as ecs_id_t {
        ecs_map_remove(
            &raw mut (*world).id_index_hi,
            hash as ecs_map_key_t as ecs_map_key_t,
        );
    } else {
        let ref mut fresh1 = *(*world).id_index_lo.offset(hash as isize);
        *fresh1 = ::core::ptr::null_mut::<ecs_component_record_t>();
    }
    ecs_os_api.free_.expect("non-null function pointer")((*cr).str_0 as *mut ::core::ffi::c_void);
    flecs_bfree_w_dbg_info(
        &raw mut (*world).allocators.component_record,
        cr as *mut ::core::ffi::c_void,
        b"ecs_component_record_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if ecs_should_log(1 as int32_t) {
        let mut id_str: *mut ::core::ffi::c_char = ecs_id_str(world, id);
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            691 as int32_t,
            b"#[green]component record#[normal] %s #[red]deleted\0" as *const u8
                as *const ::core::ffi::c_char,
            id_str,
        );
        ecs_os_api.free_.expect("non-null function pointer")(id_str as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn flecs_components_ensure(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
) -> *mut ecs_component_record_t {
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
    if cr.is_null() {
        cr = flecs_component_new(world, id);
    }
    return cr;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn flecs_components_get(
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
) -> *mut ecs_component_record_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            712 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                712 as ::core::ffi::c_uint,
                b"ecs_component_record_t *flecs_components_get(const ecs_world_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            712 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                712 as ::core::ffi::c_uint,
                b"ecs_component_record_t *flecs_components_get(const ecs_world_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if id < FLECS_HI_ID_RECORD_ID as ecs_id_t {
        return *(*world).id_index_lo.offset(id as isize);
    }
    let mut hash: ecs_id_t = flecs_component_hash(id);
    let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<ecs_component_record_t>();
    if hash >= FLECS_HI_ID_RECORD_ID as ecs_id_t {
        cr = ecs_map_get_deref_(
            &raw const (*world).id_index_hi,
            hash as ecs_map_key_t as ecs_map_key_t,
        ) as *mut ecs_component_record_t;
    } else {
        cr = *(*world).id_index_lo.offset(hash as isize);
    }
    return cr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_claim(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    (*cr).refcount += 1;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_release(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) -> int32_t {
    (*cr).refcount -= 1;
    let mut rc: int32_t = (*cr).refcount;
    if !(rc >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"rc >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            744 as int32_t,
            flecs_errstr(ecs_id_str(world, (*cr).id)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if rc >= 0 as int32_t {
        } else {
            __assert_fail(
                b"rc >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                744 as ::core::ffi::c_uint,
                b"int32_t flecs_component_release(ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if rc == 0 {
        flecs_component_free(world, cr);
    }
    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_release_tables(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) -> bool {
    let mut remaining: bool = false_0 != 0;
    let mut cache: *mut ecs_table_cache_t = &raw mut (*cr).cache;
    let mut i: int32_t = 0 as int32_t;
    while i < ecs_vec_count(&raw mut (*cache).records) {
        let mut elem: *mut ecs_table_cache_elem_t = ecs_vec_get(
            &raw mut (*cache).records,
            ::core::mem::size_of::<ecs_table_cache_elem_t>() as ecs_size_t,
            i,
        ) as *mut ecs_table_cache_elem_t;
        let mut table: *mut ecs_table_t = (*elem).table;
        if (*table).keep as ::core::ffi::c_int != 0 || ecs_table_count(table) != 0 {
            remaining = true_0 != 0;
            i += 1;
        } else {
            flecs_table_fini(world, table);
        }
    }
    return remaining;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_set_type_info(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut ti: *const ecs_type_info_t,
) -> bool {
    let mut is_wildcard: bool = ecs_id_is_wildcard((*cr).id);
    if !is_wildcard {
        if !ti.is_null() {
            if (*cr).type_info.is_null() {
                (*world).info.tag_id_count -= 1;
                (*world).info.component_id_count += 1;
            }
        } else if !(*cr).type_info.is_null() {
            (*world).info.tag_id_count += 1;
            (*world).info.component_id_count -= 1;
        }
    }
    let mut changed: bool = (*cr).type_info != ti;
    (*cr).type_info = ti;
    return changed;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_get_type_info(
    mut cr: *const ecs_component_record_t,
) -> *const ecs_type_info_t {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            807 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                807 as ::core::ffi::c_uint,
                b"const ecs_type_info_t *flecs_component_get_type_info(const ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*cr).type_info;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_get_sparse(
    mut cr: *const ecs_component_record_t,
) -> *mut ecs_sparse_t {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            814 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                814 as ::core::ffi::c_uint,
                b"ecs_sparse_t *flecs_component_get_sparse(const ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*cr).sparse as *mut ecs_sparse_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_dont_fragment_first(
    mut world: *const ecs_world_t,
) -> *mut ecs_component_record_t {
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    return (*world).cr_non_fragmenting_head;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_dont_fragment_next(
    mut cr: *const ecs_component_record_t,
) -> *mut ecs_component_record_t {
    if cr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            828 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                828 as ::core::ffi::c_uint,
                b"ecs_component_record_t *flecs_component_dont_fragment_next(const ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*cr).non_fragmenting.next as *mut ecs_component_record_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_name_index_ensure(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) -> *mut ecs_hashmap_t {
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            836 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*cr).pair.is_null() {
        } else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                836 as ::core::ffi::c_uint,
                b"ecs_hashmap_t *flecs_component_name_index_ensure(ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut map: *mut ecs_hashmap_t = (*(*cr).pair).name_index;
    if map.is_null() {
        (*(*cr).pair).name_index = flecs_name_index_new(&raw mut (*world).allocator);
        map = (*(*cr).pair).name_index;
    }
    return map;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_name_index_get(
    mut world: *const ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) -> *mut ecs_hashmap_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            849 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                849 as ::core::ffi::c_uint,
                b"ecs_hashmap_t *flecs_component_name_index_get(const ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            849 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                849 as ::core::ffi::c_uint,
                b"ecs_hashmap_t *flecs_component_name_index_get(const ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*(*cr).pair).name_index;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn flecs_component_get_table(
    mut cr: *const ecs_component_record_t,
    mut table: *const ecs_table_t,
) -> *const ecs_table_record_t {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            858 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                858 as ::core::ffi::c_uint,
                b"const ecs_table_record_t *flecs_component_get_table(const ecs_component_record_t *, const ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_table_cache_get(&raw const (*cr).cache, table) as *const ecs_table_record_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_components_init(mut world: *mut ecs_world_t) {
    (*world).cr_wildcard = flecs_components_ensure(world, EcsWildcard as ecs_id_t as ecs_id_t);
    (*world).cr_wildcard_wildcard = flecs_components_ensure(
        world,
        ECS_PAIR
            | ((EcsWildcard as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
    );
    (*world).cr_any = flecs_components_ensure(world, EcsAny as ecs_id_t as ecs_id_t);
    (*world).cr_isa_wildcard = flecs_components_ensure(
        world,
        ECS_PAIR
            | ((EcsIsA as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_components_fini(mut world: *mut ecs_world_t) {
    while (if !(&raw mut (*world).id_index_hi).is_null() {
        (*world).id_index_hi.count() as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) > 0 as ::core::ffi::c_int
    {
        let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*world).id_index_hi);
        ecs_map_next(&raw mut it);
        flecs_component_release(
            world,
            *it.res.offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void as *mut ecs_component_record_t,
        );
    }
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < FLECS_HI_ID_RECORD_ID as int32_t {
        let mut cr: *mut ecs_component_record_t = *(*world).id_index_lo.offset(i as isize);
        if !cr.is_null() {
            flecs_component_release(world, cr);
        }
        i += 1;
    }
    if !((if !(&raw mut (*world).id_index_hi).is_null() {
        (*world).id_index_hi.count() as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) == 0 as ::core::ffi::c_int)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_map_count(&world->id_index_hi) == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            895 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (if !(&raw mut (*world).id_index_hi).is_null() {
            (*world).id_index_hi.count() as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) == 0 as ::core::ffi::c_int
        {
        } else {
            __assert_fail(
                b"((&world->id_index_hi) ? (&world->id_index_hi)->count : 0) == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                895 as ::core::ffi::c_uint,
                b"void flecs_components_fini(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_map_fini(&raw mut (*world).id_index_hi);
    ecs_os_api.free_.expect("non-null function pointer")(
        (*world).id_index_lo as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_id_flags(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
) -> ecs_flags32_t {
    let mut cr_flags: ecs_flags32_t = flecs_component_get_flags(world, id);
    let mut extra_flags: ecs_flags32_t = 0 as ecs_flags32_t;
    if cr_flags & EcsIdOnInstantiateInherit as ecs_flags32_t != 0 {
        extra_flags = (extra_flags as ::core::ffi::c_uint | (EcsIdHasOnAdd | EcsIdHasOnRemove))
            as ecs_flags32_t;
    }
    return cr_flags | extra_flags;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_id_flags_get(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
) -> ecs_flags32_t {
    let mut result: ecs_flags32_t = flecs_id_flags(world, id);
    if id != EcsAny {
        result |= flecs_id_flags(world, EcsAny as ecs_id_t as ecs_id_t);
    }
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        let mut first: ecs_entity_t = ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t
            as ecs_entity_t;
        let mut second: ecs_entity_t = id as uint32_t as ecs_entity_t;
        if id
            != ECS_PAIR
                | ((first as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
        {
            result |= flecs_id_flags(
                world,
                ECS_PAIR
                    | ((first as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            );
        }
        if id
            != ECS_PAIR
                | ((EcsWildcard as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(second as uint32_t as ecs_id_t)
        {
            result |= flecs_id_flags(
                world,
                ECS_PAIR
                    | ((EcsWildcard as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(second as uint32_t as ecs_id_t),
            );
        }
        if id
            != ECS_PAIR
                | ((EcsWildcard as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
        {
            result |= flecs_id_flags(
                world,
                ECS_PAIR
                    | ((EcsWildcard as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            );
        }
        if first == EcsIsA {
            result = (result as ::core::ffi::c_uint | (EcsIdHasOnAdd | EcsIdHasOnRemove))
                as ecs_flags32_t;
        }
    } else if id != EcsWildcard {
        result |= flecs_id_flags(world, EcsWildcard as ecs_id_t as ecs_id_t);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_shrink(mut cr: *mut ecs_component_record_t) {
    ecs_map_reclaim(&raw mut (*cr).cache.index);
    let mut pr: *mut ecs_pair_record_t = (*cr).pair;
    if !pr.is_null() {
        if !(*pr).name_index.is_null() {
            ecs_map_reclaim(&raw mut (*(*pr).name_index).impl_0);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_delete_sparse(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            967 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                967 as ::core::ffi::c_uint,
                b"void flecs_component_delete_sparse(ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            968 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"cr->flags & (1u << 21)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                968 as ::core::ffi::c_uint,
                b"void flecs_component_delete_sparse(ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count((*cr).sparse as *const ecs_sparse_t);
    if count == 0 {
        return;
    }
    let mut entities: *const uint64_t = flecs_sparse_ids((*cr).sparse as *const ecs_sparse_t);
    let mut to_delete: *mut ecs_entity_t = ecs_os_api.malloc_.expect("non-null function pointer")(
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t * count as ecs_size_t as ecs_size_t,
    ) as *mut ecs_entity_t;
    memcpy(
        to_delete as *mut ::core::ffi::c_void,
        entities as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t)
            .wrapping_mul(count as size_t),
    );
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_delete(world, *to_delete.offset(i as isize));
        i += 1;
    }
    ecs_os_api.free_.expect("non-null function pointer")(to_delete as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_component_set_has_bases(
    mut cr: *mut ecs_component_record_t,
    mut has_bases: bool,
) {
    if has_bases {
        (*cr).flags = ((*cr).flags as ::core::ffi::c_uint | EcsIdHasBases) as ecs_flags32_t;
    } else if (*cr).flags & EcsIdMarkedForDelete as ecs_flags32_t == 0 {
        (*cr).flags = ((*cr).flags as ::core::ffi::c_uint & !EcsIdHasBases) as ecs_flags32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_components_on_isa_change(
    mut world: *mut ecs_world_t,
    mut table: *const ecs_table_t,
    mut entities: *const ecs_entity_t,
    mut count: int32_t,
    mut has_bases: bool,
) {
    let mut check_unused: bool = (*world).flags
        & (EcsWorldInit as ecs_flags32_t
            | EcsWorldFini as ecs_flags32_t
            | EcsWorldQuit as ecs_flags32_t)
        == 0
        && (*table).flags & EcsTableMarkedForDelete as ecs_flags32_t == 0;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut component: ecs_entity_t = *entities.offset(i as isize);
        let mut r: *mut ecs_record_t = flecs_entities_get(world, component);
        if r.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1014 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !r.is_null() {
            } else {
                __assert_fail(
                    b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1014 as ::core::ffi::c_uint,
                    b"void flecs_components_on_isa_change(ecs_world_t *, const ecs_table_t *, const ecs_entity_t *, int32_t, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*r).row & EcsEntityIsId as uint32_t == 0) {
            if check_unused {
                flecs_assert_relation_unused(world, component, EcsIsA);
            }
            let mut cr: *mut ecs_component_record_t =
                flecs_components_get(world, component as ecs_id_t as ecs_id_t);
            if !cr.is_null() {
                flecs_component_set_has_bases(cr, has_bases);
            }
            cr = flecs_components_get(
                world,
                ECS_PAIR
                    | ((component as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            );
            if !cr.is_null() {
                loop {
                    flecs_component_set_has_bases(cr, has_bases);
                    cr = flecs_component_first_next(cr);
                    if cr.is_null() {
                        break;
                    }
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_first_next(
    mut cr: *mut ecs_component_record_t,
) -> *mut ecs_component_record_t {
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1040 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*cr).pair.is_null() {
        } else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1040 as ::core::ffi::c_uint,
                b"ecs_component_record_t *flecs_component_first_next(ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*(*cr).pair).first.next as *mut ecs_component_record_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_second_next(
    mut cr: *mut ecs_component_record_t,
) -> *mut ecs_component_record_t {
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1047 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*cr).pair.is_null() {
        } else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1047 as ::core::ffi::c_uint,
                b"ecs_component_record_t *flecs_component_second_next(ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*(*cr).pair).second.next as *mut ecs_component_record_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_trav_next(
    mut cr: *mut ecs_component_record_t,
) -> *mut ecs_component_record_t {
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1054 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*cr).pair.is_null() {
        } else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1054 as ::core::ffi::c_uint,
                b"ecs_component_record_t *flecs_component_trav_next(ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*(*cr).pair).trav.next as *mut ecs_component_record_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_components_next(
    mut world: *const ecs_world_t,
    mut it: *mut ecs_components_iter_t,
) -> *mut ecs_component_record_t {
    if !(*it).hi {
        while (*it).lo < FLECS_HI_ID_RECORD_ID as int32_t {
            let fresh2 = (*it).lo;
            (*it).lo = (*it).lo + 1;
            let mut cur: *mut ecs_component_record_t =
                *(*world).id_index_lo.offset(fresh2 as isize);
            if !cur.is_null() {
                return cur;
            }
        }
        (*it).hi = true_0 != 0;
        (*it).map_it = ecs_map_iter(&raw const (*world).id_index_hi);
    }
    if !ecs_map_next(&raw mut (*it).map_it) {
        return ::core::ptr::null_mut::<ecs_component_record_t>();
    }
    return *(*it).map_it.res.offset(1 as ::core::ffi::c_int as isize) as uintptr_t
        as *mut ::core::ffi::c_void as *mut ecs_component_record_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_iter(
    mut cr: *const ecs_component_record_t,
    mut iter_out: *mut ecs_table_cache_iter_t,
) -> bool {
    return flecs_table_cache_iter(
        &raw const (*cr).cache,
        iter_out,
        EcsTableEmpty as ecs_flags32_t | EcsTableNotEmpty as ecs_flags32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_next(
    mut iter: *mut ecs_table_cache_iter_t,
) -> *const ecs_table_record_t {
    let mut elem: *const ecs_table_cache_elem_t = flecs_table_cache_next(iter);
    return if !elem.is_null() {
        (*elem).tr
    } else {
        ::core::ptr::null_mut::<ecs_table_record_t>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_get_id(mut cr: *const ecs_component_record_t) -> ecs_id_t {
    if cr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1098 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1098 as ::core::ffi::c_uint,
                b"ecs_id_t flecs_component_get_id(const ecs_component_record_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*cr).id;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn flecs_component_get_childof_depth(
    mut cr: *const ecs_component_record_t,
) -> int32_t {
    if !((*cr).id as ::core::ffi::c_ulonglong
        & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || (*cr).id as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"ECS_IS_PAIR(cr->id)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1105 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*cr).id as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || (*cr).id as ::core::ffi::c_ulonglong
                & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
        } else {
            __assert_fail(
                b"((((cr->id) & (0xFFull << 60)) == ECS_PAIR) || (((cr->id) & (0xFFull << 60)) == ECS_VALUE_PAIR))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1105 as ::core::ffi::c_uint,
                b"int32_t flecs_component_get_childof_depth(const ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((((*cr).id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
        == EcsChildOf)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"ECS_PAIR_FIRST(cr->id) == EcsChildOf\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1106 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (((*cr).id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
            == EcsChildOf
        {
        } else {
            __assert_fail(
                b"(((uint32_t)((cr->id & (~(0xFFull << 60))) >> 32))) == EcsChildOf\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1106 as ::core::ffi::c_uint,
                b"int32_t flecs_component_get_childof_depth(const ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1107 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(*cr).pair.is_null() {
        } else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1107 as ::core::ffi::c_uint,
                b"int32_t flecs_component_get_childof_depth(const ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*(*cr).pair).depth;
}
unsafe extern "C" fn flecs_entities_update_childof_depth(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    let mut depth: int32_t = (*(*cr).pair).depth;
    if (*cr).flags & EcsIdOrderedChildren as ecs_flags32_t != 0 {
        let mut entities: *mut ecs_entity_t =
            ecs_vec_first(&raw mut (*(*cr).pair).ordered_children) as *mut ecs_entity_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw mut (*(*cr).pair).ordered_children);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut tgt: ecs_entity_t = *entities.offset(i as isize);
            let mut r: *mut ecs_record_t = flecs_entities_get(world, tgt);
            if r.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1123 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !r.is_null() {
                } else {
                    __assert_fail(
                        b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1123 as ::core::ffi::c_uint,
                        b"void flecs_entities_update_childof_depth(ecs_world_t *, ecs_component_record_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if (*(*r).table).flags & EcsTableHasParent as ecs_flags32_t != 0 {
                ecs_add_id(
                    ecs_get_stage(world, 0 as int32_t),
                    tgt,
                    ECS_VALUE_PAIR
                        | ((EcsParentDepth as ecs_id_t) << 32 as ::core::ffi::c_int)
                            .wrapping_add(depth as uint32_t as ecs_id_t),
                );
            }
            if !((*r).row & EcsEntityIsTraversable as uint32_t == 0) {
                let mut tgt_cr: *mut ecs_component_record_t = flecs_components_get(
                    world,
                    ECS_PAIR
                        | ((EcsChildOf as ecs_id_t) << 32 as ::core::ffi::c_int)
                            .wrapping_add(tgt as uint32_t as ecs_id_t),
                );
                if !tgt_cr.is_null() {
                    flecs_component_update_childof_w_depth(world, tgt_cr, depth + 1 as int32_t);
                }
            }
            i += 1;
        }
        return;
    }
    let mut it: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
        elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        remaining: 0,
        cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        flags: 0,
    };
    flecs_component_iter(cr, &raw mut it);
    let mut tr: *const ecs_table_record_t = ::core::ptr::null::<ecs_table_record_t>();
    loop {
        tr = flecs_component_next(&raw mut it);
        if tr.is_null() {
            break;
        }
        let mut table: *mut ecs_table_t = (*tr).hdr.table;
        if (*table).flags & EcsTableHasTraversable as ecs_flags32_t == 0 {
            continue;
        }
        let mut entities_0: *const ecs_entity_t = ecs_table_entities(table);
        let mut i_0: int32_t = 0;
        let mut count_0: int32_t = ecs_table_count(table);
        i_0 = 0 as ::core::ffi::c_int as int32_t;
        while i_0 < count_0 {
            let mut tgt_0: ecs_entity_t = *entities_0.offset(i_0 as isize);
            let mut tgt_cr_0: *mut ecs_component_record_t = flecs_components_get(
                world,
                ECS_PAIR
                    | ((EcsChildOf as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(tgt_0 as uint32_t as ecs_id_t),
            );
            if !tgt_cr_0.is_null() {
                flecs_component_update_childof_w_depth(world, tgt_cr_0, depth + 1 as int32_t);
            }
            i_0 += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_update_childof_w_depth(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut depth: int32_t,
) {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1171 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1171 as ::core::ffi::c_uint,
                b"void flecs_component_update_childof_w_depth(ecs_world_t *, ecs_component_record_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut pair: *mut ecs_pair_record_t = (*cr).pair;
    if pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1173 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !pair.is_null() {
        } else {
            __assert_fail(
                b"pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1173 as ::core::ffi::c_uint,
                b"void flecs_component_update_childof_w_depth(ecs_world_t *, ecs_component_record_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(depth < 128 as int32_t + 1 as int32_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"depth < (FLECS_DAG_DEPTH_MAX + 1)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1175 as int32_t,
            b"possible cycle detected in ChildOf/Parent hierarchy\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if depth < 128 as int32_t + 1 as int32_t {
        } else {
            __assert_fail(
                b"depth < (128 + 1)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1175 as ::core::ffi::c_uint,
                b"void flecs_component_update_childof_w_depth(ecs_world_t *, ecs_component_record_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & EcsIdMarkedForDelete as ecs_flags32_t != 0 {
        return;
    }
    if depth != (*pair).depth {
        (*pair).depth = depth;
        flecs_entities_update_childof_depth(world, cr);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_update_childof_depth(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut tgt: ecs_entity_t,
    mut tgt_r: *const ecs_record_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1194 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1194 as ::core::ffi::c_uint,
                b"void flecs_component_update_childof_depth(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, const ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1195 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1195 as ::core::ffi::c_uint,
                b"void flecs_component_update_childof_depth(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, const ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1196 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(*cr).pair.is_null() {
        } else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1196 as ::core::ffi::c_uint,
                b"void flecs_component_update_childof_depth(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, const ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*cr).id as uint32_t == tgt as uint32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ECS_PAIR_SECOND(cr->id) == (uint32_t)tgt\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1198 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*cr).id as uint32_t == tgt as uint32_t {
        } else {
            __assert_fail(
                b"(((uint32_t)(cr->id))) == (uint32_t)tgt\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1198 as ::core::ffi::c_uint,
                b"void flecs_component_update_childof_depth(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, const ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & EcsIdMarkedForDelete as ecs_flags32_t != 0 {
        return;
    }
    let mut new_depth: int32_t = 0;
    if tgt != 0 {
        let mut tgt_table: *mut ecs_table_t = (*tgt_r).table;
        if (*tgt_table).flags & EcsTableHasChildOf as ecs_flags32_t != 0 {
            let mut tgt_childof_pr: *mut ecs_pair_record_t =
                flecs_table_get_childof_pr(world, tgt_table);
            new_depth = (*tgt_childof_pr).depth + 1 as int32_t;
        } else if (*tgt_table).flags & EcsTableHasParent as ecs_flags32_t != 0 {
            let mut column: int32_t = *(*tgt_table)
                .component_map
                .offset(FLECS_IDEcsParentID_ as isize)
                as int32_t;
            if !(column > 0 as int32_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"column > 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1213 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if column > 0 as int32_t {
                } else {
                    __assert_fail(
                        b"column > 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1213 as ::core::ffi::c_uint,
                        b"void flecs_component_update_childof_depth(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, const ecs_record_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut data: *mut EcsParent = (*(*tgt_table)
                .data
                .columns
                .offset((column - 1 as int32_t) as isize))
            .data as *mut EcsParent;
            let mut parent: ecs_entity_t =
                (*data.offset(((*tgt_r).row & 0x7ffffff as uint32_t) as int32_t as isize)).value;
            let mut cr_parent: *mut ecs_component_record_t = flecs_components_get(
                world,
                ECS_PAIR
                    | ((EcsChildOf as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(parent as uint32_t as ecs_id_t),
            );
            if cr_parent.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"cr_parent != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1219 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if !cr_parent.is_null() {
                } else {
                    __assert_fail(
                        b"cr_parent != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1219 as ::core::ffi::c_uint,
                        b"void flecs_component_update_childof_depth(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, const ecs_record_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if (*cr_parent).pair.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"cr_parent->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1220 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if !(*cr_parent).pair.is_null() {
                } else {
                    __assert_fail(
                        b"cr_parent->pair != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/component_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1220 as ::core::ffi::c_uint,
                        b"void flecs_component_update_childof_depth(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, const ecs_record_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            new_depth = (*(*cr_parent).pair).depth + 1 as int32_t;
        } else {
            new_depth = 1 as ::core::ffi::c_int as int32_t;
        }
    } else {
        new_depth = 0 as ::core::ffi::c_int as int32_t;
    }
    flecs_component_update_childof_w_depth(world, cr, new_depth);
}

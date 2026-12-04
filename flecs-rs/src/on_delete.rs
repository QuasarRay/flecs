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
    fn ecs_vec_clear(vec: *mut ecs_vec_t);
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_remove_last(vec: *mut ecs_vec_t);
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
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
    fn ecs_map_remove(map: *mut ecs_map_t, key: ecs_map_key_t) -> ecs_map_val_t;
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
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
    static EcsChildOf: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsOnDelete: ecs_entity_t;
    static EcsRemove: ecs_entity_t;
    static EcsDelete: ecs_entity_t;
    static EcsPanic: ecs_entity_t;
    fn ecs_is_stage(world: *const ecs_world_t) -> bool;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_remove_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_table(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_table_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_id_match(component: ecs_id_t, pattern: ecs_id_t) -> bool;
    fn ecs_id_is_pair(component: ecs_id_t) -> bool;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
    fn ecs_search_offset(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        offset: int32_t,
        component: ecs_id_t,
        component_out: *mut ecs_id_t,
    ) -> int32_t;
    fn ecs_log_push_(level: int32_t);
    fn ecs_log_pop_(level: int32_t);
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
    fn flecs_entity_index_get_any(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> *mut ecs_record_t;
    fn flecs_entity_index_remove(index: *mut ecs_entity_index_t, entity: uint64_t);
    fn flecs_table_cache_iter(
        cache: *const ecs_table_cache_t,
        out: *mut ecs_table_cache_iter_t,
        empty_flags: ecs_flags32_t,
    ) -> bool;
    fn flecs_table_cache_next(
        it: *mut ecs_table_cache_iter_t,
    ) -> *const ecs_table_cache_elem_t;
    fn flecs_component_claim(world: *mut ecs_world_t, cr: *mut ecs_component_record_t);
    fn flecs_component_release(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
    ) -> int32_t;
    fn flecs_component_release_tables(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
    ) -> bool;
    fn flecs_components_on_isa_change(
        world: *mut ecs_world_t,
        table: *const ecs_table_t,
        entities: *const ecs_entity_t,
        count: int32_t,
        has_bases: bool,
    );
    fn flecs_component_first_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_second_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_delete_sparse(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
    );
    fn flecs_table_find_or_create(
        world: *mut ecs_world_t,
        type_0: *mut ecs_type_t,
    ) -> *mut ecs_table_t;
    fn flecs_table_delete(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        index: int32_t,
        destruct: bool,
    );
    fn flecs_table_clear_entities(world: *mut ecs_world_t, table: *mut ecs_table_t);
    fn flecs_table_merge(
        world: *mut ecs_world_t,
        new_table: *mut ecs_table_t,
        old_table: *mut ecs_table_t,
    );
    fn flecs_non_fragmenting_childof_count(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
        table: *const ecs_table_t,
        count: int32_t,
    );
    fn flecs_actions_delete_tree(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        diff: *const ecs_table_diff_t,
    );
    fn flecs_actions_move_remove(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        other_table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        diff: *const ecs_table_diff_t,
    );
    fn flecs_defer_on_delete_action(
        stage: *mut ecs_stage_t,
        deferred: bool,
        id: ecs_id_t,
        action: ecs_entity_t,
        force_delete: bool,
    ) -> bool;
    fn flecs_entity_remove_non_fragmenting(
        world: *mut ecs_world_t,
        e: ecs_entity_t,
        r: *mut ecs_record_t,
    );
    fn flecs_tree_spawner_fini(world: *mut ecs_world_t, parent: ecs_entity_t);
    fn flecs_emit_propagate_invalidate_tables(
        world: *mut ecs_world_t,
        tgt_cr: *mut ecs_component_record_t,
    );
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_type_info_free(world: *mut ecs_world_t, component: ecs_entity_t);
    fn flecs_component_is_delete_locked(
        world: *mut ecs_world_t,
        component: ecs_id_t,
    ) -> bool;
    static EcsFlag: ecs_entity_t;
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
pub struct ecs_record_t {
    pub table: *mut ecs_table_t,
    pub row: uint32_t,
    pub dense: int32_t,
}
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
pub struct ecs_marked_id_t {
    pub cr: *mut ecs_component_record_t,
    pub id: ecs_id_t,
    pub action: ecs_entity_t,
    pub delete_id: bool,
}
pub const EcsWorldQuit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_int;
pub const EcsEntityIsId: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const EcsEntityIsTarget: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
pub const EcsIdOnDeleteRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIdOnDeleteDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIdOnDeletePanic: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsIdOnDeleteMask: ::core::ffi::c_uint = EcsIdOnDeletePanic
    | EcsIdOnDeleteRemove | EcsIdOnDeleteDelete;
pub const EcsIdOnDeleteTargetDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_int;
pub const EcsIdOnDeleteTargetPanic: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsIdMatchDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 23 as ::core::ffi::c_int;
pub const EcsIdOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_int;
pub const EcsIdPrefabChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_int;
pub const EcsIdMarkedForDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
pub const EcsTableIsPrefab: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsTableHasIsA: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const EcsTableHasParent: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsTableHasOnRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_uint;
pub const EcsTableHasSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_uint;
pub const EcsTableHasOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_uint;
pub const EcsTableEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_uint;
pub const EcsTableEdgeReparent: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 28 as ::core::ffi::c_uint;
pub const EcsTableMarkedForDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 29 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const EcsTableHasUpNotify: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_uint;
pub const EcsTableRemoveEdgeFlags: ::core::ffi::c_uint = EcsTableHasOnRemove
    | EcsTableHasSparse | EcsTableHasOrderedChildren | EcsTableHasUpNotify;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ROW_MASK: ::core::ffi::c_uint = 0x7ffffff as ::core::ffi::c_uint;
pub const ECS_ROW_FLAGS_MASK: ::core::ffi::c_uint = !ECS_ROW_MASK;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn flecs_component_has_non_fragmenting_childof(
    mut cr: *const ecs_component_record_t,
) -> bool {
    return (*cr).flags & EcsIdOrderedChildren as ecs_flags32_t != 0
        && (*(*cr).pair).non_fragmenting_child_count != 0;
}
unsafe extern "C" fn flecs_marked_id_push(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut action: ecs_entity_t,
    mut delete_id: bool,
) {
    let mut m: *mut ecs_marked_id_t = ecs_vec_append(
        &raw mut (*world).allocator,
        &raw mut (*world).store.marked_ids,
        ::core::mem::size_of::<ecs_marked_id_t>() as ecs_size_t,
    ) as *mut ecs_marked_id_t;
    (*m).cr = cr;
    (*m).id = (*cr).id;
    (*m).action = action;
    (*m).delete_id = delete_id;
    (*cr).flags = ((*cr).flags as ::core::ffi::c_uint | EcsIdMarkedForDelete)
        as ecs_flags32_t;
    flecs_component_claim(world, cr);
}
unsafe extern "C" fn flecs_id_mark_for_delete(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut force_delete: bool,
) {
    let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    cr = flecs_components_get(world, e as ecs_id_t);
    if !cr.is_null() {
        flecs_component_mark_for_delete(
            world,
            cr,
            [
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsRemove,
                EcsDelete,
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsPanic,
            ][((*cr).flags & EcsIdOnDeleteMask as ecs_flags32_t) as usize],
            true_0 != 0,
            force_delete,
        );
    }
    cr = flecs_components_get(
        world,
        ECS_PAIR
            | (e << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
    );
    if !cr.is_null() {
        flecs_component_mark_for_delete(
            world,
            cr,
            [
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsRemove,
                EcsDelete,
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsPanic,
            ][((*cr).flags & EcsIdOnDeleteMask as ecs_flags32_t) as usize],
            true_0 != 0,
            force_delete,
        );
    }
}
unsafe extern "C" fn flecs_target_mark_for_delete(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut force_delete: bool,
) {
    let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    let mut r: *mut ecs_record_t = flecs_entities_get(world, e);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            58 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !r.is_null() {} else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                58 as ::core::ffi::c_uint,
                b"void flecs_target_mark_for_delete(ecs_world_t *, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut flags: ecs_flags32_t = (*r).row as ecs_flags32_t
        & ECS_ROW_FLAGS_MASK as ecs_flags32_t;
    if flags & (EcsEntityIsId as ecs_flags32_t | EcsEntityIsTarget as ecs_flags32_t) == 0
    {
        return;
    }
    if flags & EcsEntityIsId as ecs_flags32_t != 0 {
        flecs_id_mark_for_delete(world, e, force_delete);
    }
    if flags & EcsEntityIsTarget as ecs_flags32_t != 0 {
        cr = flecs_components_get(
            world,
            ECS_PAIR
                | (EcsWildcard << 32 as ::core::ffi::c_int)
                    .wrapping_add(e as uint32_t as ecs_id_t),
        );
        if !cr.is_null() {
            flecs_component_mark_for_delete(
                world,
                cr,
                [
                    0 as ::core::ffi::c_int as ecs_entity_t,
                    EcsRemove,
                    EcsDelete,
                    0 as ::core::ffi::c_int as ecs_entity_t,
                    EcsPanic,
                ][((*cr).flags >> 3 as ::core::ffi::c_int
                    & EcsIdOnDeleteMask as ecs_flags32_t) as usize],
                true_0 != 0,
                force_delete,
            );
        }
        if (*world).cr_flag_count != 0 {
            cr = flecs_components_get(
                world,
                ECS_PAIR
                    | (EcsFlag << 32 as ::core::ffi::c_int)
                        .wrapping_add(e as uint32_t as ecs_id_t),
            );
            if !cr.is_null() {
                flecs_component_mark_for_delete(
                    world,
                    cr,
                    [
                        0 as ::core::ffi::c_int as ecs_entity_t,
                        EcsRemove,
                        EcsDelete,
                        0 as ::core::ffi::c_int as ecs_entity_t,
                        EcsPanic,
                    ][((*cr).flags >> 3 as ::core::ffi::c_int
                        & EcsIdOnDeleteMask as ecs_flags32_t) as usize],
                    true_0 != 0,
                    force_delete,
                );
            }
        }
    }
}
unsafe extern "C" fn flecs_targets_mark_for_delete(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut force_delete: bool,
) {
    let mut entities: *const ecs_entity_t = ecs_table_entities(table);
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_table_count(table);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_target_mark_for_delete(world, *entities.offset(i as isize), force_delete);
        i += 1;
    }
}
unsafe extern "C" fn flecs_id_is_delete_target(
    mut id: ecs_id_t,
    mut action: ecs_entity_t,
) -> bool {
    if action == 0 && ecs_id_is_pair(id) as ::core::ffi::c_int != 0
        && ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard
    {
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_get_delete_action(
    mut table: *mut ecs_table_t,
    mut tr: *const ecs_table_record_t,
    mut action: ecs_entity_t,
    mut delete_target: bool,
) -> ecs_entity_t {
    let mut result: ecs_entity_t = action;
    if result == 0 && delete_target as ::core::ffi::c_int != 0 {
        let mut cr: *mut ecs_component_record_t = (*tr).hdr.cr
            as *mut ecs_component_record_t;
        let mut id: ecs_id_t = (*cr).id;
        let mut i: int32_t = (*tr).index as int32_t;
        let mut count: int32_t = (*tr).count as int32_t;
        loop {
            let mut type_0: *mut ecs_type_t = &raw mut (*table).type_0;
            let mut trr: *mut ecs_table_record_t = (*(*table)._)
                .records
                .offset(i as isize) as *mut ecs_table_record_t;
            let mut crr: *mut ecs_component_record_t = (*trr).hdr.cr
                as *mut ecs_component_record_t;
            result = [
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsRemove,
                EcsDelete,
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsPanic,
            ][((*crr).flags >> 3 as ::core::ffi::c_int
                & EcsIdOnDeleteMask as ecs_flags32_t) as usize];
            if result == EcsDelete {
                break;
            }
            if count > 1 as int32_t {
                i += 1;
                while i < (*type_0).count {
                    if ecs_id_match(*(*type_0).array.offset(i as isize), id) {
                        break;
                    }
                    i += 1;
                }
                if !(i < (*type_0).count) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"i < type->count\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        146 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if i < (*type_0).count {} else {
                        __assert_fail(
                            b"i < type->count\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/on_delete.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            146 as ::core::ffi::c_uint,
                            b"ecs_entity_t flecs_get_delete_action(ecs_table_t *, const ecs_table_record_t *, ecs_entity_t, _Bool)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
            }
            count -= 1;
            if !(count != 0) {
                break;
            }
        }
    }
    return result;
}
unsafe extern "C" fn flecs_simple_delete(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut r: *mut ecs_record_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            159 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                159 as ::core::ffi::c_uint,
                b"void flecs_simple_delete(ecs_world_t *, ecs_entity_t, ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            160 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                160 as ::core::ffi::c_uint,
                b"void flecs_simple_delete(ecs_world_t *, ecs_entity_t, ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            161 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !r.is_null() {} else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                161 as ::core::ffi::c_uint,
                b"void flecs_simple_delete(ecs_world_t *, ecs_entity_t, ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_has_id(
        world,
        entity,
        ECS_PAIR
            | (EcsOnDelete << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsPanic as uint32_t as ecs_id_t),
    ) {
        ecs_assert_log_(
            3 as int32_t,
            b"!ecs_has_pair(world, entity, EcsOnDelete, EcsPanic)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            166 as int32_t,
            b"cannot delete entity '%s' with (OnDelete, Panic) trait\0" as *const u8
                as *const ::core::ffi::c_char,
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
    '_c2rust_label_2: {
        if !ecs_has_id(
            world,
            entity,
            ECS_PAIR
                | (EcsOnDelete << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsPanic as uint32_t as ecs_id_t),
        ) {} else {
            __assert_fail(
                b"!ecs_has_id(world, entity, (ECS_PAIR | ((((uint64_t)(EcsOnDelete)) << 32) + ((uint32_t)(EcsPanic)))))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                166 as ::core::ffi::c_uint,
                b"void flecs_simple_delete(ecs_world_t *, ecs_entity_t, ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*world).flags & (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int != 0
        || !flecs_component_is_delete_locked(world, entity as ecs_id_t))
    {
        ecs_assert_log_(
            1 as int32_t,
            b"(world->flags & EcsWorldQuit) || !flecs_component_is_delete_locked(world, entity)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            175 as int32_t,
            b"cannot delete '%s' as it is still in use by queries\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*world).flags & (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int != 0
            || !flecs_component_is_delete_locked(world, entity as ecs_id_t)
        {} else {
            __assert_fail(
                b"(world->flags & (1u << 3)) || !flecs_component_is_delete_locked(world, entity)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                175 as ::core::ffi::c_uint,
                b"void flecs_simple_delete(ecs_world_t *, ecs_entity_t, ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            178 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                178 as ::core::ffi::c_uint,
                b"void flecs_simple_delete(ecs_world_t *, ecs_entity_t, ecs_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: (*table).type_0,
        added_flags: 0,
        removed_flags: (*table).flags & EcsTableRemoveEdgeFlags as ecs_flags32_t,
    };
    flecs_actions_delete_tree(
        world,
        table,
        ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        1 as int32_t,
        &raw mut diff,
    );
    flecs_entity_remove_non_fragmenting(world, entity, r);
    flecs_table_delete(
        world,
        table,
        ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        true_0 != 0,
    );
    flecs_entity_index_remove(&raw mut (*world).store.entity_index, entity as uint64_t);
}
unsafe extern "C" fn flecs_is_childof_tgt_only(
    mut cr: *const ecs_component_record_t,
) -> bool {
    let mut pr: *mut ecs_pair_record_t = (*cr).pair;
    if !(*pr).second.next.is_null() {
        return false_0 != 0;
    }
    if (((*(*pr).second.prev).id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t != EcsWildcard
    {
        return false_0 != 0;
    }
    if ecs_vec_count(&raw const (*cr).cache.records) != 0 {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_component_delete_non_fragmenting_childof(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut force_delete: bool,
    mut release_tgt: bool,
) {
    if force_delete {
        flecs_tree_spawner_fini(world, (*cr).id as uint32_t as ecs_entity_t);
    }
    (*cr).flags = ((*cr).flags as ::core::ffi::c_uint | EcsIdMarkedForDelete)
        as ecs_flags32_t;
    let mut pr: *mut ecs_pair_record_t = (*cr).pair;
    let mut children: *mut ecs_vec_t = &raw mut (*pr).ordered_children;
    let mut count: int32_t = 0;
    loop {
        count = ecs_vec_count(children);
        if !(count != 0) {
            break;
        }
        let mut e: ecs_entity_t = *(ecs_vec_get(
            children,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
            count - 1 as int32_t,
        ) as *mut ecs_entity_t)
            .offset(0 as ::core::ffi::c_int as isize);
        ecs_vec_remove_last(children);
        if (*cr).flags & EcsIdPrefabChildren as ecs_flags32_t != 0 {
            ecs_map_remove(&raw mut (*world).prefab_child_indices, e as ecs_map_key_t);
        }
        if !ecs_is_alive(world, e) {
            ecs_assert_log_(
                7 as int32_t,
                b"ecs_is_alive(world, e)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                241 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if ecs_is_alive(world, e) {} else {
                __assert_fail(
                    b"ecs_is_alive(world, e)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    241 as ::core::ffi::c_uint,
                    b"void flecs_component_delete_non_fragmenting_childof(ecs_world_t *, ecs_component_record_t *, _Bool, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut r: *mut ecs_record_t = flecs_entity_index_get_any(
            &raw mut (*world).store.entity_index,
            e as uint64_t,
        );
        if r.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                244 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !r.is_null() {} else {
                __assert_fail(
                    b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    244 as ::core::ffi::c_uint,
                    b"void flecs_component_delete_non_fragmenting_childof(ecs_world_t *, ecs_component_record_t *, _Bool, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut is_target: bool = (*r).row & EcsEntityIsTarget as uint32_t
            != 0 as uint32_t;
        if (*r).row & EcsEntityIsId as uint32_t != 0 {
            flecs_id_mark_for_delete(world, e, force_delete);
        }
        if is_target {
            let mut child_cr: *mut ecs_component_record_t = flecs_components_get(
                world,
                ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(e as uint32_t as ecs_id_t),
            );
            if !child_cr.is_null()
                && (*child_cr).flags & EcsIdMarkedForDelete as ecs_flags32_t == 0
                && flecs_component_has_non_fragmenting_childof(child_cr)
                    as ::core::ffi::c_int != 0
            {
                let mut tgt_only: bool = flecs_is_childof_tgt_only(child_cr);
                flecs_component_delete_non_fragmenting_childof(
                    world,
                    child_cr,
                    force_delete,
                    tgt_only,
                );
                if !tgt_only {
                    flecs_target_mark_for_delete(world, e, force_delete);
                }
            } else {
                flecs_target_mark_for_delete(world, e, force_delete);
            }
        }
        if (*(*r).table).flags & EcsTableHasParent as ecs_flags32_t != 0 {
            flecs_non_fragmenting_childof_count(world, cr, (*r).table, -(1 as int32_t));
        }
        flecs_simple_delete(world, e, r);
        if is_target {
            let mut tgt_cr: *mut ecs_component_record_t = flecs_components_get(
                world,
                ECS_PAIR
                    | (EcsWildcard << 32 as ::core::ffi::c_int)
                        .wrapping_add(e as uint32_t as ecs_id_t),
            );
            if !tgt_cr.is_null() {
                flecs_emit_propagate_invalidate_tables(world, tgt_cr);
            }
        }
    }
    if release_tgt {
        let mut tgt_wc: *mut ecs_component_record_t = (*pr).second.prev
            as *mut ecs_component_record_t;
        if !((((*tgt_wc).id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_PAIR_FIRST(tgt_wc->id) == EcsWildcard\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                288 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (((*tgt_wc).id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard
            {} else {
                __assert_fail(
                    b"(((uint32_t)((tgt_wc->id & (~(0xFFull << 60))) >> 32))) == EcsWildcard\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    288 as ::core::ffi::c_uint,
                    b"void flecs_component_delete_non_fragmenting_childof(ecs_world_t *, ecs_component_record_t *, _Bool, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_component_release(world, tgt_wc);
    }
}
unsafe extern "C" fn flecs_component_mark_non_fragmenting_childof(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut force_delete: bool,
) -> bool {
    if (*world).non_fragmenting_child_count == 0 {
        return false_0 != 0;
    }
    let mut tgt: ecs_entity_t = (*cr).id as uint32_t as ecs_entity_t;
    let mut childof_cr: *mut ecs_component_record_t = flecs_components_get(
        world,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(tgt as uint32_t as ecs_id_t),
    );
    if childof_cr.is_null()
        || (*childof_cr).flags & EcsIdMarkedForDelete as ecs_flags32_t != 0
        || !flecs_component_has_non_fragmenting_childof(childof_cr)
    {
        return false_0 != 0;
    }
    if flecs_is_childof_tgt_only(childof_cr) {
        flecs_component_delete_non_fragmenting_childof(
            world,
            childof_cr,
            force_delete,
            true_0 != 0,
        );
        return true_0 != 0;
    }
    (*childof_cr).flags = ((*childof_cr).flags as ::core::ffi::c_uint
        | EcsIdMarkedForDelete) as ecs_flags32_t;
    if force_delete {
        flecs_tree_spawner_fini(world, tgt);
    }
    flecs_marked_id_push(world, childof_cr, EcsDelete, true_0 != 0);
    let mut pr: *mut ecs_pair_record_t = (*childof_cr).pair;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*pr).ordered_children);
    let mut children: *mut ecs_entity_t = ecs_vec_first(&raw mut (*pr).ordered_children)
        as *mut ecs_entity_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut e: ecs_entity_t = *children.offset(i as isize);
        let mut tgt_cr: *mut ecs_component_record_t = flecs_components_get(
            world,
            ECS_PAIR
                | (EcsWildcard << 32 as ::core::ffi::c_int)
                    .wrapping_add(e as uint32_t as ecs_id_t),
        );
        if !tgt_cr.is_null() {
            flecs_component_mark_for_delete(
                world,
                tgt_cr,
                0 as ecs_entity_t,
                true_0 != 0,
                force_delete,
            );
        }
        i += 1;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_component_mark_for_delete(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut action: ecs_entity_t,
    mut delete_id: bool,
    mut force_delete: bool,
) {
    if (*cr).flags & EcsIdMarkedForDelete as ecs_flags32_t != 0 {
        return;
    }
    flecs_marked_id_push(world, cr, action, delete_id);
    let mut id: ecs_id_t = (*cr).id;
    let mut delete_target: bool = flecs_id_is_delete_target(id, action);
    if delete_target {
        if flecs_component_mark_non_fragmenting_childof(world, cr, force_delete) {
            return;
        }
    }
    let mut it: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
        elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        remaining: 0,
        cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        flags: 0,
    };
    if flecs_table_cache_iter(
        &raw mut (*cr).cache,
        &raw mut it,
        EcsTableNotEmpty as ecs_flags32_t,
    ) {
        let mut elem: *const ecs_table_cache_elem_t = ::core::ptr::null::<
            ecs_table_cache_elem_t,
        >();
        loop {
            elem = flecs_table_cache_next(&raw mut it);
            if elem.is_null() {
                break;
            }
            let mut tr: *const ecs_table_record_t = (*elem).tr;
            let mut table: *mut ecs_table_t = (*tr).hdr.table;
            if (*table).flags & EcsTableMarkedForDelete as ecs_flags32_t != 0 {
                continue;
            }
            if !delete_id && !force_delete
                && (*table).flags & EcsTableIsPrefab as ecs_flags32_t != 0
            {
                continue;
            }
            let mut cur_action: ecs_entity_t = flecs_get_delete_action(
                table,
                tr,
                action,
                delete_target,
            );
            if cur_action == EcsDelete {
                (*table).flags = ((*table).flags as ::core::ffi::c_uint
                    | EcsTableMarkedForDelete) as ecs_flags32_t;
                ecs_log_push_(2 as int32_t);
                flecs_targets_mark_for_delete(world, table, force_delete);
                ecs_log_pop_(2 as int32_t);
            } else if cur_action == EcsPanic {
                flecs_throw_invalid_delete(world, id);
            }
        }
    }
    if flecs_table_cache_iter(
        &raw mut (*cr).cache,
        &raw mut it,
        EcsTableEmpty as ecs_flags32_t,
    ) {
        let mut elem_0: *const ecs_table_cache_elem_t = ::core::ptr::null::<
            ecs_table_cache_elem_t,
        >();
        loop {
            elem_0 = flecs_table_cache_next(&raw mut it);
            if elem_0.is_null() {
                break;
            }
            (*(*elem_0).table).flags = ((*(*elem_0).table).flags as ::core::ffi::c_uint
                | EcsTableMarkedForDelete) as ecs_flags32_t;
        }
    }
    if ecs_id_is_wildcard(id) {
        if id & ECS_PAIR == 0 {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_HAS_ID_FLAG(id, PAIR)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                411 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if id & ECS_PAIR != 0 {} else {
                __assert_fail(
                    b"((id) & ECS_PAIR)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    411 as ::core::ffi::c_uint,
                    b"void flecs_component_mark_for_delete(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, _Bool, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut cur: *mut ecs_component_record_t = cr;
        if id as uint32_t as ecs_entity_t == EcsWildcard {
            loop {
                cur = flecs_component_first_next(cur);
                if cur.is_null() {
                    break;
                }
                (*cur).flags = ((*cur).flags as ::core::ffi::c_uint
                    | EcsIdMarkedForDelete) as ecs_flags32_t;
            }
        } else {
            if !(((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ECS_PAIR_FIRST(id) == EcsWildcard\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    420 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if ((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                    == EcsWildcard
                {} else {
                    __assert_fail(
                        b"(((uint32_t)((id & (~(0xFFull << 60))) >> 32))) == EcsWildcard\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        420 as ::core::ffi::c_uint,
                        b"void flecs_component_mark_for_delete(ecs_world_t *, ecs_component_record_t *, ecs_entity_t, _Bool, _Bool)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            loop {
                cur = flecs_component_second_next(cur);
                if cur.is_null() {
                    break;
                }
                if (*cur).flags & EcsIdOrderedChildren as ecs_flags32_t != 0 {
                    continue;
                }
                (*cur).flags = ((*cur).flags as ::core::ffi::c_uint
                    | EcsIdMarkedForDelete) as ecs_flags32_t;
            }
        }
    }
}
unsafe extern "C" fn flecs_on_delete_mark(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
    mut action: ecs_entity_t,
    mut delete_id: bool,
    mut force_delete: bool,
) -> bool {
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
    if cr.is_null() {
        return false_0 != 0;
    }
    if action == 0 {
        if !ecs_id_is_pair(id) || id as uint32_t as ecs_entity_t == EcsWildcard {
            action = [
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsRemove,
                EcsDelete,
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsPanic,
            ][((*cr).flags & EcsIdOnDeleteMask as ecs_flags32_t) as usize];
        }
    }
    if action == EcsPanic {
        flecs_throw_invalid_delete(world, id);
        return false_0 != 0;
    }
    flecs_component_mark_for_delete(world, cr, action, delete_id, force_delete);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_remove_from_table(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    let mut type_0: *mut ecs_type_t = &raw mut (*table).type_0;
    let mut i: int32_t = 0;
    let mut t: int32_t = 0;
    let mut type_count: int32_t = (*type_0).count;
    if type_count == 0 {
        return;
    }
    let mut remove: *mut bool = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*world).allocator,
            ::core::mem::size_of::<bool>() as ecs_size_t * type_count as ecs_size_t,
        ),
        b"_Bool\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut bool;
    let mut count: int32_t = ecs_vec_count(&raw mut (*world).store.marked_ids);
    let mut ids: *mut ecs_marked_id_t = ecs_vec_first(&raw mut (*world).store.marked_ids)
        as *mut ecs_marked_id_t;
    let mut tr: *const ecs_table_record_t = ::core::ptr::null::<ecs_table_record_t>();
    let mut remove_count: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut cr: *mut ecs_component_record_t = (*ids.offset(i as isize)).cr;
        tr = flecs_component_get_table(cr, table);
        if !tr.is_null() {
            t = (*tr).index as int32_t;
            loop {
                if !*remove.offset(t as isize) {
                    *remove.offset(t as isize) = true_0 != 0;
                    remove_count += 1;
                }
                t = ecs_search_offset(
                    world,
                    table,
                    t + 1 as int32_t,
                    (*cr).id,
                    ::core::ptr::null_mut::<ecs_id_t>(),
                );
                if !(t != -(1 as int32_t)) {
                    break;
                }
            }
        }
        i += 1;
    }
    if remove_count != 0 {
        let mut dst_count: int32_t = type_count - remove_count;
        let mut dst_array: *mut ecs_id_t = (if dst_count != 0 {
            flecs_balloc_w_dbg_info(
                flecs_allocator_get(
                    &raw mut (*world).allocator,
                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                        * dst_count as ecs_size_t,
                ),
                b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
            )
        } else {
            NULL
        }) as *mut ecs_id_t;
        let mut removed: *mut ecs_id_t = flecs_balloc_w_dbg_info(
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                    * remove_count as ecs_size_t,
            ),
            b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ecs_id_t;
        let mut removed_flags: ecs_flags32_t = (*table).flags
            & EcsTableRemoveEdgeFlags as ecs_flags32_t;
        let mut d: int32_t = 0 as int32_t;
        let mut r: int32_t = 0 as int32_t;
        let mut removed_isa: bool = false_0 != 0;
        t = 0 as ::core::ffi::c_int as int32_t;
        while t < type_count {
            let mut id: ecs_id_t = *(*type_0).array.offset(t as isize);
            if *remove.offset(t as isize) {
                let fresh0 = r;
                r = r + 1;
                *removed.offset(fresh0 as isize) = id;
                if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_PAIR as ::core::ffi::c_ulonglong
                    || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
                {
                    let mut first: ecs_entity_t = ((id as ::core::ffi::c_ulonglong
                        & !((0xff as ::core::ffi::c_ulonglong)
                            << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                        as uint32_t as ecs_entity_t;
                    if first == EcsChildOf {
                        removed_flags = (removed_flags as ::core::ffi::c_uint
                            | EcsTableEdgeReparent) as ecs_flags32_t;
                    } else if first == EcsIsA {
                        removed_isa = true_0 != 0;
                    }
                }
            } else {
                let fresh1 = d;
                d = d + 1;
                *dst_array.offset(fresh1 as isize) = id;
            }
            t += 1;
        }
        let mut fresh2: ecs_type_t = ecs_type_t {
            array: dst_array,
            count: dst_count,
        };
        let mut dst_table: *mut ecs_table_t = flecs_table_find_or_create(
            world,
            &raw mut fresh2,
        );
        if !(dst_table != table) {
            ecs_assert_log_(
                7 as int32_t,
                b"dst_table != table\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                525 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if dst_table != table {} else {
                __assert_fail(
                    b"dst_table != table\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    525 as ::core::ffi::c_uint,
                    b"void flecs_remove_from_table(ecs_world_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut table_count: int32_t = ecs_table_count(table);
        if removed_isa as ::core::ffi::c_int != 0 && table_count != 0 {
            flecs_components_on_isa_change(
                world,
                table,
                ecs_table_entities(table),
                table_count,
                (*dst_table).flags & EcsTableHasIsA as ecs_flags32_t
                    != 0 as ecs_flags32_t,
            );
        }
        if table_count != 0 {
            ecs_log_push_(3 as int32_t);
            let mut diff: ecs_table_diff_t = ecs_table_diff_t {
                added: ecs_type_t {
                    array: ::core::ptr::null_mut::<ecs_id_t>(),
                    count: 0,
                },
                removed: ecs_type_t {
                    array: removed,
                    count: remove_count,
                },
                added_flags: 0,
                removed_flags: removed_flags,
            };
            flecs_actions_move_remove(
                world,
                table,
                dst_table,
                0 as int32_t,
                table_count,
                &raw mut diff,
            );
            ecs_log_pop_(3 as int32_t);
        }
        flecs_table_merge(world, dst_table, table);
        flecs_bfree_w_dbg_info(
            if !dst_array.is_null() {
                flecs_allocator_get(
                    &raw mut (*world).allocator,
                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                        * dst_count as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            dst_array as *mut ::core::ffi::c_void,
            b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
        flecs_bfree_w_dbg_info(
            if !removed.is_null() {
                flecs_allocator_get(
                    &raw mut (*world).allocator,
                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                        * remove_count as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            removed as *mut ::core::ffi::c_void,
            b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    flecs_bfree_w_dbg_info(
        if !remove.is_null() {
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<bool>() as ecs_size_t * type_count as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        remove as *mut ::core::ffi::c_void,
        b"_Bool\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn flecs_on_delete_clear_entities(
    mut world: *mut ecs_world_t,
    mut force_delete: bool,
) -> bool {
    let mut i: int32_t = 0;
    let mut last: int32_t = ecs_vec_count(&raw mut (*world).store.marked_ids);
    let mut first: int32_t = 0 as int32_t;
    let mut ids: *mut ecs_marked_id_t = ecs_vec_first(&raw mut (*world).store.marked_ids)
        as *mut ecs_marked_id_t;
    loop {
        i = last - 1 as int32_t;
        while i >= first {
            let mut cr: *mut ecs_component_record_t = (*ids.offset(i as isize)).cr;
            let mut action: ecs_entity_t = (*ids.offset(i as isize)).action;
            let mut it: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
                elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                remaining: 0,
                cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                flags: 0,
            };
            if flecs_table_cache_iter(
                &raw mut (*cr).cache,
                &raw mut it,
                EcsTableNotEmpty as ecs_flags32_t,
            ) {
                let mut elem: *const ecs_table_cache_elem_t = ::core::ptr::null::<
                    ecs_table_cache_elem_t,
                >();
                loop {
                    elem = flecs_table_cache_next(&raw mut it);
                    if elem.is_null() {
                        break;
                    }
                    let mut table: *mut ecs_table_t = (*elem).table;
                    if !(*ids.offset(i as isize)).delete_id {
                        if (*table).flags & EcsTableIsPrefab as ecs_flags32_t != 0
                            && !force_delete
                        {
                            (*table).flags = ((*table).flags as ::core::ffi::c_uint
                                & !EcsTableMarkedForDelete) as ecs_flags32_t;
                            continue;
                        }
                    }
                    if action == EcsRemove
                        || (*table).flags & EcsTableMarkedForDelete as ecs_flags32_t == 0
                    {
                        flecs_remove_from_table(world, table);
                    } else {
                        ecs_log_(
                            3 as int32_t,
                            b"/home/runner/work/flecs/flecs/src/on_delete.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            599 as int32_t,
                            b"#[red]delete#[reset] entities from table %u\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*table).id as uint32_t,
                        );
                        flecs_table_clear_entities(world, table);
                    }
                }
            }
            let mut childof_cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
                ecs_component_record_t,
            >();
            if flecs_component_has_non_fragmenting_childof(cr) {
                childof_cr = cr;
            } else if !(*ids.offset(i as isize)).delete_id && action != 0
                && ((*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_PAIR as ::core::ffi::c_ulonglong
                    || (*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                && (((*cr).id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                    == EcsWildcard && (*cr).id as uint32_t as ecs_entity_t != EcsWildcard
            {
                childof_cr = flecs_components_get(
                    world,
                    ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add((*cr).id as uint32_t as ecs_id_t),
                );
                if !childof_cr.is_null()
                    && !flecs_component_has_non_fragmenting_childof(childof_cr)
                {
                    childof_cr = ::core::ptr::null_mut::<ecs_component_record_t>();
                }
            }
            if !childof_cr.is_null() {
                let mut keep_prefabs: bool = !(*ids.offset(i as isize)).delete_id
                    && !force_delete;
                let mut c: int32_t = ecs_vec_count(
                    &raw mut (*(*childof_cr).pair).ordered_children,
                );
                let mut current_block_26: u64;
                c -= 1;
                while c >= 0 as int32_t {
                    if !(c
                        >= ecs_vec_count(
                            &raw mut (*(*childof_cr).pair).ordered_children,
                        ))
                    {
                        let mut child: ecs_entity_t = *(ecs_vec_get(
                            &raw mut (*(*childof_cr).pair).ordered_children,
                            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                            c,
                        ) as *mut ecs_entity_t)
                            .offset(0 as ::core::ffi::c_int as isize);
                        if keep_prefabs {
                            let mut child_table: *mut ecs_table_t = ecs_get_table(
                                world,
                                child,
                            );
                            if !child_table.is_null()
                                && (*child_table).flags & EcsTableIsPrefab as ecs_flags32_t
                                    != 0
                            {
                                current_block_26 = 14763689060501151050;
                            } else {
                                current_block_26 = 8704759739624374314;
                            }
                        } else {
                            current_block_26 = 8704759739624374314;
                        }
                        match current_block_26 {
                            14763689060501151050 => {}
                            _ => {
                                if action == EcsRemove {
                                    ecs_remove_id(
                                        world,
                                        child,
                                        FLECS_IDEcsParentID_ as ecs_id_t,
                                    );
                                } else {
                                    ecs_delete(world, child);
                                }
                            }
                        }
                    }
                    c -= 1;
                }
            }
            ids = ecs_vec_first(&raw mut (*world).store.marked_ids)
                as *mut ecs_marked_id_t;
            i -= 1;
        }
        let mut new_last: int32_t = ecs_vec_count(&raw mut (*world).store.marked_ids);
        if !(new_last != last) {
            break;
        }
        if !(new_last > last) {
            ecs_assert_log_(
                7 as int32_t,
                b"new_last > last\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                659 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if new_last > last {} else {
                __assert_fail(
                    b"new_last > last\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    659 as ::core::ffi::c_uint,
                    b"_Bool flecs_on_delete_clear_entities(ecs_world_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        first = last;
        last = new_last;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_on_delete_clear_sparse(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    let mut cur: *mut ecs_component_record_t = cr;
    loop {
        cur = flecs_component_second_next(cur);
        if cur.is_null() {
            break;
        }
        if (*cur).sparse.is_null()
            || (*cur).flags & EcsIdDontFragment as ecs_flags32_t == 0
        {
            continue;
        }
        if (*cur).flags & EcsIdOnDeleteTargetDelete as ecs_flags32_t != 0 {
            flecs_component_delete_sparse(world, cur);
        } else if (*cur).flags & EcsIdOnDeleteTargetPanic as ecs_flags32_t != 0 {
            flecs_throw_invalid_delete(world, (*cr).id);
        }
    };
}
unsafe extern "C" fn flecs_on_delete_clear_ids(
    mut world: *mut ecs_world_t,
    mut force_delete: bool,
) -> bool {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*world).store.marked_ids);
    let mut ids: *mut ecs_marked_id_t = ecs_vec_first(&raw mut (*world).store.marked_ids)
        as *mut ecs_marked_id_t;
    let mut twice: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    loop {
        let mut current_block_32: u64;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            if ecs_id_is_wildcard((*ids.offset(i as isize)).id) {
                if twice == 2 as ::core::ffi::c_int {
                    current_block_32 = 12675440807659640239;
                } else {
                    current_block_32 = 3276175668257526147;
                }
            } else if twice == 1 as ::core::ffi::c_int {
                current_block_32 = 12675440807659640239;
            } else {
                current_block_32 = 3276175668257526147;
            }
            match current_block_32 {
                3276175668257526147 => {
                    let mut cr: *mut ecs_component_record_t = (*ids.offset(i as isize))
                        .cr;
                    let mut delete_id: bool = (*ids.offset(i as isize)).delete_id;
                    let mut component_id: ecs_id_t = (*cr).id;
                    if (component_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                        == ECS_PAIR as ::core::ffi::c_ulonglong
                        || component_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                        && ((component_id as ::core::ffi::c_ulonglong
                            & !((0xff as ::core::ffi::c_ulonglong)
                                << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                            as uint32_t as ecs_entity_t == EcsWildcard
                        && (*cr).flags & EcsIdMatchDontFragment as ecs_flags32_t != 0
                    {
                        flecs_on_delete_clear_sparse(world, cr);
                    }
                    if (*ids.offset(i as isize)).action == EcsDelete {
                        if (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
                            flecs_component_delete_sparse(world, cr);
                        }
                    }
                    if flecs_component_release_tables(world, cr) {
                        if !(!force_delete
                            || (*world).flags
                                & ((1 as ecs_flags32_t) << 4 as ::core::ffi::c_int
                                    | (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int) != 0)
                        {
                            ecs_assert_log_(
                                1 as int32_t,
                                b"!force_delete || (world->flags & (EcsWorldFini|EcsWorldQuit))\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/on_delete.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                735 as int32_t,
                                b"cannot delete component '%s': tables are keeping it alive (likely because of used prefab)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                flecs_errstr(ecs_id_str(world, (*cr).id)),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label: {
                            if !force_delete
                                || (*world).flags
                                    & ((1 as ecs_flags32_t) << 4 as ::core::ffi::c_int
                                        | (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int) != 0
                            {} else {
                                __assert_fail(
                                    b"!force_delete || (world->flags & ((1u << 4)|(1u << 3)))\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    735 as ::core::ffi::c_uint,
                                    b"_Bool flecs_on_delete_clear_ids(ecs_world_t *, _Bool)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        (*cr).flags = ((*cr).flags as ::core::ffi::c_uint
                            & !EcsIdMarkedForDelete) as ecs_flags32_t;
                        flecs_component_release(world, cr);
                    } else {
                        let mut rc: int32_t = flecs_component_release(world, cr);
                        if !(rc >= 0 as int32_t) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"rc >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/on_delete.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                746 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_0: {
                            if rc >= 0 as int32_t {} else {
                                __assert_fail(
                                    b"rc >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/on_delete.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    746 as ::core::ffi::c_uint,
                                    b"_Bool flecs_on_delete_clear_ids(ecs_world_t *, _Bool)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        if rc != 0 {
                            if delete_id {
                                flecs_component_release(world, cr);
                            } else {
                                (*cr).flags = ((*cr).flags as ::core::ffi::c_uint
                                    & !EcsIdMarkedForDelete) as ecs_flags32_t;
                            }
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }
        twice -= 1;
        if !(twice != 0) {
            break;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_throw_invalid_delete(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
) {
    if (*world).flags & EcsWorldQuit as ecs_flags32_t == 0 {
        ecs_abort_(
            3 as int32_t,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            779 as int32_t,
            b"(OnDelete, Panic) constraint violated while deleting entities with %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, id)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
        abort();
    } else {
        return
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_on_delete(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
    mut action: ecs_entity_t,
    mut delete_id: bool,
    mut force_delete: bool,
) {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*world).store.marked_ids);
    flecs_on_delete_mark(world, id, action, delete_id, force_delete);
    if count == 0 && ecs_vec_count(&raw mut (*world).store.marked_ids) != 0 {
        ecs_log_(
            2 as int32_t,
            b"/home/runner/work/flecs/flecs/src/on_delete.c\0" as *const u8
                as *const ::core::ffi::c_char,
            803 as int32_t,
            b"#[red]delete#[reset]\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_log_push_(2 as int32_t);
        flecs_on_delete_clear_entities(world, force_delete);
        flecs_on_delete_clear_ids(world, force_delete);
        ecs_vec_clear(&raw mut (*world).store.marked_ids);
        count = ecs_vec_count(&raw mut (*world).store.deleted_components);
        let mut comps: *mut ecs_entity_t = ecs_vec_first(
            &raw mut (*world).store.deleted_components,
        ) as *mut ecs_entity_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            flecs_type_info_free(world, *comps.offset(i as isize));
            i += 1;
        }
        ecs_vec_clear(&raw mut (*world).store.deleted_components);
        ecs_log_pop_(2 as int32_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_delete_with(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
    mut force_delete: bool,
) {
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_on_delete_action(stage, deferred, id, EcsDelete, force_delete) {
        return;
    }
    flecs_on_delete(world, id, EcsDelete, false_0 != 0, force_delete);
    flecs_commands_end(world, stage);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_delete_with(mut world: *mut ecs_world_t, mut id: ecs_id_t) {
    flecs_delete_with(world, id, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_remove_all(mut world: *mut ecs_world_t, mut id: ecs_id_t) {
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_on_delete_action(stage, deferred, id, EcsRemove, false_0 != 0) {
        return;
    }
    flecs_on_delete(world, id, EcsRemove, false_0 != 0, false_0 != 0);
    flecs_commands_end(world, stage);
}

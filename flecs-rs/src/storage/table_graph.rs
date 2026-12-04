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
    fn memmove(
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
    fn ecs_vec_init_if(vec: *mut ecs_vec_t, size: ecs_size_t);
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
    fn ecs_vec_remove_last(vec: *mut ecs_vec_t);
    fn ecs_vec_grow(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_add(
        sparse: *mut ecs_sparse_t,
        elem_size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_last_id(sparse: *const ecs_sparse_t) -> uint64_t;
    fn flecs_sparse_new_id(sparse: *mut ecs_sparse_t) -> uint64_t;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bcalloc(allocator: *mut ecs_block_allocator_t) -> *mut ::core::ffi::c_void;
    fn flecs_bcalloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bfree(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
    );
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn flecs_brealloc(
        dst: *mut ecs_block_allocator_t,
        src: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_check_exclusive_world_access_write(world: *const ecs_world_t);
    fn flecs_hashmap_init_(
        hm: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        value_size: ecs_size_t,
        hash: ecs_hash_value_action_t,
        compare: ecs_compare_action_t,
        allocator: *mut ecs_allocator_t,
    );
    fn flecs_hashmap_ensure_(
        map: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> flecs_hashmap_result_t;
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_components_ensure(
        world: *mut ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_flags(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> ecs_flags32_t;
    fn flecs_component_get_table(
        cr: *const ecs_component_record_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_AUTO_OVERRIDE: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsParentDepth: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsCopy: ecs_entity_t;
    static EcsInherit: ecs_entity_t;
    static EcsDontInherit: ecs_entity_t;
    static EcsWith: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsPrefab: ecs_entity_t;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_make_alive_id(world: *mut ecs_world_t, component: ecs_id_t);
    fn ecs_get_table(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_table_t;
    fn ecs_type_str(
        world: *const ecs_world_t,
        type_0: *const ecs_type_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_id_match(component: ecs_id_t, pattern: ecs_id_t) -> bool;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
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
    fn flecs_id_flags_get(world: *mut ecs_world_t, id: ecs_id_t) -> ecs_flags32_t;
    fn flecs_table_init(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        from: *mut ecs_table_t,
    );
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_hash(data: *const ::core::ffi::c_void, length: ecs_size_t) -> uint64_t;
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
pub struct flecs_hashmap_result_t {
    pub key: *mut ::core::ffi::c_void,
    pub value: *mut ::core::ffi::c_void,
    pub hash: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_graph_incoming_t {
    pub from: *mut ecs_table_t,
    pub id: ecs_id_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_diff_builder_t {
    pub added: ecs_vec_t,
    pub removed: ecs_vec_t,
    pub added_flags: ecs_flags32_t,
    pub removed_flags: ecs_flags32_t,
}
pub const EcsEntityIsBase: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 27 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateCopy: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateDontInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateMask: ::core::ffi::c_uint = EcsIdOnInstantiateCopy
    | EcsIdOnInstantiateInherit | EcsIdOnInstantiateDontInherit;
pub const EcsIdExclusive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsIdWith: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsTableHasIsA: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const EcsTableHasChildOf: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_uint;
pub const EcsTableHasParent: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsTableHasOnAdd: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 16 as ::core::ffi::c_uint;
pub const EcsTableHasOnRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_uint;
pub const EcsTableHasSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_uint;
pub const EcsTableEdgeDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_uint;
pub const EcsTableOverrideDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 23 as ::core::ffi::c_uint;
pub const EcsTableHasOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_uint;
pub const EcsTableHasOverrides: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_uint;
pub const EcsTableEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_uint;
pub const EcsTableEdgeReparent: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 28 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const EcsTableHasUpNotify: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_uint;
pub const EcsTableAddEdgeFlags: ::core::ffi::c_uint = EcsTableHasOnAdd
    | EcsTableHasSparse | EcsTableHasUpNotify;
pub const EcsTableRemoveEdgeFlags: ::core::ffi::c_uint = EcsTableHasOnRemove
    | EcsTableHasSparse | EcsTableHasOrderedChildren | EcsTableHasUpNotify;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const FLECS_FLATMAP_MIN_SIZE_LOG2: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn flecs_flatmap_mask(mut shift: uint32_t) -> uint32_t {
    return (UINT64_MAX >> shift) as uint32_t;
}
#[inline]
unsafe extern "C" fn flecs_flatmap_slot(
    mut key: uint64_t,
    mut shift: uint32_t,
) -> uint32_t {
    return ((key as ::core::ffi::c_ulonglong)
        .wrapping_mul(0x9e3779b97f4a7c15 as ::core::ffi::c_ulonglong) >> shift)
        as uint32_t;
}
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
unsafe extern "C" fn flecs_type_hash(mut ptr: *const ::core::ffi::c_void) -> uint64_t {
    let mut type_0: *const ecs_type_t = ptr as *const ecs_type_t;
    let mut ids: *mut ecs_id_t = (*type_0).array;
    let mut count: int32_t = (*type_0).count;
    return flecs_hash(
        ids as *const ::core::ffi::c_void,
        count as ecs_size_t * ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
    );
}
unsafe extern "C" fn flecs_type_compare(
    mut ptr_1: *const ::core::ffi::c_void,
    mut ptr_2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut type_1: *const ecs_type_t = ptr_1 as *const ecs_type_t;
    let mut type_2: *const ecs_type_t = ptr_2 as *const ecs_type_t;
    let mut count_1: int32_t = (*type_1).count;
    let mut count_2: int32_t = (*type_2).count;
    if count_1 != count_2 {
        return (count_1 > count_2) as ::core::ffi::c_int
            - (count_1 < count_2) as ::core::ffi::c_int;
    }
    let mut ids_1: *const ecs_id_t = (*type_1).array;
    let mut ids_2: *const ecs_id_t = (*type_2).array;
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while result == 0 && i < count_1 {
        let mut id_1: ecs_id_t = *ids_1.offset(i as isize);
        let mut id_2: ecs_id_t = *ids_2.offset(i as isize);
        result = (id_1 > id_2) as ::core::ffi::c_int
            - (id_1 < id_2) as ::core::ffi::c_int;
        i += 1;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_hashmap_init(
    mut world: *mut ecs_world_t,
    mut hm: *mut ecs_hashmap_t,
) {
    flecs_hashmap_init_(
        hm,
        ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
        ::core::mem::size_of::<*mut ecs_table_t>() as ecs_size_t,
        Some(
            flecs_type_hash
                as unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t,
        ),
        Some(
            flecs_type_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        &raw mut (*world).allocator,
    );
}
unsafe extern "C" fn flecs_type_find_insert(
    mut type_0: *const ecs_type_t,
    mut offset: int32_t,
    mut to_add: ecs_id_t,
) -> ::core::ffi::c_int {
    let mut array: *mut ecs_id_t = (*type_0).array;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*type_0).count;
    i = offset;
    while i < count {
        let mut id: ecs_id_t = *array.offset(i as isize);
        if id == to_add {
            return -(1 as ::core::ffi::c_int);
        }
        if id > to_add {
            return i as ::core::ffi::c_int;
        }
        i += 1;
    }
    return i as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_type_find(
    mut type_0: *const ecs_type_t,
    mut id: ecs_id_t,
) -> ::core::ffi::c_int {
    let mut array: *mut ecs_id_t = (*type_0).array;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*type_0).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut cur: ecs_id_t = *array.offset(i as isize);
        if ecs_id_match(cur, id) {
            return i as ::core::ffi::c_int;
        }
        if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong) && cur > id
        {
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_type_new_with(
    mut world: *mut ecs_world_t,
    mut dst: *mut ecs_type_t,
    mut src: *const ecs_type_t,
    mut with: ecs_id_t,
) -> ::core::ffi::c_int {
    let mut at: int32_t = flecs_type_find_insert(src, 0 as int32_t, with) as int32_t;
    if at == -(1 as int32_t) {
        return -(1 as ::core::ffi::c_int);
    }
    let mut count: int32_t = (*src).count;
    let mut array: *mut ecs_id_t = ::core::ptr::null_mut::<ecs_id_t>();
    if dst == src as *mut ecs_type_t {
        array = flecs_brealloc(
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                    * (count as ecs_size_t + 1 as ecs_size_t),
            ),
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_id_t>() as ecs_size_t * count as ecs_size_t,
            ),
            (*src).array as *mut ::core::ffi::c_void,
        ) as *mut ecs_id_t;
        memmove(
            array.offset(at as isize).offset(1 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_void,
            array.offset(at as isize) as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                .wrapping_mul((count - at) as size_t),
        );
    } else {
        array = flecs_balloc_w_dbg_info(
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                    * (count as ecs_size_t + 1 as ecs_size_t),
            ),
            b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ecs_id_t;
        if at != 0 {
            memcpy(
                array as *mut ::core::ffi::c_void,
                (*src).array as *const ::core::ffi::c_void,
                (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                    .wrapping_mul(at as size_t),
            );
        }
        if count != at {
            memcpy(
                array.offset(at as isize).offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                (*src).array.offset(at as isize) as *const ::core::ffi::c_void,
                (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                    .wrapping_mul((count - at) as size_t),
            );
        }
    }
    *array.offset(at as isize) = with;
    *dst = ecs_type_t {
        array: array,
        count: count + 1 as int32_t,
    };
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_type_new_without(
    mut world: *mut ecs_world_t,
    mut dst: *mut ecs_type_t,
    mut src: *const ecs_type_t,
    mut without: ecs_id_t,
) -> ::core::ffi::c_int {
    let mut at: int32_t = flecs_type_find(src, without) as int32_t;
    if at == -(1 as int32_t) {
        return -(1 as ::core::ffi::c_int);
    }
    if (*src).array.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"src->array != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            147 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*src).array.is_null() {} else {
            __assert_fail(
                b"src->array != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                147 as ::core::ffi::c_uint,
                b"int flecs_type_new_without(ecs_world_t *, ecs_type_t *, const ecs_type_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut count: int32_t = (*src).count;
    let mut removed: int32_t = 1 as int32_t;
    let mut wildcard: bool = ecs_id_is_wildcard(without);
    if wildcard {
        let mut i: int32_t = at + 1 as int32_t;
        while i < count {
            removed = (removed as ::core::ffi::c_int
                + ecs_id_match(*(*src).array.offset(i as isize), without)
                    as ::core::ffi::c_int) as int32_t;
            i += 1;
        }
    }
    let mut dst_count: int32_t = count - removed;
    if !(dst_count >= at) {
        ecs_assert_log_(
            7 as int32_t,
            b"dst_count >= at\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            157 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if dst_count >= at {} else {
            __assert_fail(
                b"dst_count >= at\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                157 as ::core::ffi::c_uint,
                b"int flecs_type_new_without(ecs_world_t *, ecs_type_t *, const ecs_type_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut array: *mut ecs_id_t = (*src).array;
    if dst != src as *mut ecs_type_t {
        array = (if dst_count != 0 {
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
        if at != 0 && !array.is_null() {
            memcpy(
                array as *mut ::core::ffi::c_void,
                (*src).array as *const ::core::ffi::c_void,
                (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                    .wrapping_mul(at as size_t),
            );
        }
    }
    if dst_count > at {
        if array.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"array != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                167 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !array.is_null() {} else {
                __assert_fail(
                    b"array != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    167 as ::core::ffi::c_uint,
                    b"int flecs_type_new_without(ecs_world_t *, ecs_type_t *, const ecs_type_t *, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if wildcard {
            let mut w: int32_t = at;
            let mut i_0: int32_t = at + 1 as int32_t;
            while i_0 < count {
                let mut id: ecs_id_t = *(*src).array.offset(i_0 as isize);
                if !ecs_id_match(id, without) {
                    let fresh1 = w;
                    w = w + 1;
                    *array.offset(fresh1 as isize) = id;
                }
                i_0 += 1;
            }
        } else {
            memmove(
                array.offset(at as isize) as *mut ::core::ffi::c_void,
                (*src).array.offset(at as isize).offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                    .wrapping_mul((dst_count - at) as size_t),
            );
        }
    }
    if dst == src as *mut ecs_type_t {
        if dst_count != 0 {
            array = flecs_brealloc(
                flecs_allocator_get(
                    &raw mut (*world).allocator,
                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                        * dst_count as ecs_size_t,
                ),
                flecs_allocator_get(
                    &raw mut (*world).allocator,
                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                        * count as ecs_size_t,
                ),
                array as *mut ::core::ffi::c_void,
            ) as *mut ecs_id_t;
        } else {
            flecs_bfree_w_dbg_info(
                if !array.is_null() {
                    flecs_allocator_get(
                        &raw mut (*world).allocator,
                        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                            * count as ecs_size_t,
                    )
                } else {
                    ::core::ptr::null_mut::<ecs_block_allocator_t>()
                },
                array as *mut ::core::ffi::c_void,
                b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            array = ::core::ptr::null_mut::<ecs_id_t>();
        }
    }
    *dst = ecs_type_t {
        array: array,
        count: dst_count,
    };
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_copy(
    mut world: *mut ecs_world_t,
    mut src: *const ecs_type_t,
) -> ecs_type_t {
    let mut src_count: int32_t = (*src).count;
    if src_count == 0 {
        return ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        };
    }
    let mut ids: *mut ecs_id_t = flecs_balloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*world).allocator,
            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t * src_count as ecs_size_t,
        ),
        b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_id_t;
    memcpy(
        ids as *mut ::core::ffi::c_void,
        (*src).array as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
            .wrapping_mul(src_count as size_t),
    );
    return ecs_type_t {
        array: ids,
        count: src_count,
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_free(
    mut world: *mut ecs_world_t,
    mut type_0: *mut ecs_type_t,
) {
    let mut count: int32_t = (*type_0).count;
    if count != 0 {
        flecs_bfree_w_dbg_info(
            if !(*type_0).array.is_null() {
                flecs_allocator_get(
                    &raw mut (*world).allocator,
                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                        * (*type_0).count as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            (*type_0).array as *mut ::core::ffi::c_void,
            b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_add(
    mut world: *mut ecs_world_t,
    mut type_0: *mut ecs_type_t,
    mut add: ecs_id_t,
) {
    flecs_type_new_with(world, type_0, type_0, add);
}
unsafe extern "C" fn flecs_type_remove(
    mut world: *mut ecs_world_t,
    mut type_0: *mut ecs_type_t,
    mut remove: ecs_id_t,
) {
    flecs_type_new_without(world, type_0, type_0, remove);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_remove_ignoring_generation(
    mut world: *mut ecs_world_t,
    mut type_0: *mut ecs_type_t,
    mut remove: ecs_id_t,
) {
    if ecs_id_is_wildcard(remove) {
        ecs_assert_log_(
            2 as int32_t,
            b"!ecs_id_is_wildcard(remove)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            245 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ecs_id_is_wildcard(remove) {} else {
            __assert_fail(
                b"!ecs_id_is_wildcard(remove)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                245 as ::core::ffi::c_uint,
                b"void flecs_type_remove_ignoring_generation(ecs_world_t *, ecs_type_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if remove as ::core::ffi::c_ulonglong
        & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || remove as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!ECS_IS_PAIR(remove)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            246 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(remove as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || remove as ::core::ffi::c_ulonglong
                & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        {} else {
            __assert_fail(
                b"!((((remove) & (0xFFull << 60)) == ECS_PAIR) || (((remove) & (0xFFull << 60)) == ECS_VALUE_PAIR))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                246 as ::core::ffi::c_uint,
                b"void flecs_type_remove_ignoring_generation(ecs_world_t *, ecs_type_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0 as int32_t;
    while i < (*type_0).count {
        if *(*type_0).array.offset(i as isize) as uint32_t == remove as uint32_t {
            flecs_type_remove(world, type_0, *(*type_0).array.offset(i as isize));
            return;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_diff_builder_init(
    mut world: *mut ecs_world_t,
    mut builder: *mut ecs_table_diff_builder_t,
) {
    let mut a: *mut ecs_allocator_t = &raw mut (*world).allocator;
    ecs_vec_init_w_dbg_info(
        a as *mut ecs_allocator_t,
        &raw mut (*builder).added,
        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        32 as int32_t,
        b"vec<ecs_id_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        a as *mut ecs_allocator_t,
        &raw mut (*builder).removed,
        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        32 as int32_t,
        b"vec<ecs_id_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*builder).added_flags = 0 as ecs_flags32_t;
    (*builder).removed_flags = 0 as ecs_flags32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_diff_builder_fini(
    mut world: *mut ecs_world_t,
    mut builder: *mut ecs_table_diff_builder_t,
) {
    let mut a: *mut ecs_allocator_t = &raw mut (*world).allocator;
    ecs_vec_fini(
        a as *mut ecs_allocator_t,
        &raw mut (*builder).added,
        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        a as *mut ecs_allocator_t,
        &raw mut (*builder).removed,
        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_diff_builder_clear(
    mut builder: *mut ecs_table_diff_builder_t,
) {
    ecs_vec_clear(&raw mut (*builder).added);
    ecs_vec_clear(&raw mut (*builder).removed);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_diff_build_noalloc(
    mut builder: *mut ecs_table_diff_builder_t,
    mut diff: *mut ecs_table_diff_t,
) {
    (*diff).added = ecs_type_t {
        array: (*builder).added.array as *mut ecs_id_t,
        count: (*builder).added.count,
    };
    (*diff).removed = ecs_type_t {
        array: (*builder).removed.array as *mut ecs_id_t,
        count: (*builder).removed.count,
    };
    (*diff).added_flags = (*builder).added_flags;
    (*diff).removed_flags = (*builder).removed_flags;
}
unsafe extern "C" fn flecs_table_diff_build_add_type_to_vec(
    mut world: *mut ecs_world_t,
    mut vec: *mut ecs_vec_t,
    mut add: *mut ecs_type_t,
) {
    if add.is_null() || (*add).count == 0 {
        return;
    }
    if (*add).count == 1 as int32_t {
        *(ecs_vec_append(
            &raw mut (*world).allocator,
            vec,
            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        ) as *mut ecs_id_t)
            .offset(0 as ::core::ffi::c_int as isize) = *(*add)
            .array
            .offset(0 as ::core::ffi::c_int as isize);
        return;
    }
    let mut offset: int32_t = (*vec).count;
    ecs_vec_grow(
        &raw mut (*world).allocator,
        vec,
        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        (*add).count,
    );
    memcpy(
        ecs_vec_get(vec, ::core::mem::size_of::<ecs_id_t>() as ecs_size_t, offset)
            as *mut ecs_id_t as *mut ::core::ffi::c_void,
        (*add).array as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
            .wrapping_mul((*add).count as size_t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_diff_build_append_table(
    mut world: *mut ecs_world_t,
    mut dst: *mut ecs_table_diff_builder_t,
    mut src: *mut ecs_table_diff_t,
) {
    flecs_table_diff_build_add_type_to_vec(
        world,
        &raw mut (*dst).added,
        &raw mut (*src).added,
    );
    flecs_table_diff_build_add_type_to_vec(
        world,
        &raw mut (*dst).removed,
        &raw mut (*src).removed,
    );
    (*dst).added_flags |= (*src).added_flags;
    (*dst).removed_flags |= (*src).removed_flags;
}
unsafe extern "C" fn flecs_table_diff_new(
    mut world: *mut ecs_world_t,
    mut added: int32_t,
    mut removed: int32_t,
) -> *mut ecs_table_diff_t {
    let mut diff: *mut ecs_table_diff_t = flecs_bcalloc(
        flecs_allocator_get(
            &raw mut (*world).allocator,
            ::core::mem::size_of::<ecs_table_diff_t>() as ecs_size_t
                + (added as ecs_size_t + removed as ecs_size_t)
                    * ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        ),
    ) as *mut ecs_table_diff_t;
    let mut ids: *mut ecs_id_t = diff.offset(1 as ::core::ffi::c_int as isize)
        as *mut ecs_id_t;
    (*diff).added = ecs_type_t {
        array: if added != 0 { ids } else { ::core::ptr::null_mut::<ecs_id_t>() },
        count: added,
    };
    (*diff).removed = ecs_type_t {
        array: if removed != 0 {
            ids.offset(added as isize)
        } else {
            ::core::ptr::null_mut::<ecs_id_t>()
        },
        count: removed,
    };
    return diff;
}
unsafe extern "C" fn flecs_table_diff_free(
    mut world: *mut ecs_world_t,
    mut diff: *mut ecs_table_diff_t,
) {
    flecs_bfree(
        if !diff.is_null() {
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_table_diff_t>() as ecs_size_t
                    + ((*diff).added.count as ecs_size_t
                        + (*diff).removed.count as ecs_size_t)
                        * ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        diff as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_graph_node_edges(
    mut table: *mut ecs_table_t,
    mut remove: bool,
) -> *mut ecs_graph_edges_t {
    return if remove as ::core::ffi::c_int != 0 {
        &raw mut (*table).node.remove
    } else {
        &raw mut (*table).node.add
    };
}
#[inline]
unsafe extern "C" fn flecs_graph_edges_fini(
    mut allocator: *mut ecs_allocator_t,
    mut map: *mut ecs_graph_edges_t,
) {
    if !(*map).data.is_null() {
        flecs_bfree_w_dbg_info(
            if !(*map).data.is_null() {
                flecs_allocator_get(
                    allocator,
                    ::core::mem::size_of::<ecs_graph_edge_t>() as ecs_size_t
                        * (if !(*map).data.is_null() {
                            flecs_flatmap_mask((*map).shift).wrapping_add(1 as uint32_t)
                                as ecs_size_t
                        } else {
                            0 as ecs_size_t
                        }),
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            (*map).data as *mut ::core::ffi::c_void,
            b"ecs_graph_edge_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    memset(
        map as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_graph_edges_t>() as ecs_size_t as size_t,
    );
}
#[inline]
unsafe extern "C" fn flecs_graph_edges_rehash(
    mut allocator: *mut ecs_allocator_t,
    mut map: *mut ecs_graph_edges_t,
    mut size_log2: int32_t,
) {
    let mut old: *mut ecs_graph_edge_t = (*map).data;
    let mut i: int32_t = 0;
    let mut old_size: int32_t = if !(*map).data.is_null() {
        flecs_flatmap_mask((*map).shift).wrapping_add(1 as uint32_t) as int32_t
    } else {
        0 as int32_t
    };
    let mut shift: uint32_t = flecs_ito_(
        ::core::mem::size_of::<uint32_t>() as size_t,
        flecs_signed_uint32_t__ != 0,
        64 as int32_t - size_log2 < 0 as int32_t,
        (64 as int32_t - size_log2) as uint64_t,
        b"illegal conversion from value (64 - size_log2) to type uint32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as uint32_t;
    let mut data: *mut ecs_graph_edge_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            allocator,
            ::core::mem::size_of::<ecs_graph_edge_t>() as ecs_size_t
                * ((1 as ecs_size_t) << size_log2),
        ),
        b"ecs_graph_edge_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_graph_edge_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < old_size {
        if (*old.offset(i as isize)).id != 0 {
            *flecs_graph_edges_find_slot(
                data,
                shift,
                (*old.offset(i as isize)).id as uint64_t,
            ) = *old.offset(i as isize);
        }
        i += 1;
    }
    if !old.is_null() {
        flecs_bfree_w_dbg_info(
            if !old.is_null() {
                flecs_allocator_get(
                    allocator,
                    ::core::mem::size_of::<ecs_graph_edge_t>() as ecs_size_t
                        * old_size as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            old as *mut ::core::ffi::c_void,
            b"ecs_graph_edge_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*map).data = data;
    (*map).shift = shift;
}
#[inline]
unsafe extern "C" fn flecs_graph_edges_remove_elem(
    mut map: *mut ecs_graph_edges_t,
    mut elem: *mut ecs_graph_edge_t,
) {
    let mut data: *mut ecs_graph_edge_t = (*map).data;
    let mut shift: uint32_t = (*map).shift;
    let mut mask: uint32_t = flecs_flatmap_mask(shift);
    let mut hole: uint32_t = flecs_ito_(
        ::core::mem::size_of::<uint32_t>() as size_t,
        flecs_signed_uint32_t__ != 0,
        (elem.offset_from(data) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        elem.offset_from(data) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (elem - data) to type uint32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as uint32_t;
    let mut cur: uint32_t = hole;
    loop {
        cur = cur.wrapping_add(1 as uint32_t) & mask;
        let mut key: uint64_t = (*data.offset(cur as isize)).id as uint64_t;
        if key == 0 {
            break;
        }
        let mut home: uint32_t = flecs_flatmap_slot(key, shift);
        if cur.wrapping_sub(home) & mask >= cur.wrapping_sub(hole) & mask {
            *data.offset(hole as isize) = *data.offset(cur as isize);
            hole = cur;
        }
    }
    memset(
        data.offset(hole as isize) as *mut ecs_graph_edge_t as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_graph_edge_t>() as ecs_size_t as size_t,
    );
    (*map).count -= 1;
}
#[inline]
unsafe extern "C" fn flecs_graph_edges_ensure(
    mut allocator: *mut ecs_allocator_t,
    mut map: *mut ecs_graph_edges_t,
    mut key: uint64_t,
) -> *mut ecs_graph_edge_t {
    if !(key != 0 as uint64_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"key != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            356 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if key != 0 as uint64_t {} else {
            __assert_fail(
                b"key != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                356 as ::core::ffi::c_uint,
                b"ecs_graph_edge_t *flecs_graph_edges_ensure(ecs_allocator_t *, ecs_graph_edges_t *, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*map).data.is_null() {
        flecs_graph_edges_rehash(allocator, map, FLECS_FLATMAP_MIN_SIZE_LOG2 as int32_t);
    } else if ((*map).count + 1 as int32_t) * 2 as int32_t
        > (if !(*map).data.is_null() {
            flecs_flatmap_mask((*map).shift).wrapping_add(1 as uint32_t) as int32_t
        } else {
            0 as int32_t
        })
    {
        flecs_graph_edges_rehash(
            allocator,
            map,
            flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                false_0 != 0,
                (64 as uint32_t).wrapping_sub((*map).shift).wrapping_add(1 as uint32_t)
                    as uint64_t,
                b"illegal conversion from value (64 - map->shift + 1) to type int32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int32_t,
        );
    }
    let mut elem: *mut ecs_graph_edge_t = flecs_graph_edges_find_slot(
        (*map).data,
        (*map).shift,
        key,
    );
    if (*elem).id == 0 {
        (*elem).id = key as ecs_id_t;
        (*map).count += 1;
    }
    return elem;
}
#[inline]
unsafe extern "C" fn flecs_graph_edges_get(
    mut map: *const ecs_graph_edges_t,
    mut key: uint64_t,
) -> *mut ecs_graph_edge_t {
    let mut data: *mut ecs_graph_edge_t = (*map).data;
    if data.is_null() {
        return ::core::ptr::null_mut::<ecs_graph_edge_t>();
    }
    let mut shift: uint32_t = (*map).shift;
    let mut slot: uint32_t = flecs_flatmap_slot(key, shift);
    loop {
        let mut elem: *mut ecs_graph_edge_t = data.offset(slot as isize)
            as *mut ecs_graph_edge_t;
        if (*elem).id == key {
            return elem;
        }
        if (*elem).id == 0 {
            return ::core::ptr::null_mut::<ecs_graph_edge_t>();
        }
        slot = slot.wrapping_add(1 as uint32_t) & flecs_flatmap_mask(shift);
    };
}
#[inline]
unsafe extern "C" fn flecs_graph_edges_find_slot(
    mut data: *mut ecs_graph_edge_t,
    mut shift: uint32_t,
    mut key: uint64_t,
) -> *mut ecs_graph_edge_t {
    let mut mask: uint32_t = flecs_flatmap_mask(shift);
    let mut slot: uint32_t = flecs_flatmap_slot(key, shift);
    while (*data.offset(slot as isize)).id != 0
        && (*data.offset(slot as isize)).id != key
    {
        slot = slot.wrapping_add(1 as uint32_t) & mask;
    }
    return data.offset(slot as isize) as *mut ecs_graph_edge_t;
}
unsafe extern "C" fn flecs_graph_incoming_add(
    mut world: *mut ecs_world_t,
    mut edge: *mut ecs_graph_edge_t,
    mut from: *mut ecs_table_t,
    mut remove: bool,
) {
    let mut incoming: *mut ecs_vec_t = (&raw mut (*(*(*edge).to)._).incoming
        as *mut ecs_vec_t)
        .offset(remove as isize) as *mut ecs_vec_t;
    ecs_vec_init_if(
        incoming,
        ::core::mem::size_of::<ecs_graph_incoming_t>() as ecs_size_t,
    );
    (*edge).incoming = ecs_vec_count(incoming);
    *(ecs_vec_append(
        &raw mut (*world).allocator,
        incoming,
        ::core::mem::size_of::<ecs_graph_incoming_t>() as ecs_size_t,
    ) as *mut ecs_graph_incoming_t)
        .offset(0 as ::core::ffi::c_int as isize) = ecs_graph_incoming_t {
        from: from,
        id: (*edge).id,
    };
}
unsafe extern "C" fn flecs_graph_incoming_remove(
    mut to: *mut ecs_table_t,
    mut index: int32_t,
    mut remove: bool,
) {
    let mut incoming: *mut ecs_vec_t = (&raw mut (*(*to)._).incoming as *mut ecs_vec_t)
        .offset(remove as isize) as *mut ecs_vec_t;
    let mut array: *mut ecs_graph_incoming_t = ecs_vec_first(incoming)
        as *mut ecs_graph_incoming_t;
    let mut last: int32_t = ecs_vec_count(incoming) - 1 as int32_t;
    if !(index <= last) {
        ecs_assert_log_(
            7 as int32_t,
            b"index <= last\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            380 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index <= last {} else {
            __assert_fail(
                b"index <= last\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                380 as ::core::ffi::c_uint,
                b"void flecs_graph_incoming_remove(ecs_table_t *, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if index != last {
        let mut moved: *mut ecs_graph_incoming_t = array.offset(index as isize)
            as *mut ecs_graph_incoming_t;
        *moved = *array.offset(last as isize);
        let mut edge: *mut ecs_graph_edge_t = flecs_graph_edges_get(
            flecs_graph_node_edges((*moved).from, remove),
            (*moved).id as uint64_t,
        );
        if edge.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"edge != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                387 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !edge.is_null() {} else {
                __assert_fail(
                    b"edge != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    387 as ::core::ffi::c_uint,
                    b"void flecs_graph_incoming_remove(ecs_table_t *, int32_t, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*edge).incoming == last) {
            ecs_assert_log_(
                7 as int32_t,
                b"edge->incoming == last\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                388 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*edge).incoming == last {} else {
                __assert_fail(
                    b"edge->incoming == last\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    388 as ::core::ffi::c_uint,
                    b"void flecs_graph_incoming_remove(ecs_table_t *, int32_t, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*edge).incoming = index;
    }
    ecs_vec_remove_last(incoming);
}
unsafe extern "C" fn flecs_graph_edge_remove(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
    mut remove: bool,
) {
    let mut edges: *mut ecs_graph_edges_t = flecs_graph_node_edges(table, remove);
    let mut edge: *mut ecs_graph_edge_t = flecs_graph_edges_get(edges, id as uint64_t);
    if edge.is_null() {
        return;
    }
    if (*edge).incoming != -(1 as int32_t) {
        flecs_graph_incoming_remove((*edge).to, (*edge).incoming, remove);
    }
    if !(*edge).diff.is_null() {
        flecs_table_diff_free(world, (*edge).diff);
    }
    flecs_graph_edges_remove_elem(edges, edge);
}
unsafe extern "C" fn flecs_init_table(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut prev: *mut ecs_table_t,
) {
    (*table).flags = EcsTableEmpty as ecs_flags32_t;
    (*table).dirty_state = ::core::ptr::null_mut::<int32_t>();
    (*(*table)._).lock = 0 as ::core::ffi::c_int as int32_t;
    (*(*table)._).generation = 0 as uint16_t;
    memset(
        &raw mut (*table).node as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_graph_node_t>() as ecs_size_t as size_t,
    );
    flecs_table_init(world, table, prev);
}
unsafe extern "C" fn flecs_table_new(
    mut world: *mut ecs_world_t,
    mut type_0: *mut ecs_type_t,
    mut table_elem: flecs_hashmap_result_t,
    mut prev: *mut ecs_table_t,
) -> *mut ecs_table_t {
    flecs_check_exclusive_world_access_write(world);
    let mut result: *mut ecs_table_t = flecs_sparse_add(
        &raw mut (*world).store.tables,
        ::core::mem::size_of::<ecs_table_t>() as ecs_size_t,
    ) as *mut ecs_table_t;
    if result.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"result != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            444 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !result.is_null() {} else {
            __assert_fail(
                b"result != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                444 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_new(ecs_world_t *, ecs_type_t *, flecs_hashmap_result_t, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*result)._ = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*world).allocator,
            ::core::mem::size_of::<ecs_table__t>() as ecs_size_t,
        ),
        b"ecs_table__t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_table__t;
    if (*result)._.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"result->_ != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            446 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*result)._.is_null() {} else {
            __assert_fail(
                b"result->_ != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                446 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_new(ecs_world_t *, ecs_type_t *, flecs_hashmap_result_t, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*result).id = flecs_sparse_last_id(&raw mut (*world).store.tables);
    (*result).type_0 = *type_0;
    if ecs_should_log(2 as int32_t) {
        let mut expr: *mut ::core::ffi::c_char = ecs_type_str(
            world,
            &raw mut (*result).type_0,
        );
        ecs_log_(
            2 as int32_t,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            475 as int32_t,
            b"#[green]table#[normal] [%s] #[green]created#[reset] with id %d\0"
                as *const u8 as *const ::core::ffi::c_char,
            expr,
            (*result).id,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(expr as *mut ::core::ffi::c_void);
    }
    ecs_log_push_(2 as int32_t);
    let ref mut fresh0 = *(table_elem.value as *mut *mut ecs_table_t);
    *fresh0 = result;
    *(table_elem.key as *mut ecs_type_t) = (*result).type_0;
    (*(*result)._).hash = table_elem.hash;
    flecs_init_table(world, result, prev);
    (*world).info.table_count += 1;
    (*world).info.table_create_total += 1;
    ecs_log_pop_(2 as int32_t);
    return result;
}
unsafe extern "C" fn flecs_table_ensure(
    mut world: *mut ecs_world_t,
    mut type_0: *mut ecs_type_t,
    mut own_type: bool,
    mut prev: *mut ecs_table_t,
) -> *mut ecs_table_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            507 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                507 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_ensure(ecs_world_t *, ecs_type_t *, _Bool, ecs_table_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            507 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                507 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_ensure(ecs_world_t *, ecs_type_t *, _Bool, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut id_count: int32_t = (*type_0).count;
    if id_count == 0 {
        return &raw mut (*world).store.root;
    }
    let mut table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
    let mut elem: flecs_hashmap_result_t = flecs_hashmap_ensure_(
        &raw mut (*world).store.table_map,
        ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
        type_0 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<*mut ecs_table_t>() as ecs_size_t,
    );
    table = *(elem.value as *mut *mut ecs_table_t);
    if !table.is_null() {
        if own_type {
            flecs_type_free(world, type_0);
        }
        return table;
    }
    if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"!(world->flags & EcsWorldReadonly)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            527 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int == 0
        {} else {
            __assert_fail(
                b"!(world->flags & (1u << 1))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                527 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_ensure(ecs_world_t *, ecs_type_t *, _Bool, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if own_type {
        return flecs_table_new(world, type_0, elem, prev);
    }
    let mut copy: ecs_type_t = flecs_type_copy(world, type_0);
    return flecs_table_new(world, &raw mut copy, elem, prev);
}
unsafe extern "C" fn flecs_id_is_alive(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
) -> bool {
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        if flecs_entity_index_get_alive(
            &raw mut (*world).store.entity_index,
            ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as uint64_t,
        ) == 0
        {
            return false_0 != 0;
        }
        if flecs_entity_index_get_alive(
            &raw mut (*world).store.entity_index,
            id as uint32_t as uint64_t,
        ) == 0
        {
            return false_0 != 0;
        }
        return true_0 != 0;
    } else {
        return flecs_entity_index_get_alive(
            &raw mut (*world).store.entity_index,
            (id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                as uint64_t,
        ) != 0 as uint64_t
    };
}
unsafe extern "C" fn flecs_table_diff_ids(
    mut world: *mut ecs_world_t,
    mut src: *const ecs_type_t,
    mut dst: *const ecs_type_t,
    mut result: *mut ecs_type_t,
) -> ecs_flags32_t {
    let mut flags: ecs_flags32_t = 0 as ecs_flags32_t;
    let mut count: int32_t = 0 as int32_t;
    let mut j: int32_t = 0 as int32_t;
    let mut i: int32_t = 0 as int32_t;
    while i < (*dst).count {
        let mut id: ecs_id_t = *(*dst).array.offset(i as isize);
        while j < (*src).count && *(*src).array.offset(j as isize) < id {
            j += 1;
        }
        if !(j < (*src).count && *(*src).array.offset(j as isize) == id) {
            if !(*result).array.is_null() {
                *(*result).array.offset(count as isize) = id;
            } else {
                flags |= flecs_id_flags_get(world, id);
            }
            count += 1;
        }
        i += 1;
    }
    (*result).count = count;
    return flags;
}
unsafe extern "C" fn flecs_add_with_property(
    mut world: *mut ecs_world_t,
    mut cr_with_wildcard: *mut ecs_component_record_t,
    mut dst_type: *mut ecs_type_t,
    mut dont_fragment_type: *mut ecs_type_t,
    mut r: ecs_entity_t,
    mut o: ecs_entity_t,
) {
    r = ecs_get_alive(world, r);
    let mut table: *mut ecs_table_t = ecs_get_table(world, r);
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            600 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                600 as ::core::ffi::c_uint,
                b"void flecs_add_with_property(ecs_world_t *, ecs_component_record_t *, ecs_type_t *, ecs_type_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(
        cr_with_wildcard,
        table,
    );
    if !tr.is_null() {
        let mut i: int32_t = (*tr).index as int32_t;
        let mut end: int32_t = i + (*tr).count as int32_t;
        let mut ids: *mut ecs_id_t = (*table).type_0.array;
        while i < end {
            let mut id: ecs_id_t = *ids.offset(i as isize);
            if !(((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWith)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ECS_PAIR_FIRST(id) == EcsWith\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    610 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if ((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWith
                {} else {
                    __assert_fail(
                        b"(((uint32_t)((id & (~(0xFFull << 60))) >> 32))) == EcsWith\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        610 as ::core::ffi::c_uint,
                        b"void flecs_add_with_property(ecs_world_t *, ecs_component_record_t *, ecs_type_t *, ecs_type_t *, ecs_entity_t, ecs_entity_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut ra: ecs_id_t = id as uint32_t as ecs_id_t;
            let mut a: ecs_id_t = ecs_get_alive(world, ra as ecs_entity_t) as ecs_id_t;
            if o != 0 {
                a = ECS_PAIR
                    | (ra << 32 as ::core::ffi::c_int)
                        .wrapping_add(o as uint32_t as ecs_id_t);
            }
            let mut check_id: ecs_id_t = if a as ::core::ffi::c_ulonglong
                & ECS_ID_FLAGS_MASK == ECS_PAIR as ::core::ffi::c_ulonglong
                || a as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
            {
                ECS_PAIR
                    | ((((a as ::core::ffi::c_ulonglong
                        & !((0xff as ::core::ffi::c_ulonglong)
                            << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                        as uint32_t as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
            } else {
                a
            };
            let mut a_cr: *mut ecs_component_record_t = flecs_components_ensure(
                world,
                check_id,
            );
            if (*a_cr).flags & EcsIdDontFragment as ecs_flags32_t == 0 {
                if !dst_type.is_null() {
                    flecs_type_add(world, dst_type, a);
                }
            } else if !dont_fragment_type.is_null() {
                if check_id != a {
                    flecs_components_ensure(world, a);
                }
                flecs_type_add(world, dont_fragment_type, a);
            }
            flecs_add_with_property(
                world,
                cr_with_wildcard,
                dst_type,
                dont_fragment_type,
                ra as ecs_entity_t,
                o,
            );
            i += 1;
        }
    }
}
unsafe extern "C" fn flecs_table_graph_id_flags(
    mut cr: *const ecs_component_record_t,
    mut id: ecs_id_t,
) -> ecs_flags32_t {
    if (id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        && !(*(*cr).pair).parent.is_null()
    {
        return (*(*(*cr).pair).parent).flags;
    }
    return (*cr).flags;
}
unsafe extern "C" fn flecs_compute_table_diff(
    mut world: *mut ecs_world_t,
    mut node: *mut ecs_table_t,
    mut next: *mut ecs_table_t,
    mut edge: *mut ecs_graph_edge_t,
    mut id: ecs_id_t,
    mut is_remove: bool,
) {
    if !flecs_id_is_alive(world, id) {
        return;
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_ensure(world, id);
    let mut dont_fragment: ecs_type_t = ecs_type_t {
        array: ::core::ptr::null_mut::<ecs_id_t>(),
        count: 0,
    };
    if !is_remove && (*cr).flags & EcsIdWith as ecs_flags32_t != 0 {
        let mut r: ecs_entity_t = id as ecs_entity_t;
        let mut o: ecs_entity_t = 0 as ecs_entity_t;
        if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            r = ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
            o = id as uint32_t as ecs_entity_t;
        }
        flecs_add_with_property(
            world,
            flecs_components_get(
                world,
                ECS_PAIR
                    | (EcsWith << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            ),
            ::core::ptr::null_mut::<ecs_type_t>(),
            &raw mut dont_fragment,
            r,
            o,
        );
    }
    let mut added: ecs_type_t = ecs_type_t {
        array: ::core::ptr::null_mut::<ecs_id_t>(),
        count: 0,
    };
    let mut removed: ecs_type_t = ecs_type_t {
        array: ::core::ptr::null_mut::<ecs_id_t>(),
        count: 0,
    };
    let mut added_flags: ecs_flags32_t = flecs_table_diff_ids(
        world,
        &raw mut (*node).type_0,
        &raw mut (*next).type_0,
        &raw mut added,
    ) & EcsTableAddEdgeFlags as ecs_flags32_t;
    let mut removed_flags: ecs_flags32_t = flecs_table_diff_ids(
        world,
        &raw mut (*next).type_0,
        &raw mut (*node).type_0,
        &raw mut removed,
    ) & EcsTableRemoveEdgeFlags as ecs_flags32_t;
    if id & ECS_PAIR != 0
        && ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
    {
        if added.count != 0 {
            added_flags = (added_flags as ::core::ffi::c_uint | EcsTableEdgeReparent)
                as ecs_flags32_t;
        } else if removed.count != 0 {
            removed_flags = (removed_flags as ::core::ffi::c_uint | EcsTableEdgeReparent)
                as ecs_flags32_t;
        }
    } else if (*next).flags & EcsTableHasParent as ecs_flags32_t != 0
        && (*node).flags & EcsTableHasChildOf as ecs_flags32_t != 0
        && (*next).flags & EcsTableHasChildOf as ecs_flags32_t == 0
    {
        removed_flags = (removed_flags as ::core::ffi::c_uint | EcsTableEdgeReparent)
            as ecs_flags32_t;
    }
    let mut only_id: bool = if is_remove as ::core::ffi::c_int != 0 {
        (added.count == 0 && removed.count == 1 as int32_t && !ecs_id_is_wildcard(id))
            as ::core::ffi::c_int
    } else {
        (removed.count == 0 && added.count == 1 as int32_t) as ::core::ffi::c_int
    } != 0;
    if only_id as ::core::ffi::c_int != 0 && dont_fragment.count == 0 {
        (*edge).flags = if is_remove as ::core::ffi::c_int != 0 {
            removed_flags
        } else {
            added_flags
        };
        return;
    }
    let mut diff: *mut ecs_table_diff_t = flecs_table_diff_new(
        world,
        added.count + dont_fragment.count,
        removed.count,
    );
    flecs_table_diff_ids(
        world,
        &raw mut (*node).type_0,
        &raw mut (*next).type_0,
        &raw mut (*diff).added,
    );
    flecs_table_diff_ids(
        world,
        &raw mut (*next).type_0,
        &raw mut (*node).type_0,
        &raw mut (*diff).removed,
    );
    if dont_fragment.count != 0 {
        memcpy(
            (*diff).added.array.offset((*diff).added.count as isize) as *mut ecs_id_t
                as *mut ::core::ffi::c_void,
            dont_fragment.array as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                .wrapping_mul(dont_fragment.count as size_t),
        );
        (*diff).added.count += dont_fragment.count;
        added_flags = (added_flags as ::core::ffi::c_uint
            | (EcsTableEdgeDontFragment | EcsTableHasSparse)) as ecs_flags32_t;
        flecs_type_free(world, &raw mut dont_fragment);
    }
    (*diff).added_flags = added_flags;
    (*diff).removed_flags = removed_flags;
    (*edge).diff = diff;
}
unsafe extern "C" fn flecs_add_overrides_for_base(
    mut world: *mut ecs_world_t,
    mut dst_type: *mut ecs_type_t,
    mut pair: ecs_id_t,
) {
    let mut base: ecs_entity_t = ecs_get_alive(world, pair as uint32_t as ecs_entity_t);
    if !(base != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"base != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            725 as int32_t,
            b"target of IsA pair is not alive\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if base != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"base != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                725 as ::core::ffi::c_uint,
                b"void flecs_add_overrides_for_base(ecs_world_t *, ecs_type_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut base_table: *mut ecs_table_t = ecs_get_table(world, base);
    if base_table.is_null() {
        return;
    }
    let mut ids: *mut ecs_id_t = (*base_table).type_0.array;
    let mut flags: ecs_flags32_t = (*base_table).flags;
    if flags & EcsTableHasOverrides as ecs_flags32_t != 0 {
        let mut i: int32_t = 0;
        let mut count: int32_t = (*base_table).type_0.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut id: ecs_id_t = *ids.offset(i as isize);
            let mut to_add: ecs_id_t = 0 as ecs_id_t;
            if id & ECS_AUTO_OVERRIDE != 0 {
                to_add = id & !ECS_AUTO_OVERRIDE;
                let mut cr_flags: ecs_flags32_t = flecs_component_get_flags(
                    world,
                    to_add,
                );
                if cr_flags & EcsIdDontFragment as ecs_flags32_t != 0 {
                    to_add = 0 as ecs_id_t;
                    (*base_table).flags = ((*base_table).flags as ::core::ffi::c_uint
                        | EcsTableOverrideDontFragment) as ecs_flags32_t;
                }
            } else {
                let mut tr: *mut ecs_table_record_t = (*(*base_table)._)
                    .records
                    .offset(i as isize) as *mut ecs_table_record_t;
                if [
                    EcsCopy,
                    EcsCopy,
                    EcsInherit,
                    0 as ::core::ffi::c_int as ecs_entity_t,
                    EcsDontInherit,
                ][(((*(*tr).hdr.cr).flags & EcsIdOnInstantiateMask as ecs_flags32_t)
                    >> 6 as ::core::ffi::c_int) as usize] == EcsCopy
                {
                    to_add = id;
                }
            }
            if to_add != 0 {
                let mut wc: ecs_id_t = ECS_PAIR
                    | ((((to_add as ::core::ffi::c_ulonglong
                        & !((0xff as ::core::ffi::c_ulonglong)
                            << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                        as uint32_t as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
                let mut exclusive: bool = false_0 != 0;
                if to_add as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_PAIR as ::core::ffi::c_ulonglong
                    || to_add as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
                {
                    let mut cr: *mut ecs_component_record_t = flecs_components_get(
                        world,
                        wc,
                    );
                    if !cr.is_null() {
                        exclusive = (*cr).flags & EcsIdExclusive as ecs_flags32_t
                            != 0 as ecs_flags32_t;
                    }
                }
                if !exclusive {
                    flecs_type_add(world, dst_type, to_add);
                } else {
                    let mut column: int32_t = flecs_type_find(dst_type, wc) as int32_t;
                    if column == -(1 as int32_t) {
                        flecs_type_add(world, dst_type, to_add);
                    }
                }
            }
            i += 1;
        }
    }
    if flags & EcsTableHasIsA as ecs_flags32_t != 0 {
        let mut tr_0: *const ecs_table_record_t = flecs_component_get_table(
            (*world).cr_isa_wildcard,
            base_table,
        );
        if tr_0.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"tr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                784 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !tr_0.is_null() {} else {
                __assert_fail(
                    b"tr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    784 as ::core::ffi::c_uint,
                    b"void flecs_add_overrides_for_base(ecs_world_t *, ecs_type_t *, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut i_0: int32_t = (*tr_0).index as int32_t;
        let mut end: int32_t = i_0 + (*tr_0).count as int32_t;
        while i_0 != end {
            flecs_add_overrides_for_base(world, dst_type, *ids.offset(i_0 as isize));
            i_0 += 1;
        }
    }
}
unsafe extern "C" fn flecs_find_table_with(
    mut world: *mut ecs_world_t,
    mut node: *mut ecs_table_t,
    mut with: ecs_id_t,
) -> *mut ecs_table_t {
    ecs_make_alive_id(world, with);
    let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    let mut r: ecs_entity_t = 0 as ecs_entity_t;
    let mut o: ecs_entity_t = 0 as ecs_entity_t;
    let mut dst_type: ecs_type_t = ecs_type_t {
        array: ::core::ptr::null_mut::<ecs_id_t>(),
        count: 0,
    };
    let mut replaced: bool = false_0 != 0;
    if with as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || with as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        r = ((with as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
        o = with as uint32_t as ecs_entity_t;
        cr = flecs_components_ensure(
            world,
            ECS_PAIR
                | (r << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        );
        if (*cr).flags & EcsIdExclusive as ecs_flags32_t != 0 {
            let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, node);
            if !tr.is_null() {
                dst_type = flecs_type_copy(world, &raw mut (*node).type_0);
                if dst_type.array.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"dst_type.array != NULL\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        815 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if !dst_type.array.is_null() {} else {
                        __assert_fail(
                            b"dst_type.array != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            815 as ::core::ffi::c_uint,
                            b"ecs_table_t *flecs_find_table_with(ecs_world_t *, ecs_table_t *, ecs_id_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                *dst_type.array.offset((*tr).index as isize) = with;
                replaced = true_0 != 0;
            }
        }
    } else {
        cr = flecs_components_ensure(world, with);
        r = with as ecs_entity_t;
    }
    if !replaced {
        let mut res: ::core::ffi::c_int = flecs_type_new_with(
            world,
            &raw mut dst_type,
            &raw mut (*node).type_0,
            with,
        );
        if res == -(1 as ::core::ffi::c_int) {
            return node;
        }
    }
    if r == EcsIsA {
        flecs_add_overrides_for_base(world, &raw mut dst_type, with);
    } else if r == EcsChildOf {
        o = ecs_get_alive(world, o);
        if ecs_has_id(world, o, EcsPrefab as ecs_id_t) {
            flecs_type_add(world, &raw mut dst_type, EcsPrefab as ecs_id_t);
        }
    }
    if (*cr).flags & EcsIdWith as ecs_flags32_t != 0 {
        let mut cr_with_wildcard: *mut ecs_component_record_t = flecs_components_get(
            world,
            ECS_PAIR
                | (EcsWith << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        );
        flecs_add_with_property(
            world,
            cr_with_wildcard,
            &raw mut dst_type,
            ::core::ptr::null_mut::<ecs_type_t>(),
            r,
            o,
        );
    }
    if with == FLECS_IDEcsParentID_ {
        if (*node).flags & EcsTableHasChildOf as ecs_flags32_t != 0 {
            flecs_type_remove(
                world,
                &raw mut dst_type,
                ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            );
        }
    } else if ((with as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
    {
        if (*node).flags & EcsTableHasParent as ecs_flags32_t != 0 {
            flecs_type_remove(
                world,
                &raw mut dst_type,
                FLECS_IDEcsParentID_ as ecs_id_t,
            );
            flecs_type_remove(
                world,
                &raw mut dst_type,
                ECS_PAIR
                    | (EcsParentDepth << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            );
        }
    }
    return flecs_table_ensure(world, &raw mut dst_type, true_0 != 0, node);
}
unsafe extern "C" fn flecs_find_table_without(
    mut world: *mut ecs_world_t,
    mut node: *mut ecs_table_t,
    mut without: ecs_id_t,
) -> *mut ecs_table_t {
    let mut dst_type: ecs_type_t = ecs_type_t {
        array: ::core::ptr::null_mut::<ecs_id_t>(),
        count: 0,
    };
    let mut res: ::core::ffi::c_int = flecs_type_new_without(
        world,
        &raw mut dst_type,
        &raw mut (*node).type_0,
        without,
    );
    if res == -(1 as ::core::ffi::c_int) {
        return node;
    }
    if without == FLECS_IDEcsParentID_ {
        flecs_type_remove(
            world,
            &raw mut dst_type,
            ECS_PAIR
                | (EcsParentDepth << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        );
    }
    return flecs_table_ensure(world, &raw mut dst_type, true_0 != 0, node);
}
unsafe extern "C" fn flecs_table_create_edge(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
    mut remove: bool,
) -> *mut ecs_graph_edge_t {
    let mut to: *mut ecs_table_t = if remove as ::core::ffi::c_int != 0 {
        flecs_find_table_without(world, table, id)
    } else {
        flecs_find_table_with(world, table, id)
    };
    let mut result: ecs_graph_edge_t = ecs_graph_edge_t {
        id: id,
        to: to,
        diff: ::core::ptr::null_mut::<ecs_table_diff_t>(),
        flags: 0,
        incoming: -(1 as int32_t),
    };
    if table != to {
        flecs_compute_table_diff(world, table, to, &raw mut result, id, remove);
    }
    let mut edge: *mut ecs_graph_edge_t = flecs_graph_edges_ensure(
        &raw mut (*world).allocator,
        flecs_graph_node_edges(table, remove),
        id as uint64_t,
    );
    if !(*edge).to.is_null() {
        if !result.diff.is_null() {
            flecs_table_diff_free(world, result.diff);
        }
        return edge;
    }
    *edge = result;
    if table != to {
        flecs_graph_incoming_add(world, edge, table, remove);
    }
    return edge;
}
unsafe extern "C" fn flecs_table_traverse_dont_fragment(
    mut world: *mut ecs_world_t,
    mut id_ptr: *mut ecs_id_t,
    mut diff: *mut ecs_table_diff_t,
    mut remove: bool,
) -> bool {
    let mut id: ecs_id_t = *id_ptr.offset(0 as ::core::ffi::c_int as isize);
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
    if cr.is_null() {
        if remove {
            *diff = ecs_table_diff_t {
                added: ecs_type_t {
                    array: ::core::ptr::null_mut::<ecs_id_t>(),
                    count: 0,
                },
                removed: ecs_type_t {
                    array: ::core::ptr::null_mut::<ecs_id_t>(),
                    count: 0,
                },
                added_flags: 0,
                removed_flags: 0,
            };
            return true_0 != 0;
        }
        ecs_make_alive_id(world, id);
        cr = flecs_components_ensure(world, id);
    }
    let mut flags: ecs_flags32_t = flecs_table_graph_id_flags(cr, id);
    if flags & EcsIdDontFragment as ecs_flags32_t == 0 {
        return false_0 != 0;
    }
    if remove {
        *diff = ecs_table_diff_t {
            added: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            removed: ecs_type_t {
                array: id_ptr,
                count: 1 as int32_t,
            },
            added_flags: 0,
            removed_flags: EcsTableEdgeDontFragment as ecs_flags32_t
                | EcsTableHasSparse as ecs_flags32_t,
        };
    } else if flags & EcsIdWith as ecs_flags32_t != 0 {
        if (*cr).dont_fragment_with.count == 0 {
            let mut r: ecs_entity_t = id as ecs_entity_t;
            let mut o: ecs_entity_t = 0 as ecs_entity_t;
            if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_PAIR as ::core::ffi::c_ulonglong
                || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
            {
                r = ((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
                o = id as uint32_t as ecs_entity_t;
            }
            flecs_add_with_property(
                world,
                flecs_components_get(
                    world,
                    ECS_PAIR
                        | (EcsWith << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                ),
                ::core::ptr::null_mut::<ecs_type_t>(),
                &raw mut (*cr).dont_fragment_with,
                r,
                o,
            );
            flecs_type_add(world, &raw mut (*cr).dont_fragment_with, id);
        }
        *diff = ecs_table_diff_t {
            added: (*cr).dont_fragment_with,
            removed: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            added_flags: EcsTableEdgeDontFragment as ecs_flags32_t
                | EcsTableHasSparse as ecs_flags32_t,
            removed_flags: 0,
        };
    } else {
        *diff = ecs_table_diff_t {
            added: ecs_type_t {
                array: id_ptr,
                count: 1 as int32_t,
            },
            removed: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            added_flags: EcsTableEdgeDontFragment as ecs_flags32_t
                | EcsTableHasSparse as ecs_flags32_t,
            removed_flags: 0,
        };
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_table_edge_traverse(
    mut edge: *const ecs_graph_edge_t,
    mut node: *mut ecs_table_t,
    mut id_ptr: *mut ecs_id_t,
    mut diff: *mut ecs_table_diff_t,
    mut remove: bool,
) -> *mut ecs_table_t {
    let mut to: *mut ecs_table_t = (*edge).to;
    if !(*edge).diff.is_null() {
        *diff = *(*edge).diff;
    } else if node != to {
        if remove {
            (*diff).added.count = 0 as ::core::ffi::c_int as int32_t;
            (*diff).removed.array = id_ptr;
            (*diff).removed.count = 1 as ::core::ffi::c_int as int32_t;
            (*diff).removed_flags = (*edge).flags;
        } else {
            (*diff).added.array = id_ptr;
            (*diff).added.count = 1 as ::core::ffi::c_int as int32_t;
            (*diff).removed.count = 0 as ::core::ffi::c_int as int32_t;
            (*diff).added_flags = (*edge).flags;
        }
    }
    return to;
}
#[inline(never)]
unsafe extern "C" fn flecs_table_traverse_new_edge(
    mut world: *mut ecs_world_t,
    mut node: *mut ecs_table_t,
    mut id_ptr: *mut ecs_id_t,
    mut diff: *mut ecs_table_diff_t,
    mut remove: bool,
) -> *mut ecs_table_t {
    if flecs_table_traverse_dont_fragment(world, id_ptr, diff, remove) {
        return node;
    }
    let mut edge: *mut ecs_graph_edge_t = flecs_table_create_edge(
        world,
        node,
        *id_ptr.offset(0 as ::core::ffi::c_int as isize),
        remove,
    );
    if (*edge).to.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"edge->to != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1019 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*edge).to.is_null() {} else {
            __assert_fail(
                b"edge->to != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1019 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_new_edge(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_table_edge_traverse(edge, node, id_ptr, diff, remove);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_traverse_remove(
    mut world: *mut ecs_world_t,
    mut node: *mut ecs_table_t,
    mut id_ptr: *mut ecs_id_t,
    mut diff: *mut ecs_table_diff_t,
) -> *mut ecs_table_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1029 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1029 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_remove(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1029 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1029 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_remove(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if node.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"node != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1030 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !node.is_null() {} else {
            __assert_fail(
                b"node != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1030 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_remove(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if id_ptr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"id_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1033 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !id_ptr.is_null() {} else {
            __assert_fail(
                b"id_ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1033 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_remove(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*id_ptr.offset(0 as ::core::ffi::c_int as isize) != 0 as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"id_ptr[0] != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1034 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if *id_ptr.offset(0 as ::core::ffi::c_int as isize) != 0 as ecs_id_t {} else {
            __assert_fail(
                b"id_ptr[0] != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1034 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_remove(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut edge: *mut ecs_graph_edge_t = flecs_graph_edges_get(
        &raw mut (*node).node.remove,
        *id_ptr.offset(0 as ::core::ffi::c_int as isize) as uint64_t,
    );
    if edge.is_null() {
        return flecs_table_traverse_new_edge(world, node, id_ptr, diff, true_0 != 0);
    }
    return flecs_table_edge_traverse(edge, node, id_ptr, diff, true_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn flecs_table_traverse_add(
    mut world: *mut ecs_world_t,
    mut node: *mut ecs_table_t,
    mut id_ptr: *mut ecs_id_t,
    mut diff: *mut ecs_table_diff_t,
) -> *mut ecs_table_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1053 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1053 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_add(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1053 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1053 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_add(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if diff.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"diff != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1054 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !diff.is_null() {} else {
            __assert_fail(
                b"diff != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1054 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_add(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if node.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"node != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1055 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !node.is_null() {} else {
            __assert_fail(
                b"node != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1055 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_add(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if id_ptr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"id_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1058 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !id_ptr.is_null() {} else {
            __assert_fail(
                b"id_ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1058 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_add(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*id_ptr.offset(0 as ::core::ffi::c_int as isize) != 0 as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"id_ptr[0] != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1059 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if *id_ptr.offset(0 as ::core::ffi::c_int as isize) != 0 as ecs_id_t {} else {
            __assert_fail(
                b"id_ptr[0] != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1059 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_traverse_add(ecs_world_t *, ecs_table_t *, ecs_id_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut edge: *mut ecs_graph_edge_t = flecs_graph_edges_get(
        &raw mut (*node).node.add,
        *id_ptr.offset(0 as ::core::ffi::c_int as isize) as uint64_t,
    );
    if edge.is_null() {
        return flecs_table_traverse_new_edge(world, node, id_ptr, diff, false_0 != 0);
    }
    return flecs_table_edge_traverse(edge, node, id_ptr, diff, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_find_or_create(
    mut world: *mut ecs_world_t,
    mut type_0: *mut ecs_type_t,
) -> *mut ecs_table_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1076 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1076 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_find_or_create(ecs_world_t *, ecs_type_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1076 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1076 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_table_find_or_create(ecs_world_t *, ecs_type_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_table_ensure(
        world,
        type_0,
        false_0 != 0,
        ::core::ptr::null_mut::<ecs_table_t>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_init_root_table(mut world: *mut ecs_world_t) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1083 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1083 as ::core::ffi::c_uint,
                b"void flecs_init_root_table(ecs_world_t *)\0" as *const u8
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
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1083 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1083 as ::core::ffi::c_uint,
                b"void flecs_init_root_table(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*world).store.root.type_0 = ecs_type_t {
        array: ::core::ptr::null_mut::<ecs_id_t>(),
        count: 0,
    };
    (*world).store.root._ = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*world).allocator,
            ::core::mem::size_of::<ecs_table__t>() as ecs_size_t,
        ),
        b"ecs_table__t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_table__t;
    flecs_init_table(
        world,
        &raw mut (*world).store.root,
        ::core::ptr::null_mut::<ecs_table_t>(),
    );
    let mut new_id: uint64_t = flecs_sparse_new_id(&raw mut (*world).store.tables);
    if !(new_id == 0 as uint64_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"new_id == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1091 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if new_id == 0 as uint64_t {} else {
            __assert_fail(
                b"new_id == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1091 as ::core::ffi::c_uint,
                b"void flecs_init_root_table(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
unsafe extern "C" fn flecs_type_has_match(
    mut type_0: *const ecs_type_t,
    mut id: ecs_id_t,
) -> bool {
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*type_0).count {
        if ecs_id_match(*(*type_0).array.offset(i as isize), id) {
            return true_0 != 0;
        }
        i += 1;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_graph_edge_add_flags(
    mut edge: *mut ecs_graph_edge_t,
    mut id: ecs_id_t,
    mut flags: ecs_flags32_t,
    mut remove: bool,
) {
    let mut diff: *mut ecs_table_diff_t = (*edge).diff;
    if diff.is_null() {
        if id == EcsAny || ecs_id_match((*edge).id, id) as ::core::ffi::c_int != 0 {
            (*edge).flags |= flags;
        }
    } else if remove {
        if id == EcsAny
            || flecs_type_has_match(&raw mut (*diff).removed, id) as ::core::ffi::c_int
                != 0
        {
            (*diff).removed_flags |= flags;
        }
    } else if id == EcsAny
        || flecs_type_has_match(&raw mut (*diff).added, id) as ::core::ffi::c_int != 0
    {
        (*diff).added_flags |= flags;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_edges_add_flags(
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
    mut flags: ecs_flags32_t,
) {
    if flags == EcsTableHasOnAdd as ecs_flags32_t
        || flags == EcsTableHasUpNotify as ecs_flags32_t
    {
        let mut incoming: *const ecs_vec_t = (&raw mut (*(*table)._).incoming
            as *mut ecs_vec_t)
            .offset(0 as ::core::ffi::c_int as isize) as *mut ecs_vec_t;
        let mut array: *const ecs_graph_incoming_t = ecs_vec_first(incoming)
            as *mut ecs_graph_incoming_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(incoming);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut edge: *mut ecs_graph_edge_t = flecs_graph_edges_get(
                &raw mut (*(*array.offset(i as isize)).from).node.add,
                (*array.offset(i as isize)).id as uint64_t,
            );
            if edge.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"edge != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1144 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !edge.is_null() {} else {
                    __assert_fail(
                        b"edge != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1144 as ::core::ffi::c_uint,
                        b"void flecs_table_edges_add_flags(ecs_table_t *, ecs_id_t, ecs_flags32_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            flecs_graph_edge_add_flags(edge, id, flags, false_0 != 0);
            i += 1;
        }
    }
    if flags == EcsTableHasOnRemove as ecs_flags32_t
        || flags == EcsTableHasUpNotify as ecs_flags32_t
    {
        let mut edges: *mut ecs_graph_edges_t = &raw mut (*table).node.remove;
        let mut i_0: int32_t = 0;
        let mut size: int32_t = if !(*edges).data.is_null() {
            flecs_flatmap_mask((*edges).shift).wrapping_add(1 as uint32_t) as int32_t
        } else {
            0 as int32_t
        };
        i_0 = 0 as ::core::ffi::c_int as int32_t;
        while i_0 < size {
            let mut edge_0: *mut ecs_graph_edge_t = (*edges).data.offset(i_0 as isize)
                as *mut ecs_graph_edge_t;
            if (*edge_0).id != 0 {
                flecs_graph_edge_add_flags(edge_0, id, flags, true_0 != 0);
            }
            i_0 += 1;
        }
    }
}
unsafe extern "C" fn flecs_table_clear_edge_set(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut remove: bool,
) {
    let mut edges: *mut ecs_graph_edges_t = flecs_graph_node_edges(table, remove);
    if !(*edges).data.is_null() {
        let mut i: int32_t = 0;
        let mut size: int32_t = if !(*edges).data.is_null() {
            flecs_flatmap_mask((*edges).shift).wrapping_add(1 as uint32_t) as int32_t
        } else {
            0 as int32_t
        };
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < size {
            let mut edge: *mut ecs_graph_edge_t = (*edges).data.offset(i as isize)
                as *mut ecs_graph_edge_t;
            if !((*edge).id == 0) {
                if (*edge).incoming != -(1 as int32_t) {
                    flecs_graph_incoming_remove((*edge).to, (*edge).incoming, remove);
                }
                if !(*edge).diff.is_null() {
                    flecs_table_diff_free(world, (*edge).diff);
                }
            }
            i += 1;
        }
        flecs_graph_edges_fini(&raw mut (*world).allocator, edges);
    }
    let mut incoming: *mut ecs_vec_t = (&raw mut (*(*table)._).incoming
        as *mut ecs_vec_t)
        .offset(remove as isize) as *mut ecs_vec_t;
    let mut array: *mut ecs_graph_incoming_t = ecs_vec_first(incoming)
        as *mut ecs_graph_incoming_t;
    let mut i_0: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(incoming);
    i_0 = 0 as ::core::ffi::c_int as int32_t;
    while i_0 < count {
        let mut from: *mut ecs_graph_edges_t = flecs_graph_node_edges(
            (*array.offset(i_0 as isize)).from,
            remove,
        );
        let mut edge_0: *mut ecs_graph_edge_t = flecs_graph_edges_get(
            from,
            (*array.offset(i_0 as isize)).id as uint64_t,
        );
        if edge_0.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"edge != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1195 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !edge_0.is_null() {} else {
                __assert_fail(
                    b"edge != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1195 as ::core::ffi::c_uint,
                    b"void flecs_table_clear_edge_set(ecs_world_t *, ecs_table_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*edge_0).to == table) {
            ecs_assert_log_(
                7 as int32_t,
                b"edge->to == table\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1196 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*edge_0).to == table {} else {
                __assert_fail(
                    b"edge->to == table\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1196 as ::core::ffi::c_uint,
                    b"void flecs_table_clear_edge_set(ecs_world_t *, ecs_table_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*edge_0).diff.is_null() {
            flecs_table_diff_free(world, (*edge_0).diff);
        }
        flecs_graph_edges_remove_elem(from, edge_0);
        i_0 += 1;
    }
    ecs_vec_fini(
        &raw mut (*world).allocator,
        incoming,
        ::core::mem::size_of::<ecs_graph_incoming_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_clear_edges(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    flecs_table_clear_edge_set(world, table, false_0 != 0);
    flecs_table_clear_edge_set(world, table, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_clear_edges_for_base(
    mut world: *mut ecs_world_t,
    mut base: ecs_entity_t,
) {
    let mut id: ecs_id_t = ECS_PAIR
        | (EcsIsA << 32 as ::core::ffi::c_int)
            .wrapping_add(base as uint32_t as ecs_id_t);
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
    if cr.is_null() {
        return;
    }
    let mut it: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
        elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        remaining: 0,
        cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        flags: 0,
    };
    if !flecs_table_cache_iter(
        &raw mut (*cr).cache,
        &raw mut it,
        EcsTableEmpty as ecs_flags32_t | EcsTableNotEmpty as ecs_flags32_t,
    ) {
        return;
    }
    let mut elem: *const ecs_table_cache_elem_t = ::core::ptr::null::<
        ecs_table_cache_elem_t,
    >();
    loop {
        elem = flecs_table_cache_next(&raw mut it);
        if elem.is_null() {
            break;
        }
        let mut table: *mut ecs_table_t = (*(*elem).tr).hdr.table;
        let mut incoming: *mut ecs_vec_t = (&raw mut (*(*table)._).incoming
            as *mut ecs_vec_t)
            .offset(0 as ::core::ffi::c_int as isize) as *mut ecs_vec_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = 0;
        i = ecs_vec_count(incoming) - 1 as int32_t;
        while i >= 0 as int32_t {
            let mut in_0: *mut ecs_graph_incoming_t = ecs_vec_get(
                incoming,
                ::core::mem::size_of::<ecs_graph_incoming_t>() as ecs_size_t,
                i,
            ) as *mut ecs_graph_incoming_t;
            if (*in_0).id == id {
                flecs_graph_edge_remove(world, (*in_0).from, id, false_0 != 0);
            }
            i -= 1;
        }
        if (*(*table)._).traversable_count == 0 {
            continue;
        }
        let mut entities: *const ecs_entity_t = ecs_table_entities(table);
        count = ecs_table_count(table);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut r: *mut ecs_record_t = flecs_entities_get(
                world,
                *entities.offset(i as isize),
            );
            if (*r).row & EcsEntityIsBase as uint32_t != 0 {
                flecs_table_clear_edges_for_base(world, *entities.offset(i as isize));
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_find_table_add(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
    mut diff: *mut ecs_table_diff_builder_t,
) -> *mut ecs_table_t {
    let mut temp_diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    table = flecs_table_traverse_add(world, table, &raw mut id, &raw mut temp_diff);
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1269 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table_graph.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1269 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_find_table_add(ecs_world_t *, ecs_table_t *, ecs_id_t, ecs_table_diff_builder_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_table_diff_build_append_table(world, diff, &raw mut temp_diff);
    return table;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_add_id(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
) -> *mut ecs_table_t {
    let mut diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    table = if !table.is_null() { table } else { &raw mut (*world).store.root };
    return flecs_table_traverse_add(world, table, &raw mut id, &raw mut diff);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_remove_id(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
) -> *mut ecs_table_t {
    let mut diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    table = if !table.is_null() { table } else { &raw mut (*world).store.root };
    return flecs_table_traverse_remove(world, table, &raw mut id, &raw mut diff);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_find(
    mut world: *mut ecs_world_t,
    mut ids: *const ecs_id_t,
    mut id_count: int32_t,
) -> *mut ecs_table_t {
    let mut type_0: ecs_type_t = ecs_type_t {
        array: ids as uintptr_t as *mut ecs_id_t,
        count: id_count,
    };
    return flecs_table_ensure(
        world,
        &raw mut type_0,
        false_0 != 0,
        ::core::ptr::null_mut::<ecs_table_t>(),
    );
}

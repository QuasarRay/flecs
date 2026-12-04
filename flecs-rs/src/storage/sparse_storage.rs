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
    fn flecs_sparse_remove(
        sparse: *mut ecs_sparse_t,
        size: ecs_size_t,
        id: uint64_t,
    ) -> bool;
    fn flecs_sparse_get_dense(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn flecs_sparse_has(sparse: *const ecs_sparse_t, id: uint64_t) -> bool;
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
    fn flecs_sparse_ids(sparse: *const ecs_sparse_t) -> *const uint64_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_type_info_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_type_info_dtor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_type_info_copy_ctor(
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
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
    static EcsWildcard: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsOnAdd: ecs_entity_t;
    static EcsOnRemove: ecs_entity_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
    fn ecs_search_relation(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        offset: int32_t,
        component: ecs_id_t,
        rel: ecs_entity_t,
        flags: ecs_flags64_t,
        tgt_out: *mut ecs_entity_t,
        component_out: *mut ecs_id_t,
        tr_out: *mut *mut ecs_table_record_t,
    ) -> int32_t;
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
    fn flecs_component_first_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_second_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_type_add(world: *mut ecs_world_t, type_0: *mut ecs_type_t, add: ecs_id_t);
    fn flecs_type_remove_ignoring_generation(
        world: *mut ecs_world_t,
        type_0: *mut ecs_type_t,
        remove: ecs_id_t,
    );
    fn flecs_type_free(world: *mut ecs_world_t, type_0: *mut ecs_type_t);
    fn flecs_invoke_hook(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        cr: *const ecs_component_record_t,
        column: int16_t,
        count: int32_t,
        row: int32_t,
        entities: *const ecs_entity_t,
        id: ecs_id_t,
        ti: *const ecs_type_info_t,
        event: ecs_entity_t,
        hook: ecs_iter_action_t,
        ptr: *mut ::core::ffi::c_void,
    );
    fn flecs_emit(
        world: *mut ecs_world_t,
        stage: *mut ecs_world_t,
        desc: *mut ecs_event_desc_t,
    );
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
pub const EcsIdExclusive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsIdMatchDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 23 as ::core::ffi::c_int;
pub const EcsTableHasIsA: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const EcsUp: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 62 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn flecs_component_sparse_has(
    mut cr: *mut ecs_component_record_t,
    mut entity: ecs_entity_t,
) -> bool {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            12 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {} else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                12 as ::core::ffi::c_uint,
                b"_Bool flecs_component_sparse_has(ecs_component_record_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            13 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                13 as ::core::ffi::c_uint,
                b"_Bool flecs_component_sparse_has(ecs_component_record_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut id: ecs_id_t = (*cr).id;
    if ecs_id_is_wildcard(id) {
        if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            if id as uint32_t as ecs_entity_t == EcsWildcard
                && (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0
            {
                let mut cur: *mut ecs_component_record_t = cr;
                loop {
                    cur = flecs_component_first_next(cur);
                    if cur.is_null() {
                        break;
                    }
                    if (*cur).sparse.is_null() {
                        continue;
                    }
                    if flecs_sparse_has(
                        (*cur).sparse as *const ecs_sparse_t,
                        entity as uint64_t,
                    ) {
                        return true_0 != 0;
                    }
                }
            }
            if ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard
                && (*cr).flags & EcsIdMatchDontFragment as ecs_flags32_t != 0
            {
                let mut cur_0: *mut ecs_component_record_t = cr;
                loop {
                    cur_0 = flecs_component_second_next(cur_0);
                    if cur_0.is_null() {
                        break;
                    }
                    if (*cur_0).sparse.is_null() {
                        continue;
                    }
                    if flecs_sparse_has(
                        (*cur_0).sparse as *const ecs_sparse_t,
                        entity as uint64_t,
                    ) {
                        return true_0 != 0;
                    }
                }
            }
            return false_0 != 0;
        }
        return false_0 != 0;
    } else {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
            ecs_assert_log_(
                7 as int32_t,
                b"cr->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                53 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0
            {} else {
                __assert_fail(
                    b"cr->flags & (1u << 21)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    53 as ::core::ffi::c_uint,
                    b"_Bool flecs_component_sparse_has(ecs_component_record_t *, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*cr).sparse.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cr->sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                54 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !(*cr).sparse.is_null() {} else {
                __assert_fail(
                    b"cr->sparse != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    54 as ::core::ffi::c_uint,
                    b"_Bool flecs_component_sparse_has(ecs_component_record_t *, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        return flecs_sparse_has((*cr).sparse as *const ecs_sparse_t, entity as uint64_t);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_sparse_get(
    mut world: *const ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut table: *mut ecs_table_t,
    mut entity: ecs_entity_t,
) -> *mut ::core::ffi::c_void {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            65 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {} else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                65 as ::core::ffi::c_uint,
                b"void *flecs_component_sparse_get(const ecs_world_t *, ecs_component_record_t *, ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            66 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"cr->flags & (1u << 21)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                66 as ::core::ffi::c_uint,
                b"void *flecs_component_sparse_get(const ecs_world_t *, ecs_component_record_t *, ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            67 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if entity != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                67 as ::core::ffi::c_uint,
                b"void *flecs_component_sparse_get(const ecs_world_t *, ecs_component_record_t *, ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_wildcard((*cr).id) {
        let mut sparse: *mut ecs_sparse_t = (*cr).sparse as *mut ecs_sparse_t;
        return flecs_sparse_get(sparse, (*sparse).size, entity as uint64_t);
    }
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            75 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                75 as ::core::ffi::c_uint,
                b"void *flecs_component_sparse_get(const ecs_world_t *, ecs_component_record_t *, ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & EcsIdDontFragment as ecs_flags32_t == 0 {
        let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
        if tr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"tr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                79 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if !tr.is_null() {} else {
                __assert_fail(
                    b"tr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    79 as ::core::ffi::c_uint,
                    b"void *flecs_component_sparse_get(const ecs_world_t *, ecs_component_record_t *, ecs_table_t *, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut ttr: *const ecs_table_record_t = (*(*table)._)
            .records
            .offset((*tr).index as isize) as *mut ecs_table_record_t;
        cr = (*ttr).hdr.cr as *mut ecs_component_record_t;
    } else {
        let mut tgt: ecs_entity_t = 0 as ecs_entity_t;
        if (*cr).flags & EcsIdExclusive as ecs_flags32_t != 0 {
            let mut tgt_ptr: *mut ecs_entity_t = flecs_sparse_get(
                (*cr).sparse as *const ecs_sparse_t,
                ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                entity as uint64_t,
            ) as *mut ecs_entity_t;
            if tgt_ptr.is_null() {
                return NULL;
            }
            tgt = *tgt_ptr;
        } else {
            let mut type_0: *mut ecs_type_t = flecs_sparse_get(
                (*cr).sparse as *const ecs_sparse_t,
                ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
                entity as uint64_t,
            ) as *mut ecs_type_t;
            if type_0.is_null() {
                return NULL;
            }
            tgt = *(*type_0).array.offset(0 as ::core::ffi::c_int as isize)
                as ecs_entity_t;
        }
        if (((*cr).id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard
        {
            cr = flecs_components_get(
                world,
                ECS_PAIR
                    | (tgt << 32 as ::core::ffi::c_int)
                        .wrapping_add((*cr).id as uint32_t as ecs_id_t),
            );
        } else {
            if !((*cr).id as uint32_t as ecs_entity_t == EcsWildcard) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ECS_PAIR_SECOND(cr->id) == EcsWildcard\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    112 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if (*cr).id as uint32_t as ecs_entity_t == EcsWildcard {} else {
                    __assert_fail(
                        b"(((uint32_t)(cr->id))) == EcsWildcard\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        112 as ::core::ffi::c_uint,
                        b"void *flecs_component_sparse_get(const ecs_world_t *, ecs_component_record_t *, ecs_table_t *, ecs_entity_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            cr = flecs_components_get(
                world,
                ECS_PAIR
                    | (((((*cr).id as ::core::ffi::c_ulonglong
                        & !((0xff as ::core::ffi::c_ulonglong)
                            << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                        as uint32_t as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(tgt as uint32_t as ecs_id_t),
            );
        }
    }
    let mut sparse_0: *mut ecs_sparse_t = (*cr).sparse as *mut ecs_sparse_t;
    return flecs_sparse_get(sparse_0, (*sparse_0).size, entity as uint64_t);
}
unsafe extern "C" fn flecs_component_sparse_remove_intern(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
) -> ecs_entity_t {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            128 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {} else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                128 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_component_sparse_remove_intern(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            129 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"cr->flags & (1u << 21)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                129 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_component_sparse_remove_intern(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entity: ecs_entity_t = *ecs_table_entities(table).offset(row as isize);
    let mut ti: *const ecs_type_info_t = (*cr).type_info;
    if ti.is_null() {
        if flecs_sparse_remove(
            (*cr).sparse as *mut ecs_sparse_t,
            0 as ecs_size_t,
            entity as uint64_t,
        ) {
            return entity;
        }
        return 0 as ecs_entity_t;
    }
    let mut ptr: *mut ::core::ffi::c_void = flecs_sparse_get(
        (*cr).sparse as *const ecs_sparse_t,
        (*ti).size,
        entity as uint64_t,
    );
    if ptr.is_null() {
        return 0 as ecs_entity_t;
    }
    let mut on_remove: ecs_iter_action_t = (*ti).hooks.on_remove;
    if on_remove.is_some() {
        flecs_invoke_hook(
            world,
            table,
            cr,
            -(1 as ::core::ffi::c_int) as int16_t,
            1 as int32_t,
            row,
            &raw mut entity,
            (*cr).id,
            ti,
            EcsOnRemove,
            on_remove,
            ptr,
        );
    }
    flecs_type_info_dtor(ptr, 1 as int32_t, ti);
    flecs_sparse_remove(
        (*cr).sparse as *mut ecs_sparse_t,
        0 as ecs_size_t,
        entity as uint64_t,
    );
    return entity;
}
unsafe extern "C" fn flecs_component_sparse_dont_fragment_pair_remove(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut entity: ecs_entity_t,
) {
    let mut parent: *mut ecs_component_record_t = (*(*cr).pair).parent;
    if parent.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"parent != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            166 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !parent.is_null() {} else {
            __assert_fail(
                b"parent != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                166 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_pair_remove(ecs_world_t *, ecs_component_record_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*parent).sparse.is_null() {
        return;
    }
    let mut type_0: *mut ecs_type_t = flecs_sparse_get(
        (*parent).sparse as *const ecs_sparse_t,
        ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
        entity as uint64_t,
    ) as *mut ecs_type_t;
    if type_0.is_null() {
        return;
    }
    if !((*type_0).count > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"type->count > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            178 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*type_0).count > 0 as int32_t {} else {
            __assert_fail(
                b"type->count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                178 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_pair_remove(ecs_world_t *, ecs_component_record_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut old_type_count: int32_t = (*type_0).count;
    flecs_type_remove_ignoring_generation(
        world,
        type_0,
        (*cr).id as uint32_t as ecs_id_t,
    );
    if !((*type_0).count != old_type_count) {
        ecs_assert_log_(
            7 as int32_t,
            b"type->count != old_type_count\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            182 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*type_0).count != old_type_count {} else {
            __assert_fail(
                b"type->count != old_type_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                182 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_pair_remove(ecs_world_t *, ecs_component_record_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*type_0).count == 0 {
        flecs_sparse_remove(
            (*parent).sparse as *mut ecs_sparse_t,
            0 as ecs_size_t,
            entity as uint64_t,
        );
    }
}
unsafe extern "C" fn flecs_component_sparse_dont_fragment_exclusive_remove(
    mut cr: *mut ecs_component_record_t,
    mut entity: ecs_entity_t,
) {
    let mut parent: *mut ecs_component_record_t = (*(*cr).pair).parent;
    if parent.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"parent != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            195 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !parent.is_null() {} else {
            __assert_fail(
                b"parent != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                195 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_exclusive_remove(ecs_component_record_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*parent).sparse.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"parent->sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            196 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*parent).sparse.is_null() {} else {
            __assert_fail(
                b"parent->sparse != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                196 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_exclusive_remove(ecs_component_record_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_sparse_remove(
        (*parent).sparse as *mut ecs_sparse_t,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        entity as uint64_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_sparse_remove(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
) {
    let mut id: ecs_id_t = (*cr).id;
    let mut flags: ecs_flags32_t = (*cr).flags;
    let mut dont_fragment: bool = flags & EcsIdDontFragment as ecs_flags32_t != 0;
    if dont_fragment as ::core::ffi::c_int != 0
        && ecs_id_is_wildcard((*cr).id) as ::core::ffi::c_int != 0
    {
        if !(id as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong
                & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_IS_PAIR(id)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                215 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if id as ::core::ffi::c_ulonglong
                & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                == ECS_PAIR as ::core::ffi::c_ulonglong
                || id as ::core::ffi::c_ulonglong
                    & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
            {} else {
                __assert_fail(
                    b"((((id) & (0xFFull << 60)) == ECS_PAIR) || (((id) & (0xFFull << 60)) == ECS_VALUE_PAIR))\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    215 as ::core::ffi::c_uint,
                    b"void flecs_component_sparse_remove(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(id as uint32_t as ecs_entity_t == EcsWildcard) {
            ecs_assert_log_(
                6 as int32_t,
                b"ECS_PAIR_SECOND(id) == EcsWildcard\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                218 as int32_t,
                b"remove(*, T) not supported for DontFragment targets\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if id as uint32_t as ecs_entity_t == EcsWildcard {} else {
                __assert_fail(
                    b"(((uint32_t)(id))) == EcsWildcard\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    218 as ::core::ffi::c_uint,
                    b"void flecs_component_sparse_remove(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut entity: ecs_entity_t = *ecs_table_entities(table).offset(row as isize);
        let mut cur: *mut ecs_component_record_t = cr;
        loop {
            cur = flecs_component_first_next(cur);
            if cur.is_null() {
                break;
            }
            if flecs_component_sparse_has(cur, entity) {
                let mut type_0: ecs_type_t = ecs_type_t {
                    array: &raw mut (*cur).id,
                    count: 1 as int32_t,
                };
                let mut fresh1: ecs_event_desc_t = ecs_event_desc_t {
                    event: EcsOnRemove,
                    ids: &raw mut type_0,
                    table: table,
                    other_table: ::core::ptr::null_mut::<ecs_table_t>(),
                    offset: row,
                    count: 1 as int32_t,
                    entity: 0,
                    param: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    const_param: ::core::ptr::null::<::core::ffi::c_void>(),
                    set_ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    observable: world as *mut ::core::ffi::c_void,
                    flags: 0,
                };
                flecs_emit(world, world, &raw mut fresh1);
                flecs_component_sparse_remove(world, cur, table, row);
            }
        }
        return;
    }
    let mut entity_0: ecs_entity_t = flecs_component_sparse_remove_intern(
        world,
        cr,
        table,
        row,
    );
    if entity_0 != 0 {
        if dont_fragment {
            if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_PAIR as ::core::ffi::c_ulonglong
                || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
            {
                if flags & EcsIdExclusive as ecs_flags32_t != 0 {
                    flecs_component_sparse_dont_fragment_exclusive_remove(cr, entity_0);
                } else {
                    flecs_component_sparse_dont_fragment_pair_remove(
                        world,
                        cr,
                        entity_0,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn flecs_component_sparse_remove_all_id(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    let mut component_id: ecs_id_t = (*cr).id;
    let mut sparse: *mut ecs_sparse_t = (*cr).sparse as *mut ecs_sparse_t;
    let mut entities: *const ecs_entity_t = flecs_sparse_ids(sparse)
        as *const ecs_entity_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count(sparse);
    let mut ti: *const ecs_type_info_t = (*cr).type_info;
    if !ti.is_null() {
        let mut on_remove: ecs_iter_action_t = (*ti).hooks.on_remove;
        let mut dtor: bool = (*ti).hooks.dtor.is_some();
        if on_remove.is_some() {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut e: ecs_entity_t = *entities.offset(i as isize);
                let mut r: *mut ecs_record_t = flecs_entities_get(world, e);
                flecs_invoke_hook(
                    world,
                    (*r).table,
                    cr,
                    -(1 as ::core::ffi::c_int) as int16_t,
                    1 as int32_t,
                    ((*r).row & 0x7ffffff as uint32_t) as int32_t,
                    entities.offset(i as isize) as *const ecs_entity_t,
                    component_id,
                    ti,
                    EcsOnRemove,
                    on_remove,
                    NULL,
                );
                i += 1;
            }
        }
        if dtor {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut ptr: *mut ::core::ffi::c_void = flecs_sparse_get_dense(
                    sparse,
                    0 as ecs_size_t,
                    i,
                );
                flecs_type_info_dtor(ptr, 1 as int32_t, ti);
                i += 1;
            }
        }
    }
    if component_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || component_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        if (*cr).flags & EcsIdExclusive as ecs_flags32_t != 0 {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut e_0: ecs_entity_t = *entities.offset(i as isize);
                flecs_component_sparse_dont_fragment_exclusive_remove(cr, e_0);
                i += 1;
            }
        } else {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut e_1: ecs_entity_t = *entities.offset(i as isize);
                flecs_component_sparse_dont_fragment_pair_remove(world, cr, e_1);
                i += 1;
            }
        }
    }
}
unsafe extern "C" fn flecs_component_sparse_remove_all_wildcard(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    let mut component_id: ecs_id_t = (*cr).id;
    if !(component_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || component_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
    {
        return;
    }
    if (*cr).flags & EcsIdExclusive as ecs_flags32_t != 0 {
        return;
    }
    let mut sparse: *mut ecs_sparse_t = (*cr).sparse as *mut ecs_sparse_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count(sparse);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut type_0: *mut ecs_type_t = flecs_sparse_get_dense(
            sparse,
            ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
            i,
        ) as *mut ecs_type_t;
        flecs_type_free(world, type_0);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_sparse_remove_all(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
) {
    if (*cr).flags & (1 as ecs_flags32_t) << 22 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->flags & EcsIdDontFragment\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            337 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*cr).flags & (1 as ecs_flags32_t) << 22 as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"cr->flags & (1u << 22)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                337 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_remove_all(ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).sparse.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            338 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*cr).sparse.is_null() {} else {
            __assert_fail(
                b"cr->sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                338 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_remove_all(ecs_world_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut component_id: ecs_id_t = (*cr).id;
    if ecs_id_is_wildcard(component_id) {
        flecs_component_sparse_remove_all_wildcard(world, cr);
    } else {
        flecs_component_sparse_remove_all_id(world, cr);
    };
}
unsafe extern "C" fn flecs_component_sparse_dont_fragment_pair_insert(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut entity: ecs_entity_t,
) {
    let mut parent: *mut ecs_component_record_t = (*(*cr).pair).parent;
    if parent.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"parent != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            355 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !parent.is_null() {} else {
            __assert_fail(
                b"parent != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                355 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_pair_insert(ecs_world_t *, ecs_component_record_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*parent).sparse.is_null() {
        return;
    }
    let mut type_0: *mut ecs_type_t = flecs_sparse_ensure(
        (*parent).sparse as *mut ecs_sparse_t,
        ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
        entity as uint64_t,
        ::core::ptr::null_mut::<bool>(),
    ) as *mut ecs_type_t;
    flecs_type_add(
        world,
        type_0,
        ecs_get_alive(world, (*cr).id as uint32_t as ecs_entity_t) as ecs_id_t,
    );
}
unsafe extern "C" fn flecs_component_sparse_dont_fragment_exclusive_insert(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
    mut entity: ecs_entity_t,
) {
    let mut parent: *mut ecs_component_record_t = (*(*cr).pair).parent;
    if parent.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"parent != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            374 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !parent.is_null() {} else {
            __assert_fail(
                b"parent != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                374 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_exclusive_insert(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*parent).sparse.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"parent->sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            375 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*parent).sparse.is_null() {} else {
            __assert_fail(
                b"parent->sparse != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                375 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_exclusive_insert(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut component_id: ecs_id_t = (*cr).id;
    let mut tgt: ecs_entity_t = 0;
    let mut tgt_ptr: *mut ecs_entity_t = flecs_sparse_ensure(
        (*parent).sparse as *mut ecs_sparse_t,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        entity as uint64_t,
        ::core::ptr::null_mut::<bool>(),
    ) as *mut ecs_entity_t;
    if tgt_ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"tgt_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            380 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !tgt_ptr.is_null() {} else {
            __assert_fail(
                b"tgt_ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                380 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_exclusive_insert(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !flecs_sparse_has((*parent).sparse as *const ecs_sparse_t, entity as uint64_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"flecs_sparse_has(parent->sparse, entity)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            383 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if flecs_sparse_has(
            (*parent).sparse as *const ecs_sparse_t,
            entity as uint64_t,
        ) {} else {
            __assert_fail(
                b"flecs_sparse_has(parent->sparse, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                383 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_exclusive_insert(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    tgt = *tgt_ptr;
    if tgt != 0 {
        let mut other: *mut ecs_component_record_t = flecs_components_get(
            world,
            ECS_PAIR
                | ((((component_id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_id_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(tgt as uint32_t as ecs_id_t),
        );
        if other.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"other != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                388 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if !other.is_null() {} else {
                __assert_fail(
                    b"other != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    388 as ::core::ffi::c_uint,
                    b"void flecs_component_sparse_dont_fragment_exclusive_insert(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if other != cr {
            let mut type_0: ecs_type_t = ecs_type_t {
                array: &raw mut (*other).id,
                count: 1 as int32_t,
            };
            let mut fresh0: ecs_event_desc_t = ecs_event_desc_t {
                event: EcsOnRemove,
                ids: &raw mut type_0,
                table: table,
                other_table: ::core::ptr::null_mut::<ecs_table_t>(),
                offset: row,
                count: 1 as int32_t,
                entity: 0,
                param: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                const_param: ::core::ptr::null::<::core::ffi::c_void>(),
                set_ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                observable: world as *mut ::core::ffi::c_void,
                flags: 0,
            };
            flecs_emit(world, world, &raw mut fresh0);
            flecs_component_sparse_remove_intern(world, other, table, row);
        }
    }
    if !flecs_sparse_has((*parent).sparse as *const ecs_sparse_t, entity as uint64_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"flecs_sparse_has(parent->sparse, entity)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            410 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if flecs_sparse_has(
            (*parent).sparse as *const ecs_sparse_t,
            entity as uint64_t,
        ) {} else {
            __assert_fail(
                b"flecs_sparse_has(parent->sparse, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                410 as ::core::ffi::c_uint,
                b"void flecs_component_sparse_dont_fragment_exclusive_insert(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *tgt_ptr = flecs_entity_index_get_alive(
        &raw mut (*world).store.entity_index,
        component_id as uint32_t as uint64_t,
    ) as ecs_entity_t;
}
unsafe extern "C" fn flecs_component_sparse_override(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut component_id: ecs_id_t,
    mut ptr: *mut ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) {
    let mut override_ptr: *const ::core::ffi::c_void = ::core::ptr::null::<
        ::core::ffi::c_void,
    >();
    if (*table).flags & EcsTableHasIsA as ecs_flags32_t != 0 {
        let mut base: ecs_entity_t = 0 as ecs_entity_t;
        if ecs_search_relation(
            world,
            table,
            0 as int32_t,
            component_id,
            EcsIsA,
            EcsUp as ecs_flags64_t,
            &raw mut base,
            ::core::ptr::null_mut::<ecs_id_t>(),
            ::core::ptr::null_mut::<*mut ecs_table_record_t>(),
        ) != -(1 as int32_t)
        {
            override_ptr = ecs_get_id(world, base, component_id);
            if override_ptr.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"override_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    429 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !override_ptr.is_null() {} else {
                    __assert_fail(
                        b"override_ptr != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        429 as ::core::ffi::c_uint,
                        b"void flecs_component_sparse_override(ecs_world_t *, ecs_table_t *, ecs_id_t, void *, const ecs_type_info_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
    }
    if override_ptr.is_null() {
        flecs_type_info_ctor(ptr, 1 as int32_t, ti);
    } else if (*ti).hooks.copy_ctor.is_some() {
        flecs_type_info_copy_ctor(ptr, override_ptr, 1 as int32_t, ti);
    } else {
        flecs_type_info_ctor(ptr, 1 as int32_t, ti);
        memcpy(ptr, override_ptr, (*ti).size as size_t);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_sparse_insert(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
) -> *mut ::core::ffi::c_void {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            451 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {} else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                451 as ::core::ffi::c_uint,
                b"void *flecs_component_sparse_insert(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            452 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"cr->flags & (1u << 21)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                452 as ::core::ffi::c_uint,
                b"void *flecs_component_sparse_insert(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entity: ecs_entity_t = *ecs_table_entities(table).offset(row as isize);
    let mut is_new: bool = true_0 != 0;
    let mut ptr: *mut ::core::ffi::c_void = flecs_sparse_ensure(
        (*cr).sparse as *mut ecs_sparse_t,
        0 as ecs_size_t,
        entity as uint64_t,
        &raw mut is_new,
    );
    let mut component_id: ecs_id_t = (*cr).id;
    if component_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || component_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        let mut flags: ecs_flags32_t = (*cr).flags;
        if flags & EcsIdDontFragment as ecs_flags32_t != 0 {
            if flags & EcsIdExclusive as ecs_flags32_t != 0 {
                flecs_component_sparse_dont_fragment_exclusive_insert(
                    world,
                    cr,
                    table,
                    row,
                    entity,
                );
            } else {
                flecs_component_sparse_dont_fragment_pair_insert(world, cr, entity);
            }
        }
    }
    if ptr.is_null() || !is_new {
        return ptr;
    }
    let mut ti: *const ecs_type_info_t = (*cr).type_info;
    if ti.is_null() {
        return ptr;
    }
    flecs_component_sparse_override(world, table, component_id, ptr, ti);
    let mut on_add: ecs_iter_action_t = (*ti).hooks.on_add;
    if on_add.is_none() {
        return ptr;
    }
    flecs_invoke_hook(
        world,
        table,
        cr,
        -(1 as ::core::ffi::c_int) as int16_t,
        1 as int32_t,
        row,
        &raw mut entity,
        component_id,
        ti,
        EcsOnAdd,
        on_add,
        ptr,
    );
    return ptr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_component_sparse_emplace(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
) -> *mut ::core::ffi::c_void {
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            501 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {} else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                501 as ::core::ffi::c_uint,
                b"void *flecs_component_sparse_emplace(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0" as *const u8
                as *const ::core::ffi::c_char,
            502 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"cr->flags & (1u << 21)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/sparse_storage.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                502 as ::core::ffi::c_uint,
                b"void *flecs_component_sparse_emplace(ecs_world_t *, ecs_component_record_t *, ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entity: ecs_entity_t = *ecs_table_entities(table).offset(row as isize);
    let mut ptr: *mut ::core::ffi::c_void = flecs_sparse_ensure(
        (*cr).sparse as *mut ecs_sparse_t,
        0 as ecs_size_t,
        entity as uint64_t,
        ::core::ptr::null_mut::<bool>(),
    );
    if ptr.is_null() {
        return NULL;
    }
    let mut ti: *const ecs_type_info_t = (*cr).type_info;
    if ti.is_null() {
        return ptr;
    }
    let mut on_add: ecs_iter_action_t = (*ti).hooks.on_add;
    if on_add.is_none() {
        return ptr;
    }
    flecs_invoke_hook(
        world,
        table,
        cr,
        -(1 as ::core::ffi::c_int) as int16_t,
        1 as int32_t,
        row,
        &raw mut entity,
        (*cr).id,
        ti,
        EcsOnAdd,
        on_add,
        ptr,
    );
    return ptr;
}

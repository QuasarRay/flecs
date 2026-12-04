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
    fn abort() -> !;
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get_deref_(
        map: *const ecs_map_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_ensure_alloc(
        map: *mut ecs_map_t,
        elem_size: ecs_size_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_remove(map: *mut ecs_map_t, key: ecs_map_key_t) -> ecs_map_val_t;
    fn ecs_map_remove_free(map: *mut ecs_map_t, key: ecs_map_key_t);
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsComponentID_: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsPairIsTag: ecs_entity_t;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_is_valid(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_owns_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_get_name(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_get_symbol(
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
    fn ecs_id_in_use(world: *const ecs_world_t, component: ecs_id_t) -> bool;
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
    fn flecs_entity_index_ensure(
        index: *mut ecs_entity_index_t,
        entity: uint64_t,
    ) -> *mut ecs_record_t;
    fn flecs_entity_index_get_alive(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> uint64_t;
    fn flecs_component_set_type_info(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
        ti: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_component_first_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_second_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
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
pub struct EcsComponent {
    pub size: ecs_size_t,
    pub alignment: ecs_size_t,
}
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const EcsWorldQuit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_int;
pub const EcsIdPairIsTag: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_TYPE_HOOK_CTOR: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_DTOR: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_COPY: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_MOVE: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_COPY_CTOR: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_MOVE_CTOR: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_CTOR_MOVE_DTOR: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_MOVE_DTOR: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_CMP: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 8 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_EQUALS: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_CTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 10 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_DTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 12 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_COPY_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_MOVE_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_COPY_CTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 15 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 16 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_CTOR_MOVE_DTOR_ILLEGAL: ecs_flags32_t = ((1
    as ::core::ffi::c_int) << 17 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_MOVE_DTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 18 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_CMP_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 19 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_EQUALS_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_IN_USE: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 21 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOKS: ecs_flags32_t = ECS_TYPE_HOOK_CTOR | ECS_TYPE_HOOK_DTOR
    | ECS_TYPE_HOOK_COPY | ECS_TYPE_HOOK_MOVE | ECS_TYPE_HOOK_COPY_CTOR
    | ECS_TYPE_HOOK_MOVE_CTOR | ECS_TYPE_HOOK_CTOR_MOVE_DTOR | ECS_TYPE_HOOK_MOVE_DTOR
    | ECS_TYPE_HOOK_CMP | ECS_TYPE_HOOK_EQUALS;
pub const ECS_TYPE_HOOKS_ILLEGAL: ecs_flags32_t = ECS_TYPE_HOOK_CTOR_ILLEGAL
    | ECS_TYPE_HOOK_DTOR_ILLEGAL | ECS_TYPE_HOOK_COPY_ILLEGAL
    | ECS_TYPE_HOOK_MOVE_ILLEGAL | ECS_TYPE_HOOK_COPY_CTOR_ILLEGAL
    | ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL | ECS_TYPE_HOOK_CTOR_MOVE_DTOR_ILLEGAL
    | ECS_TYPE_HOOK_MOVE_DTOR_ILLEGAL | ECS_TYPE_HOOK_CMP_ILLEGAL
    | ECS_TYPE_HOOK_EQUALS_ILLEGAL;
unsafe extern "C" fn flecs_type_info_mark_in_use(mut ti: *const ecs_type_info_t) {
    let mut ti_mut: *mut ecs_type_info_t = ti as uintptr_t as *mut ecs_type_info_t;
    (*ti_mut).hooks.flags |= ECS_TYPE_HOOK_IN_USE;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_default_ctor(
    mut ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    memset(ptr, 0 as ::core::ffi::c_int, ((*ti).size * count as ecs_size_t) as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_ctor(
    mut ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) -> bool {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_CTOR_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            33 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 10)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                33 as ::core::ffi::c_uint,
                b"_Bool flecs_type_info_ctor(void *, int32_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut ctor: ecs_xtor_t = (*ti).hooks.ctor;
    if ctor.is_some() {
        ctor.expect("non-null function pointer")(ptr, count, ti);
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_dtor(
    mut ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) -> bool {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_DTOR_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            50 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 12)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                50 as ::core::ffi::c_uint,
                b"_Bool flecs_type_info_dtor(void *, int32_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut dtor: ecs_xtor_t = (*ti).hooks.dtor;
    if dtor.is_some() {
        dtor.expect("non-null function pointer")(ptr, count, ti);
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_copy(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *const ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_COPY_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            68 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 13)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                68 as ::core::ffi::c_uint,
                b"void flecs_type_info_copy(void *, const void *, int32_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut copy: ecs_copy_t = (*ti).hooks.copy;
    if copy.is_some() {
        copy.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    } else {
        memcpy(
            dst_ptr,
            src_ptr,
            (flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                1 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
                (*ti).size as uint64_t,
                b"illegal conversion from value (ti->size) to type ecs_size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_size_t * count as ecs_size_t) as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_move(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_MOVE_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            85 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 14)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                85 as ::core::ffi::c_uint,
                b"void flecs_type_info_move(void *, void *, int32_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut move_0: ecs_move_t = (*ti).hooks.move_0;
    if move_0.is_some() {
        move_0.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    } else {
        memcpy(
            dst_ptr,
            src_ptr,
            (flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                1 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
                (*ti).size as uint64_t,
                b"illegal conversion from value (ti->size) to type ecs_size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_size_t * count as ecs_size_t) as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_copy_ctor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *const ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_COPY_CTOR_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            102 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 15)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                102 as ::core::ffi::c_uint,
                b"void flecs_type_info_copy_ctor(void *, const void *, int32_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut copy: ecs_copy_t = (*ti).hooks.copy_ctor;
    if copy.is_some() {
        copy.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    } else {
        memcpy(
            dst_ptr,
            src_ptr,
            (flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                1 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
                (*ti).size as uint64_t,
                b"illegal conversion from value (ti->size) to type ecs_size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_size_t * count as ecs_size_t) as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_move_ctor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            119 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 16)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                119 as ::core::ffi::c_uint,
                b"void flecs_type_info_move_ctor(void *, void *, int32_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut move_0: ecs_move_t = (*ti).hooks.move_ctor;
    if move_0.is_some() {
        move_0.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    } else {
        memcpy(
            dst_ptr,
            src_ptr,
            (flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                1 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
                (*ti).size as uint64_t,
                b"illegal conversion from value (ti->size) to type ecs_size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_size_t * count as ecs_size_t) as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_ctor_move_dtor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_CTOR_MOVE_DTOR_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            136 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 17)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                136 as ::core::ffi::c_uint,
                b"void flecs_type_info_ctor_move_dtor(void *, void *, int32_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut move_0: ecs_move_t = (*ti).hooks.ctor_move_dtor;
    if move_0.is_some() {
        move_0.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    } else {
        memcpy(
            dst_ptr,
            src_ptr,
            (flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                1 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
                (*ti).size as uint64_t,
                b"illegal conversion from value (ti->size) to type ecs_size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_size_t * count as ecs_size_t) as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_move_dtor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_MOVE_DTOR_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            153 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 18)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                153 as ::core::ffi::c_uint,
                b"void flecs_type_info_move_dtor(void *, void *, int32_t, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut move_0: ecs_move_t = (*ti).hooks.move_dtor;
    if move_0.is_some() {
        move_0.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    } else {
        memcpy(
            dst_ptr,
            src_ptr,
            (flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                1 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
                (*ti).size as uint64_t,
                b"illegal conversion from value (ti->size) to type ecs_size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_size_t * count as ecs_size_t) as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_cmp(
    mut a_ptr: *const ::core::ffi::c_void,
    mut b_ptr: *const ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) -> ::core::ffi::c_int {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 19 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_CMP_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            169 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 19 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 19)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                169 as ::core::ffi::c_uint,
                b"int flecs_type_info_cmp(const void *, const void *, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut cmp: ecs_cmp_t = (*ti).hooks.cmp;
    if cmp.is_none() {
        ecs_assert_log_(
            7 as int32_t,
            b"cmp != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            172 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if cmp.is_some() {} else {
            __assert_fail(
                b"cmp != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                172 as ::core::ffi::c_uint,
                b"int flecs_type_info_cmp(const void *, const void *, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return cmp.expect("non-null function pointer")(a_ptr, b_ptr, ti);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_equals(
    mut a_ptr: *const ::core::ffi::c_void,
    mut b_ptr: *const ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) -> bool {
    if (*ti).hooks.flags
        & ((1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int) as ecs_flags32_t != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ti->hooks.flags & ECS_TYPE_HOOK_EQUALS_ILLEGAL)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            182 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ti).hooks.flags
            & ((1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int) as ecs_flags32_t
            == 0
        {} else {
            __assert_fail(
                b"!(ti->hooks.flags & ((ecs_flags32_t)(1 << 20)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                182 as ::core::ffi::c_uint,
                b"_Bool flecs_type_info_equals(const void *, const void *, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_mark_in_use(ti);
    let mut equals: ecs_equals_t = (*ti).hooks.equals;
    if equals.is_none() {
        ecs_assert_log_(
            7 as int32_t,
            b"equals != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            185 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if equals.is_some() {} else {
            __assert_fail(
                b"equals != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                185 as ::core::ffi::c_uint,
                b"_Bool flecs_type_info_equals(const void *, const void *, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return equals.expect("non-null function pointer")(a_ptr, b_ptr, ti);
}
unsafe extern "C" fn flecs_default_copy_ctor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *const ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut cl: *const ecs_type_hooks_t = &raw const (*ti).hooks;
    (*cl).ctor.expect("non-null function pointer")(dst_ptr, count, ti);
    (*cl).copy.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
}
unsafe extern "C" fn flecs_default_move_ctor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut cl: *const ecs_type_hooks_t = &raw const (*ti).hooks;
    (*cl).ctor.expect("non-null function pointer")(dst_ptr, count, ti);
    (*cl).move_0.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
}
unsafe extern "C" fn flecs_default_ctor_w_move_w_dtor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut cl: *const ecs_type_hooks_t = &raw const (*ti).hooks;
    (*cl).ctor.expect("non-null function pointer")(dst_ptr, count, ti);
    (*cl).move_0.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    (*cl).dtor.expect("non-null function pointer")(src_ptr, count, ti);
}
unsafe extern "C" fn flecs_default_move_ctor_w_dtor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut cl: *const ecs_type_hooks_t = &raw const (*ti).hooks;
    (*cl).move_ctor.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    (*cl).dtor.expect("non-null function pointer")(src_ptr, count, ti);
}
unsafe extern "C" fn flecs_default_move(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut cl: *const ecs_type_hooks_t = &raw const (*ti).hooks;
    (*cl).move_0.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
}
unsafe extern "C" fn flecs_default_dtor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut cl: *const ecs_type_hooks_t = &raw const (*ti).hooks;
    (*cl).dtor.expect("non-null function pointer")(dst_ptr, count, ti);
    memcpy(
        dst_ptr,
        src_ptr,
        (flecs_ito_(
            ::core::mem::size_of::<ecs_size_t>() as size_t,
            1 as ::core::ffi::c_int != 0,
            0 as ::core::ffi::c_int != 0,
            (*ti).size as uint64_t,
            b"illegal conversion from value (ti->size) to type ecs_size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t * count as ecs_size_t) as size_t,
    );
}
unsafe extern "C" fn flecs_default_move_w_dtor(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut cl: *const ecs_type_hooks_t = &raw const (*ti).hooks;
    (*cl).move_0.expect("non-null function pointer")(dst_ptr, src_ptr, count, ti);
    (*cl).dtor.expect("non-null function pointer")(src_ptr, count, ti);
}
unsafe extern "C" fn flecs_default_equals(
    mut a_ptr: *const ::core::ffi::c_void,
    mut b_ptr: *const ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) -> bool {
    return (*ti).hooks.cmp.expect("non-null function pointer")(a_ptr, b_ptr, ti)
        == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_ctor_illegal(
    mut dst: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) -> ! {
    ecs_abort_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
            as *const ::core::ffi::c_char,
        262 as int32_t,
        b"invalid constructor for %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*ti).name,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_dtor_illegal(
    mut dst: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) -> ! {
    ecs_abort_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
            as *const ::core::ffi::c_char,
        272 as int32_t,
        b"invalid destructor for %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*ti).name,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_copy_illegal(
    mut dst: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) -> ! {
    ecs_abort_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
            as *const ::core::ffi::c_char,
        285 as int32_t,
        b"invalid copy assignment for %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*ti).name,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_move_illegal(
    mut dst: *mut ::core::ffi::c_void,
    mut src: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) -> ! {
    ecs_abort_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
            as *const ::core::ffi::c_char,
        297 as int32_t,
        b"invalid move assignment for %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*ti).name,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_copy_ctor_illegal(
    mut dst: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) -> ! {
    ecs_abort_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
            as *const ::core::ffi::c_char,
        310 as int32_t,
        b"invalid copy construct for %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*ti).name,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_move_ctor_illegal(
    mut dst: *mut ::core::ffi::c_void,
    mut src: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) -> ! {
    ecs_abort_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
            as *const ::core::ffi::c_char,
        323 as int32_t,
        b"invalid move construct for %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*ti).name,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_comp_illegal(
    mut dst: *const ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) -> ! {
    ecs_abort_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
            as *const ::core::ffi::c_char,
        334 as int32_t,
        b"invalid compare hook for %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*ti).name,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_equals_illegal(
    mut dst: *const ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) -> ! {
    ecs_abort_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
            as *const ::core::ffi::c_char,
        345 as int32_t,
        b"invalid equals hook for %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*ti).name,
    );
    ecs_os_api.abort_.expect("non-null function pointer")();
    abort();
}
unsafe extern "C" fn flecs_type_hooks_storage_equal(
    mut a: *const ecs_type_hooks_t,
    mut b: *const ecs_type_hooks_t,
) -> bool {
    let mut flags: ecs_flags32_t = (ECS_TYPE_HOOKS | ECS_TYPE_HOOKS_ILLEGAL)
        & !(ECS_TYPE_HOOK_CMP | ECS_TYPE_HOOK_EQUALS | ECS_TYPE_HOOK_CMP_ILLEGAL
            | ECS_TYPE_HOOK_EQUALS_ILLEGAL);
    if (*a).flags & flags != (*b).flags & flags {
        return false_0 != 0;
    }
    if (*a).on_add.is_some() as ::core::ffi::c_int
        != (*b).on_add.is_some() as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if (*a).on_set.is_some() as ::core::ffi::c_int
        != (*b).on_set.is_some() as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if (*a).on_remove.is_some() as ::core::ffi::c_int
        != (*b).on_remove.is_some() as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if (*a).on_replace.is_some() as ::core::ffi::c_int
        != (*b).on_replace.is_some() as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if (*a).on_validate.is_some() as ::core::ffi::c_int
        != (*b).on_validate.is_some() as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_type_hooks_specified(
    mut hooks: *const ecs_type_hooks_t,
    mut exclude_illegal: bool,
) -> ecs_flags32_t {
    let mut result: ecs_flags32_t = 0 as ecs_flags32_t;
    if (*hooks).ctor.is_some()
        && (!exclude_illegal
            || (*hooks).ctor
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_xtor_t,
                >(
                    Some(
                        flecs_ctor_illegal
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_CTOR_ILLEGAL;
    }
    if (*hooks).dtor.is_some()
        && (!exclude_illegal
            || (*hooks).dtor
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_xtor_t,
                >(
                    Some(
                        flecs_dtor_illegal
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_DTOR_ILLEGAL;
    }
    if (*hooks).copy.is_some()
        && (!exclude_illegal
            || (*hooks).copy
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_copy_t,
                >(
                    Some(
                        flecs_copy_illegal
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *const ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_COPY_ILLEGAL;
    }
    if (*hooks).move_0.is_some()
        && (!exclude_illegal
            || (*hooks).move_0
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_move_t,
                >(
                    Some(
                        flecs_move_illegal
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_MOVE_ILLEGAL;
    }
    if (*hooks).copy_ctor.is_some()
        && (!exclude_illegal
            || (*hooks).copy_ctor
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_copy_t,
                >(
                    Some(
                        flecs_copy_ctor_illegal
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *const ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_COPY_CTOR_ILLEGAL;
    }
    if (*hooks).move_ctor.is_some()
        && (!exclude_illegal
            || (*hooks).move_ctor
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_move_t,
                >(
                    Some(
                        flecs_move_ctor_illegal
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL;
    }
    if (*hooks).ctor_move_dtor.is_some()
        && (!exclude_illegal
            || (*hooks).ctor_move_dtor
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_move_t,
                >(
                    Some(
                        flecs_move_ctor_illegal
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_CTOR_MOVE_DTOR_ILLEGAL;
    }
    if (*hooks).move_dtor.is_some()
        && (!exclude_illegal
            || (*hooks).move_dtor
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_move_t,
                >(
                    Some(
                        flecs_move_ctor_illegal
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_MOVE_DTOR_ILLEGAL;
    }
    if (*hooks).cmp.is_some()
        && (!exclude_illegal
            || (*hooks).cmp
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_cmp_t,
                >(
                    Some(
                        flecs_comp_illegal
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_void,
                                *const ::core::ffi::c_void,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_CMP_ILLEGAL;
    }
    if (*hooks).equals.is_some()
        && (!exclude_illegal
            || (*hooks).equals
                != ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                            *const ecs_type_info_t,
                        ) -> !,
                    >,
                    ecs_equals_t,
                >(
                    Some(
                        flecs_equals_illegal
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_void,
                                *const ::core::ffi::c_void,
                                *const ecs_type_info_t,
                            ) -> !,
                    ),
                ))
    {
        result |= ECS_TYPE_HOOK_EQUALS_ILLEGAL;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_hooks_id(
    mut world: *mut ecs_world_t,
    mut component: ecs_entity_t,
    mut h: *const ecs_type_hooks_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            435 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                435 as ::core::ffi::c_uint,
                b"void ecs_set_hooks_id(ecs_world_t *, ecs_entity_t, const ecs_type_hooks_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_valid(world, component)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            436 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_is_valid(world, component) {} else {
            __assert_fail(
                b"ecs_is_valid(world, component)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                436 as ::core::ffi::c_uint,
                b"void ecs_set_hooks_id(ecs_world_t *, ecs_entity_t, const ecs_type_hooks_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut flags: ecs_flags32_t = (*h).flags & !ECS_TYPE_HOOKS;
    let mut conflicts: ecs_flags32_t = flags
        & flecs_type_hooks_specified(h, true_0 != 0);
    if conflicts != 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"!conflicts\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            444 as int32_t,
            b"illegal call to set_hooks() for component '%s': cannot specify callbacks with illegal flags (0x%x)\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    component,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
            conflicts,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if conflicts == 0 {} else {
            __assert_fail(
                b"!conflicts\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                444 as ::core::ffi::c_uint,
                b"void ecs_set_hooks_id(ecs_world_t *, ecs_entity_t, const ecs_type_hooks_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_stage_from_world(&raw mut world);
    let mut in_use: bool = ecs_id_in_use(world, component as ecs_id_t)
        as ::core::ffi::c_int != 0
        || ecs_id_in_use(
            world,
            ECS_PAIR
                | (component << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        ) as ::core::ffi::c_int != 0;
    let mut ti: *mut ecs_type_info_t = flecs_type_info_ensure(world, component);
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            452 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                452 as ::core::ffi::c_uint,
                b"void ecs_set_hooks_id(ecs_world_t *, ecs_entity_t, const ecs_type_hooks_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*ti).component == 0 || (*ti).component == component) {
        ecs_assert_log_(
            27 as int32_t,
            b"!ti->component || ti->component == component\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            455 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*ti).component == 0 || (*ti).component == component {} else {
            __assert_fail(
                b"!ti->component || ti->component == component\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                455 as ::core::ffi::c_uint,
                b"void ecs_set_hooks_id(ecs_world_t *, ecs_entity_t, const ecs_type_hooks_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut prev_hooks: ecs_type_hooks_t = (*ti).hooks;
    let mut hooks: ecs_type_hooks_t = prev_hooks;
    flags
        |= prev_hooks.flags & ECS_TYPE_HOOKS_ILLEGAL
            & !flecs_type_hooks_specified(h, false_0 != 0);
    if (*ti).size == 0 {
        let mut component_ptr: *const EcsComponent = ecs_get_id(
            world,
            component,
            FLECS_IDEcsComponentID_ as ecs_id_t,
        ) as *const EcsComponent;
        if component_ptr.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"component_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                470 as int32_t,
                b"illegal call to set_hooks() for '%s': component cannot be a tag/zero sized\0"
                    as *const u8 as *const ::core::ffi::c_char,
                flecs_errstr(
                    ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        component,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if !component_ptr.is_null() {} else {
                __assert_fail(
                    b"component_ptr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    470 as ::core::ffi::c_uint,
                    b"void ecs_set_hooks_id(ecs_world_t *, ecs_entity_t, const ecs_type_hooks_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*component_ptr).size != 0 as ecs_size_t) {
            ecs_assert_log_(
                2 as int32_t,
                b"component_ptr->size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                474 as int32_t,
                b"illegal call to set_hooks() for '%s': component cannot be a tag/zero sized\0"
                    as *const u8 as *const ::core::ffi::c_char,
                flecs_errstr(
                    ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        component,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ),
                ),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_5: {
            if (*component_ptr).size != 0 as ecs_size_t {} else {
                __assert_fail(
                    b"component_ptr->size != 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    474 as ::core::ffi::c_uint,
                    b"void ecs_set_hooks_id(ecs_world_t *, ecs_entity_t, const ecs_type_hooks_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*ti).size = (*component_ptr).size;
        (*ti).alignment = (*component_ptr).alignment;
    }
    if (*h).ctor.is_some() {
        hooks.ctor = (*h).ctor;
    }
    if (*h).dtor.is_some() {
        hooks.dtor = (*h).dtor;
    }
    if (*h).copy.is_some() {
        hooks.copy = (*h).copy;
    }
    if (*h).move_0.is_some() {
        hooks.move_0 = (*h).move_0;
    }
    if (*h).copy_ctor.is_some() {
        hooks.copy_ctor = (*h).copy_ctor;
    }
    if (*h).move_ctor.is_some() {
        hooks.move_ctor = (*h).move_ctor;
    }
    if (*h).ctor_move_dtor.is_some() {
        hooks.ctor_move_dtor = (*h).ctor_move_dtor;
    }
    if (*h).move_dtor.is_some() {
        hooks.move_dtor = (*h).move_dtor;
    }
    if (*h).cmp.is_some() {
        hooks.cmp = (*h).cmp;
    }
    if (*h).equals.is_some() {
        hooks.equals = (*h).equals;
    }
    if (*h).on_add.is_some() {
        hooks.on_add = (*h).on_add;
    }
    if (*h).on_remove.is_some() {
        hooks.on_remove = (*h).on_remove;
    }
    if (*h).on_set.is_some() {
        hooks.on_set = (*h).on_set;
    }
    if (*h).on_replace.is_some() {
        hooks.on_replace = (*h).on_replace;
    }
    if (*h).on_validate.is_some() {
        hooks.on_validate = (*h).on_validate;
    }
    if !(*h).ctx.is_null() {
        hooks.ctx = (*h).ctx;
    }
    if !(*h).binding_ctx.is_null() {
        hooks.binding_ctx = (*h).binding_ctx;
    }
    if !(*h).lifecycle_ctx.is_null() {
        hooks.lifecycle_ctx = (*h).lifecycle_ctx;
    }
    if (*h).ctx_free.is_some() {
        hooks.ctx_free = (*h).ctx_free;
    }
    if (*h).binding_ctx_free.is_some() {
        hooks.binding_ctx_free = (*h).binding_ctx_free;
    }
    if (*h).lifecycle_ctx_free.is_some() {
        hooks.lifecycle_ctx_free = (*h).lifecycle_ctx_free;
    }
    if (*h).ctor.is_none()
        && ((*h).dtor.is_some() || (*h).copy.is_some() || (*h).move_0.is_some())
    {
        hooks.ctor = Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ) as ecs_xtor_t;
    }
    if (*h).copy_ctor.is_none() && flags & ECS_TYPE_HOOK_COPY_CTOR_ILLEGAL == 0 {
        if (*h).copy.is_some() {
            hooks.copy_ctor = Some(
                flecs_default_copy_ctor
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> (),
            ) as ecs_copy_t;
        }
    }
    if (*h).move_ctor.is_none() && flags & ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL == 0 {
        if (*h).move_0.is_some() {
            hooks.move_ctor = Some(
                flecs_default_move_ctor
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> (),
            ) as ecs_move_t;
        }
    }
    if (*h).ctor_move_dtor.is_none() {
        let mut illegal_check: ecs_flags32_t = 0 as ecs_flags32_t;
        if (*h).move_0.is_some() {
            illegal_check |= ECS_TYPE_HOOK_MOVE_ILLEGAL;
            if (*h).dtor.is_some() {
                illegal_check |= ECS_TYPE_HOOK_DTOR_ILLEGAL;
                if (*h).move_ctor.is_some() {
                    illegal_check |= ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL;
                    hooks.ctor_move_dtor = Some(
                        flecs_default_move_ctor_w_dtor
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> (),
                    ) as ecs_move_t;
                } else {
                    illegal_check |= ECS_TYPE_HOOK_CTOR_ILLEGAL;
                    hooks.ctor_move_dtor = Some(
                        flecs_default_ctor_w_move_w_dtor
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_void,
                                int32_t,
                                *const ecs_type_info_t,
                            ) -> (),
                    ) as ecs_move_t;
                }
            } else {
                illegal_check |= ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL;
                hooks.ctor_move_dtor = hooks.move_ctor;
            }
        } else if (*h).move_ctor.is_some() {
            illegal_check |= ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL;
            if (*h).dtor.is_some() {
                illegal_check |= ECS_TYPE_HOOK_DTOR_ILLEGAL;
                hooks.ctor_move_dtor = Some(
                    flecs_default_move_ctor_w_dtor
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> (),
                ) as ecs_move_t;
            } else {
                hooks.ctor_move_dtor = hooks.move_ctor;
            }
        }
        if flags & illegal_check != 0 {
            flags |= ECS_TYPE_HOOK_CTOR_MOVE_DTOR_ILLEGAL;
        }
    }
    if (*h).move_dtor.is_none() {
        let mut illegal_check_0: ecs_flags32_t = 0 as ecs_flags32_t;
        if (*h).move_0.is_some() {
            illegal_check_0 |= ECS_TYPE_HOOK_MOVE_ILLEGAL;
            if (*h).dtor.is_some() {
                illegal_check_0 |= ECS_TYPE_HOOK_DTOR_ILLEGAL;
                hooks.move_dtor = Some(
                    flecs_default_move_w_dtor
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> (),
                ) as ecs_move_t;
            } else {
                hooks.move_dtor = Some(
                    flecs_default_move
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                            int32_t,
                            *const ecs_type_info_t,
                        ) -> (),
                ) as ecs_move_t;
            }
        } else if (*h).dtor.is_some() {
            illegal_check_0 |= ECS_TYPE_HOOK_DTOR_ILLEGAL;
            hooks.move_dtor = Some(
                flecs_default_dtor
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> (),
            ) as ecs_move_t;
        }
        if flags & illegal_check_0 != 0 {
            flags |= ECS_TYPE_HOOK_MOVE_DTOR_ILLEGAL;
        }
    }
    if hooks.cmp.is_none()
        || hooks.cmp
            == ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *const ecs_type_info_t,
                    ) -> !,
                >,
                ecs_cmp_t,
            >(
                Some(
                    flecs_comp_illegal
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                            *const ecs_type_info_t,
                        ) -> !,
                ),
            )
    {
        flags |= ECS_TYPE_HOOK_CMP_ILLEGAL;
    }
    if hooks.equals.is_none()
        || hooks.equals
            == ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *const ecs_type_info_t,
                    ) -> !,
                >,
                ecs_equals_t,
            >(
                Some(
                    flecs_equals_illegal
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                            *const ecs_type_info_t,
                        ) -> !,
                ),
            )
    {
        if flags & ECS_TYPE_HOOK_CMP_ILLEGAL != 0 {
            flags |= ECS_TYPE_HOOK_EQUALS_ILLEGAL;
        } else {
            hooks.equals = Some(
                flecs_default_equals
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *const ecs_type_info_t,
                    ) -> bool,
            ) as ecs_equals_t;
            flags &= !ECS_TYPE_HOOK_EQUALS_ILLEGAL;
        }
    }
    if flags & ECS_TYPE_HOOK_CTOR_ILLEGAL != 0 {
        hooks.ctor = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_xtor_t,
        >(
            Some(
                flecs_ctor_illegal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_DTOR_ILLEGAL != 0 {
        hooks.dtor = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_xtor_t,
        >(
            Some(
                flecs_dtor_illegal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_COPY_ILLEGAL != 0 {
        hooks.copy = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_copy_t,
        >(
            Some(
                flecs_copy_illegal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_MOVE_ILLEGAL != 0 {
        hooks.move_0 = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_move_t,
        >(
            Some(
                flecs_move_illegal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_CMP_ILLEGAL != 0 {
        hooks.cmp = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_cmp_t,
        >(
            Some(
                flecs_comp_illegal
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_EQUALS_ILLEGAL != 0 {
        hooks.equals = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_equals_t,
        >(
            Some(
                flecs_equals_illegal
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_COPY_CTOR_ILLEGAL != 0 {
        hooks.copy_ctor = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_copy_t,
        >(
            Some(
                flecs_copy_ctor_illegal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL != 0 {
        hooks.move_ctor = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_move_t,
        >(
            Some(
                flecs_move_ctor_illegal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_CTOR_MOVE_DTOR_ILLEGAL != 0 {
        hooks.ctor_move_dtor = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_move_t,
        >(
            Some(
                flecs_move_ctor_illegal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    if flags & ECS_TYPE_HOOK_MOVE_DTOR_ILLEGAL != 0 {
        hooks.move_dtor = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> !,
            >,
            ecs_move_t,
        >(
            Some(
                flecs_move_ctor_illegal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        int32_t,
                        *const ecs_type_info_t,
                    ) -> !,
            ),
        );
    }
    hooks.flags = flags;
    if hooks.ctor.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_CTOR;
    }
    if hooks.dtor.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_DTOR;
    }
    if hooks.move_0.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_MOVE;
    }
    if hooks.move_ctor.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_MOVE_CTOR;
    }
    if hooks.ctor_move_dtor.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_CTOR_MOVE_DTOR;
    }
    if hooks.move_dtor.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_MOVE_DTOR;
    }
    if hooks.copy.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_COPY;
    }
    if hooks.copy_ctor.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_COPY_CTOR;
    }
    if hooks.cmp.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_CMP;
    }
    if hooks.equals.is_some() {
        hooks.flags |= ECS_TYPE_HOOK_EQUALS;
    }
    hooks.flags |= prev_hooks.flags & ECS_TYPE_HOOK_IN_USE;
    if in_use as ::core::ffi::c_int != 0
        && !flecs_type_hooks_storage_equal(&raw mut hooks, &raw mut prev_hooks)
    {
        ecs_abort_(
            30 as int32_t,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            642 as int32_t,
            b"illegal call to set_hooks() for component '%s': cannot change which hooks are set while the component is in use\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    component,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
        abort();
    } else {
        (*ti).hooks = hooks;
        if component < FLECS_HI_COMPONENT_ID as ecs_entity_t {
            if hooks.on_set.is_some() || hooks.copy.is_some() || hooks.move_0.is_some()
                || hooks.on_replace.is_some() || hooks.on_validate.is_some()
            {
                (*world).non_trivial_set[component as usize] = true_0 as ecs_flags8_t;
            }
        }
        return;
    };
}
unsafe extern "C" fn flecs_type_info_fini(mut ti: *mut ecs_type_info_t) {
    if (*ti).hooks.ctx_free.is_some() {
        (*ti).hooks.ctx_free.expect("non-null function pointer")((*ti).hooks.ctx);
    }
    if (*ti).hooks.binding_ctx_free.is_some() {
        (*ti)
            .hooks
            .binding_ctx_free
            .expect("non-null function pointer")((*ti).hooks.binding_ctx);
    }
    if (*ti).hooks.lifecycle_ctx_free.is_some() {
        (*ti)
            .hooks
            .lifecycle_ctx_free
            .expect("non-null function pointer")((*ti).hooks.lifecycle_ctx);
    }
    if !(*ti).name.is_null() {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            (*ti).name as uintptr_t as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
        (*ti).name = ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*ti).size = 0 as ::core::ffi::c_int as ecs_size_t;
    (*ti).alignment = 0 as ::core::ffi::c_int as ecs_size_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_fini_type_info(mut world: *mut ecs_world_t) {
    let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*world).type_info);
    while ecs_map_next(&raw mut it) {
        let mut ti: *mut ecs_type_info_t = *it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_type_info_t;
        if !((*ti).refcount == 1 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"ti->refcount == 1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                688 as int32_t,
                b"type info for component '%s' has outstanding claims\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ti).name,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*ti).refcount == 1 as int32_t {} else {
                __assert_fail(
                    b"ti->refcount == 1\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    688 as ::core::ffi::c_uint,
                    b"void flecs_fini_type_info(ecs_world_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_type_info_release(ti);
    }
    ecs_map_fini(&raw mut (*world).type_info);
}
unsafe extern "C" fn flecs_type_info_get(
    mut world: *const ecs_world_t,
    mut component: ecs_entity_t,
) -> *const ecs_type_info_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            698 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                698 as ::core::ffi::c_uint,
                b"const ecs_type_info_t *flecs_type_info_get(const ecs_world_t *, ecs_entity_t)\0"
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
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            698 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                698 as ::core::ffi::c_uint,
                b"const ecs_type_info_t *flecs_type_info_get(const ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(component != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            700 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if component != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                700 as ::core::ffi::c_uint,
                b"const ecs_type_info_t *flecs_type_info_get(const ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if component as ::core::ffi::c_ulonglong
        & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int != 0
    {
        ecs_assert_log_(
            7 as int32_t,
            b"!(component & ECS_ID_FLAGS_MASK)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            701 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if component as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int == 0
        {} else {
            __assert_fail(
                b"!(component & (0xFFull << 60))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                701 as ::core::ffi::c_uint,
                b"const ecs_type_info_t *flecs_type_info_get(const ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_map_get_deref_(&raw const (*world).type_info, component as ecs_map_key_t)
        as *mut ecs_type_info_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_ensure(
    mut world: *mut ecs_world_t,
    mut component: ecs_entity_t,
) -> *mut ecs_type_info_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            710 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                710 as ::core::ffi::c_uint,
                b"ecs_type_info_t *flecs_type_info_ensure(ecs_world_t *, ecs_entity_t)\0"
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
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            710 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                710 as ::core::ffi::c_uint,
                b"ecs_type_info_t *flecs_type_info_ensure(ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(component != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            711 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if component != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                711 as ::core::ffi::c_uint,
                b"ecs_type_info_t *flecs_type_info_ensure(ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *const ecs_type_info_t = flecs_type_info_get(world, component);
    let mut ti_mut: *mut ecs_type_info_t = ::core::ptr::null_mut::<ecs_type_info_t>();
    if ti.is_null() {
        ti_mut = ecs_map_ensure_alloc(
            &raw mut (*world).type_info,
            ::core::mem::size_of::<ecs_type_info_t>() as ecs_size_t,
            component as ecs_map_key_t,
        ) as uintptr_t as *mut ecs_type_info_t;
        if ti_mut.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"ti_mut != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                718 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !ti_mut.is_null() {} else {
                __assert_fail(
                    b"ti_mut != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    718 as ::core::ffi::c_uint,
                    b"ecs_type_info_t *flecs_type_info_ensure(ecs_world_t *, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*ti_mut).component = component;
        (*ti_mut).refcount = 1 as ::core::ffi::c_int as int32_t;
    } else {
        ti_mut = ti as uintptr_t as *mut ecs_type_info_t;
    }
    if (*ti_mut).name.is_null() {
        let mut sym: *const ::core::ffi::c_char = ecs_get_symbol(world, component);
        if !sym.is_null() {
            (*ti_mut).name = ecs_os_strdup_(sym);
        } else {
            let mut name: *const ::core::ffi::c_char = ecs_get_name(world, component);
            if !name.is_null() {
                (*ti_mut).name = ecs_os_strdup_(name);
            }
        }
    }
    return ti_mut;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_init_id(
    mut world: *mut ecs_world_t,
    mut component: ecs_entity_t,
    mut size: ecs_size_t,
    mut alignment: ecs_size_t,
    mut li: *const ecs_type_hooks_t,
) -> bool {
    let mut changed: bool = false_0 != 0;
    flecs_entity_index_ensure(
        &raw mut (*world).store.entity_index,
        component as uint64_t,
    );
    let mut ti: *mut ecs_type_info_t = ::core::ptr::null_mut::<ecs_type_info_t>();
    if size == 0 || alignment == 0 {
        if !(size == 0 as ecs_size_t && alignment == 0 as ecs_size_t) {
            ecs_assert_log_(
                23 as int32_t,
                b"size == 0 && alignment == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                754 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if size == 0 as ecs_size_t && alignment == 0 as ecs_size_t {} else {
                __assert_fail(
                    b"size == 0 && alignment == 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    754 as ::core::ffi::c_uint,
                    b"_Bool flecs_type_info_init_id(ecs_world_t *, ecs_entity_t, ecs_size_t, ecs_size_t, const ecs_type_hooks_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !li.is_null() {
            ecs_assert_log_(
                27 as int32_t,
                b"li == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                755 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if li.is_null() {} else {
                __assert_fail(
                    b"li == ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    755 as ::core::ffi::c_uint,
                    b"_Bool flecs_type_info_init_id(ecs_world_t *, ecs_entity_t, ecs_size_t, ecs_size_t, const ecs_type_hooks_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        ecs_map_remove_free(&raw mut (*world).type_info, component as ecs_map_key_t);
    } else {
        ti = flecs_type_info_ensure(world, component);
        if ti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                759 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !ti.is_null() {} else {
                __assert_fail(
                    b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    759 as ::core::ffi::c_uint,
                    b"_Bool flecs_type_info_init_id(ecs_world_t *, ecs_entity_t, ecs_size_t, ecs_size_t, const ecs_type_hooks_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        changed = (changed as ::core::ffi::c_int
            | ((*ti).size != size) as ::core::ffi::c_int) as bool;
        changed = (changed as ::core::ffi::c_int
            | ((*ti).alignment != alignment) as ::core::ffi::c_int) as bool;
        (*ti).size = size;
        (*ti).alignment = alignment;
        if !li.is_null() {
            ecs_set_hooks_id(world, component, li);
        }
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(
        world,
        component as ecs_id_t,
    );
    if !cr.is_null() {
        changed = (changed as ::core::ffi::c_int
            | flecs_component_set_type_info(world, cr, ti) as ::core::ffi::c_int)
            as bool;
    }
    let mut is_tag: bool = ecs_has_id(world, component, EcsPairIsTag as ecs_id_t);
    cr = flecs_components_get(
        world,
        ECS_PAIR
            | (component << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
    );
    if !cr.is_null() {
        loop {
            cr = flecs_component_first_next(cr);
            if cr.is_null() {
                break;
            }
            if is_tag {
                changed = (changed as ::core::ffi::c_int
                    | flecs_component_set_type_info(
                        world,
                        cr,
                        ::core::ptr::null::<ecs_type_info_t>(),
                    ) as ::core::ffi::c_int) as bool;
            } else if !ti.is_null() {
                changed = (changed as ::core::ffi::c_int
                    | flecs_component_set_type_info(world, cr, ti) as ::core::ffi::c_int)
                    as bool;
            } else if !(*cr).type_info.is_null()
                && (*(*cr).type_info).component == component
            {
                changed = (changed as ::core::ffi::c_int
                    | flecs_component_set_type_info(
                        world,
                        cr,
                        ::core::ptr::null::<ecs_type_info_t>(),
                    ) as ::core::ffi::c_int) as bool;
            }
        }
    }
    cr = flecs_components_get(
        world,
        ECS_PAIR
            | (EcsWildcard << 32 as ::core::ffi::c_int)
                .wrapping_add(component as uint32_t as ecs_id_t),
    );
    if !cr.is_null() {
        loop {
            cr = flecs_component_second_next(cr);
            if cr.is_null() {
                break;
            }
            if (*cr).flags & EcsIdPairIsTag as ecs_flags32_t == 0
                && (*cr).type_info.is_null()
            {
                changed = (changed as ::core::ffi::c_int
                    | flecs_component_set_type_info(world, cr, ti) as ::core::ffi::c_int)
                    as bool;
            }
        }
    }
    return changed;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_free(
    mut world: *mut ecs_world_t,
    mut component: ecs_entity_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            811 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                811 as ::core::ffi::c_uint,
                b"void flecs_type_info_free(ecs_world_t *, ecs_entity_t)\0" as *const u8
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
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            811 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                811 as ::core::ffi::c_uint,
                b"void flecs_type_info_free(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & EcsWorldQuit as ecs_flags32_t != 0 {
        return;
    }
    let mut ti: *mut ecs_type_info_t = ecs_map_get_deref_(
        &raw mut (*world).type_info,
        component as ecs_map_key_t,
    ) as *mut ecs_type_info_t;
    if !ti.is_null() {
        ecs_map_remove(&raw mut (*world).type_info, component as ecs_map_key_t);
        flecs_type_info_release(ti);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_claim(mut ti: *const ecs_type_info_t) {
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            832 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                832 as ::core::ffi::c_uint,
                b"void flecs_type_info_claim(const ecs_type_info_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*ti).refcount > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ti->refcount > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            833 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*ti).refcount > 0 as int32_t {} else {
            __assert_fail(
                b"ti->refcount > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                833 as ::core::ffi::c_uint,
                b"void flecs_type_info_claim(const ecs_type_info_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let ref mut fresh0 = (*(ti as uintptr_t as *mut ecs_type_info_t)).refcount;
    *fresh0 += 1;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_info_release(mut ti: *const ecs_type_info_t) {
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            840 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                840 as ::core::ffi::c_uint,
                b"void flecs_type_info_release(const ecs_type_info_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*ti).refcount > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ti->refcount > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            841 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*ti).refcount > 0 as int32_t {} else {
            __assert_fail(
                b"ti->refcount > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                841 as ::core::ffi::c_uint,
                b"void flecs_type_info_release(const ecs_type_info_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti_mut: *mut ecs_type_info_t = ti as uintptr_t as *mut ecs_type_info_t;
    (*ti_mut).refcount -= 1;
    if (*ti_mut).refcount == 0 {
        flecs_type_info_fini(ti_mut);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(ti_mut as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_type_size(
    mut world: *mut ecs_world_t,
    mut type_0: ecs_entity_t,
) -> ecs_size_t {
    let mut comp: *const EcsComponent = ecs_get_id(
        world,
        type_0,
        FLECS_IDEcsComponentID_ as ecs_id_t,
    ) as *const EcsComponent;
    if comp.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"comp != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            854 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !comp.is_null() {} else {
            __assert_fail(
                b"comp != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                854 as ::core::ffi::c_uint,
                b"ecs_size_t flecs_type_size(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*comp).size;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_hooks_id(
    mut world: *const ecs_world_t,
    mut id: ecs_entity_t,
) -> *const ecs_type_hooks_t {
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, id as ecs_id_t);
    if !ti.is_null() {
        return &raw const (*ti).hooks;
    }
    return ::core::ptr::null::<ecs_type_hooks_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_determine_type_info_for_component(
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
) -> *const ecs_type_info_t {
    if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
    {
        if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK == 0 {
            return flecs_type_info_get(world, id as ecs_entity_t);
        }
    } else {
        let mut rel: ecs_entity_t = ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
        rel = flecs_entity_index_get_alive(
            &raw const (*world).store.entity_index,
            rel as uint64_t,
        ) as ecs_entity_t;
        if !ecs_is_alive(world, rel) {
            ecs_assert_log_(
                7 as int32_t,
                b"ecs_is_alive(world, rel)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                881 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if ecs_is_alive(world, rel) {} else {
                __assert_fail(
                    b"ecs_is_alive(world, rel)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    881 as ::core::ffi::c_uint,
                    b"const ecs_type_info_t *flecs_determine_type_info_for_component(const ecs_world_t *, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if ecs_owns_id(world, rel, EcsPairIsTag as ecs_id_t) {
            return ::core::ptr::null::<ecs_type_info_t>();
        }
        let mut ti: *const ecs_type_info_t = flecs_type_info_get(world, rel);
        if !ti.is_null() {
            return ti;
        }
        if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        {
            let mut tgt: ecs_entity_t = ecs_get_alive(
                world,
                id as uint32_t as ecs_entity_t,
            );
            if tgt != 0 {
                return flecs_type_info_get(world, tgt);
            }
        }
    }
    return ::core::ptr::null::<ecs_type_info_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_type_info(
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
) -> *const ecs_type_info_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            907 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                907 as ::core::ffi::c_uint,
                b"const ecs_type_info_t *ecs_get_type_info(const ecs_world_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(id != 0 as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"id != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                as *const ::core::ffi::c_char,
            908 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if id != 0 as ecs_id_t {} else {
            __assert_fail(
                b"id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/type_info.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                908 as ::core::ffi::c_uint,
                b"const ecs_type_info_t *ecs_get_type_info(const ecs_world_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
    if !cr.is_null() {
        return (*cr).type_info
    } else {
        return flecs_determine_type_info_for_component(world, id)
    };
}

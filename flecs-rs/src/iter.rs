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
    fn flecs_sparse_get(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_alloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_calloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_free(ptr: *mut ::core::ffi::c_void, size: ecs_size_t);
    fn flecs_stack_get_cursor(stack: *mut ecs_stack_t) -> *mut ecs_stack_cursor_t;
    fn flecs_stack_restore_cursor(
        stack: *mut ecs_stack_t,
        cursor: *mut ecs_stack_cursor_t,
    );
    static mut ecs_os_api: ecs_os_api_t;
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
    fn ecs_is_valid(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_term_match_this(term: *const ecs_term_t) -> bool;
    fn ecs_table_column_to_type_index(
        table: *const ecs_table_t,
        index: int32_t,
    ) -> int32_t;
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_query_iter_constrain(it: *mut ecs_iter_t);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_impl_t {
    pub pub_0: ecs_query_t,
    pub stage: *mut ecs_stage_t,
    pub vars: *mut ecs_query_var_t,
    pub var_count: int32_t,
    pub var_size: int32_t,
    pub tvar_index: ecs_hashmap_t,
    pub evar_index: ecs_hashmap_t,
    pub src_vars: *mut ecs_var_id_t,
    pub ops: *mut ecs_query_op_t,
    pub op_count: int32_t,
    pub tree_cache_op: int16_t,
    pub op_ctx_zero_first: int16_t,
    pub op_ctx_zero_count: int16_t,
    pub op_ctx_fini_first: int16_t,
    pub op_ctx_fini_count: int16_t,
    pub tokens_len: int32_t,
    pub tokens: *mut ::core::ffi::c_char,
    pub monitor: *mut int32_t,
    pub dont_fragment_fields: ecs_flags32_t,
    pub final_terms: ecs_flags32_t,
    pub cache: *mut ecs_query_cache_t,
    pub cr_cache: *mut *mut ecs_component_record_t,
    pub ctx_free: ecs_ctx_free_t,
    pub binding_ctx_free: ecs_ctx_free_t,
    pub dtor: flecs_poly_dtor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_cache_t {
    pub query: *mut ecs_query_t,
    pub observer: *mut ecs_observer_t,
    pub rematch_observer: *mut ecs_observer_t,
    pub ancestry_observer: *mut ecs_observer_t,
    pub tables: ecs_map_t,
    pub groups: ecs_map_t,
    pub default_group: ecs_query_cache_group_t,
    pub first_group: *mut ecs_query_cache_group_t,
    pub order_by: ecs_entity_t,
    pub order_by_callback: ecs_order_by_action_t,
    pub order_by_table_callback: ecs_sort_table_action_t,
    pub table_slices: ecs_vec_t,
    pub order_by_term: int32_t,
    pub group_by: ecs_entity_t,
    pub group_by_callback: ecs_group_by_action_t,
    pub on_group_create: ecs_group_create_action_t,
    pub on_group_delete: ecs_group_delete_action_t,
    pub group_by_ctx: *mut ::core::ffi::c_void,
    pub group_by_ctx_free: ecs_ctx_free_t,
    pub cascade_by: int32_t,
    pub parent_table_count: int32_t,
    pub match_count: int32_t,
    pub prev_match_count: int32_t,
    pub entity: ecs_entity_t,
    pub sources: *mut ecs_entity_t,
    pub field_map: *mut int8_t,
    pub allocators: ecs_query_cache_allocators_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_cache_allocators_t {
    pub pointers: ecs_block_allocator_t,
    pub ids: ecs_block_allocator_t,
    pub monitors: ecs_block_allocator_t,
    pub columns: ecs_block_allocator_t,
}
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EcsSelf: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 63 as ::core::ffi::c_int;
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
#[no_mangle]
pub unsafe extern "C" fn flecs_iter_alloc(
    mut it: *mut ecs_iter_t,
    mut size: ecs_size_t,
    mut align: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut stack: *mut ecs_stack_t = &raw mut (*stage).allocators.iter_stack;
    return flecs_stack_alloc(stack, size, align);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_iter_calloc(
    mut it: *mut ecs_iter_t,
    mut size: ecs_size_t,
    mut align: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut stack: *mut ecs_stack_t = &raw mut (*stage).allocators.iter_stack;
    return flecs_stack_calloc(stack, size, align);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_iter_free(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: ecs_size_t,
) {
    flecs_stack_free(ptr, size);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_iter_init(
    mut world: *const ecs_world_t,
    mut it: *mut ecs_iter_t,
    mut alloc_resources: bool,
) {
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"!ECS_BIT_IS_SET(it->flags, EcsIterIsValid)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            53 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {} else {
            __assert_fail(
                b"!((it->flags) & ((1u << 0u)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                53 as ::core::ffi::c_uint,
                b"void flecs_iter_init(const ecs_world_t *, ecs_iter_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(
        &raw mut world as uintptr_t as *mut *mut ecs_world_t,
    );
    let mut stack: *mut ecs_stack_t = &raw mut (*stage).allocators.iter_stack;
    (*it).priv_.stack_cursor = flecs_stack_get_cursor(stack);
    if alloc_resources as ::core::ffi::c_int != 0
        && (*it).field_count as ::core::ffi::c_int != 0
    {
        if !(*it).ids.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->ids == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                62 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*it).ids.is_null() {} else {
                __assert_fail(
                    b"it->ids == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    62 as ::core::ffi::c_uint,
                    b"void flecs_iter_init(const ecs_world_t *, ecs_iter_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*it).sources.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->sources == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                63 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*it).sources.is_null() {} else {
                __assert_fail(
                    b"it->sources == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    63 as ::core::ffi::c_uint,
                    b"void flecs_iter_init(const ecs_world_t *, ecs_iter_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*it).trs.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->trs == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                64 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if (*it).trs.is_null() {} else {
                __assert_fail(
                    b"it->trs == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    64 as ::core::ffi::c_uint,
                    b"void flecs_iter_init(const ecs_world_t *, ecs_iter_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*it).columns.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->columns == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                65 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if (*it).columns.is_null() {} else {
                __assert_fail(
                    b"it->columns == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    65 as ::core::ffi::c_uint,
                    b"void flecs_iter_init(const ecs_world_t *, ecs_iter_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut fc: int32_t = (*it).field_count as int32_t;
        let mut wide: ecs_size_t = (::core::mem::size_of::<ecs_id_t>() as usize)
            .wrapping_add(::core::mem::size_of::<ecs_entity_t>() as usize)
            .wrapping_add(::core::mem::size_of::<*mut ecs_table_record_t>() as usize)
            as ecs_size_t * fc as ecs_size_t;
        let mut cols: ecs_size_t = ::core::mem::size_of::<int16_t>() as ecs_size_t
            * fc as ecs_size_t;
        let mut buf: *mut ::core::ffi::c_char = flecs_stack_alloc(
            stack,
            wide + cols,
            ::core::mem::align_of::<ecs_id_t>() as int64_t as ecs_size_t,
        ) as *mut ::core::ffi::c_char;
        (*it).ids = buf as *mut ::core::ffi::c_void as *mut ecs_id_t;
        (*it).sources = buf
            .offset(
                (::core::mem::size_of::<ecs_id_t>() as ecs_size_t * fc as ecs_size_t)
                    as isize,
            ) as *mut ::core::ffi::c_void as *mut ecs_entity_t;
        (*it).trs = buf
            .offset(
                ((::core::mem::size_of::<ecs_id_t>() as usize)
                    .wrapping_add(::core::mem::size_of::<ecs_entity_t>() as usize)
                    as ecs_size_t * fc as ecs_size_t) as isize,
            ) as *mut ::core::ffi::c_void as *mut *const ecs_table_record_t;
        let mut columns: *mut int16_t = buf.offset(wide as isize)
            as *mut ::core::ffi::c_void as *mut int16_t;
        memset(buf as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, wide as size_t);
        memset(
            columns as *mut ::core::ffi::c_void,
            0xff as ::core::ffi::c_int,
            cols as size_t,
        );
        (*it).columns = columns;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_fini(mut it: *mut ecs_iter_t) {
    if (*it).fini.is_some() {
        (*it).fini.expect("non-null function pointer")(it);
    }
    (*it).flags = ((*it).flags as ::core::ffi::c_uint
        & !((1 as ::core::ffi::c_uint) << 0 as ::core::ffi::c_uint)) as ecs_flags32_t;
    let mut world: *mut ecs_world_t = (*it).stage;
    if world.is_null() {
        return;
    }
    if !((::core::mem::size_of::<ecs_id_t>() as ecs_size_t
        * (*it).field_count as ecs_size_t)
        < 1024 as ecs_size_t
            - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_div(16 as ::core::ffi::c_int as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t)
    {
        ecs_assert_log_(
            6 as int32_t,
            b"ECS_SIZEOF(ecs_id_t) * it->field_count < FLECS_STACK_PAGE_SIZE\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            104 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (::core::mem::size_of::<ecs_id_t>() as ecs_size_t
            * (*it).field_count as ecs_size_t)
            < 1024 as ecs_size_t
                - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_div(16 as ::core::ffi::c_int as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t
        {} else {
            __assert_fail(
                b"((ecs_size_t)(sizeof(ecs_id_t))) * it->field_count < (1024 - (ecs_size_t)((((((size_t)(((ecs_size_t)(sizeof(ecs_stack_page_t))))) - 1) / ((size_t)(16))) + 1) * ((size_t)(16))))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                104 as ::core::ffi::c_uint,
                b"void ecs_iter_fini(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((::core::mem::size_of::<ecs_entity_t>() as ecs_size_t
        * (*it).field_count as ecs_size_t)
        < 1024 as ecs_size_t
            - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_div(16 as ::core::ffi::c_int as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t)
    {
        ecs_assert_log_(
            6 as int32_t,
            b"ECS_SIZEOF(ecs_entity_t) * it->field_count < FLECS_STACK_PAGE_SIZE\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            106 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t
            * (*it).field_count as ecs_size_t)
            < 1024 as ecs_size_t
                - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_div(16 as ::core::ffi::c_int as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t
        {} else {
            __assert_fail(
                b"((ecs_size_t)(sizeof(ecs_entity_t))) * it->field_count < (1024 - (ecs_size_t)((((((size_t)(((ecs_size_t)(sizeof(ecs_stack_page_t))))) - 1) / ((size_t)(16))) + 1) * ((size_t)(16))))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                106 as ::core::ffi::c_uint,
                b"void ecs_iter_fini(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((::core::mem::size_of::<*mut ecs_table_record_t>() as ecs_size_t
        * (*it).field_count as ecs_size_t)
        < 1024 as ecs_size_t
            - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_div(16 as ::core::ffi::c_int as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t)
    {
        ecs_assert_log_(
            6 as int32_t,
            b"ECS_SIZEOF(ecs_table_record_t*) * it->field_count < FLECS_STACK_PAGE_SIZE\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            108 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (::core::mem::size_of::<*mut ecs_table_record_t>() as ecs_size_t
            * (*it).field_count as ecs_size_t)
            < 1024 as ecs_size_t
                - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_div(16 as ::core::ffi::c_int as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t
        {} else {
            __assert_fail(
                b"((ecs_size_t)(sizeof(ecs_table_record_t*))) * it->field_count < (1024 - (ecs_size_t)((((((size_t)(((ecs_size_t)(sizeof(ecs_stack_page_t))))) - 1) / ((size_t)(16))) + 1) * ((size_t)(16))))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                108 as ::core::ffi::c_uint,
                b"void ecs_iter_fini(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    flecs_stack_restore_cursor(
        &raw mut (*stage).allocators.iter_stack,
        (*it).priv_.stack_cursor,
    );
}
#[inline(always)]
unsafe extern "C" fn flecs_field_ptr(
    mut it: *const ecs_iter_t,
    mut size: size_t,
    mut index: int8_t,
    mut base: bool,
) -> *mut ::core::ffi::c_void {
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"it->flags & EcsIterIsValid\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            128 as int32_t,
            b"operation invalid before calling next()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"it->flags & (1u << 0u)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                128 as ::core::ffi::c_uint,
                b"void *flecs_field_ptr(const ecs_iter_t *, size_t, int8_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            130 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                130 as ::core::ffi::c_uint,
                b"void *flecs_field_ptr(const ecs_iter_t *, size_t, int8_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            132 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                132 as ::core::ffi::c_uint,
                b"void *flecs_field_ptr(const ecs_iter_t *, size_t, int8_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size != 0 as size_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            134 as int32_t,
            b"missing size for field %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if size != 0 as size_t {} else {
            __assert_fail(
                b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                134 as ::core::ffi::c_uint,
                b"void *flecs_field_ptr(const ecs_iter_t *, size_t, int8_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(ecs_field_size(it, index) == size || ecs_field_size(it, index) == 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_field_size(it, index) == size || !ecs_field_size(it, index)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            140 as int32_t,
            b"mismatching size for field %d (expected '%s')\0" as *const u8
                as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
            flecs_errstr(ecs_id_str((*it).stage, *(*it).ids.offset(index as isize))),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if ecs_field_size(it, index) == size || ecs_field_size(it, index) == 0 {} else {
            __assert_fail(
                b"ecs_field_size(it, index) == size || !ecs_field_size(it, index)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                140 as ::core::ffi::c_uint,
                b"void *flecs_field_ptr(const ecs_iter_t *, size_t, int8_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*it).ptrs.is_null() {
        return *(*it).ptrs.offset(index as isize);
    }
    let mut column: int16_t = *(*it).columns.offset(index as isize);
    if column as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
        let mut col: *mut ecs_column_t = (*(*it).table)
            .data
            .columns
            .offset(column as isize) as *mut ecs_column_t;
        if !(base as ::core::ffi::c_int != 0 || size as ecs_size_t == (*(*col).ti).size)
        {
            ecs_assert_log_(
                2 as int32_t,
                b"base || ((ecs_size_t)size == col->ti->size)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                153 as int32_t,
                b"field %d is matched on a derived component, use ecs_base_field()\0"
                    as *const u8 as *const ::core::ffi::c_char,
                index as ::core::ffi::c_int,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if base as ::core::ffi::c_int != 0 || size as ecs_size_t == (*(*col).ti).size
            {} else {
                __assert_fail(
                    b"base || ((ecs_size_t)size == col->ti->size)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    153 as ::core::ffi::c_uint,
                    b"void *flecs_field_ptr(const ecs_iter_t *, size_t, int8_t, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        return ((*col).data as uintptr_t)
            .wrapping_add(
                ((if base as ::core::ffi::c_int != 0 {
                    (*(*col).ti).size
                } else {
                    size as ecs_size_t
                }) * (*it).offset as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void;
    }
    return flecs_field_shared(it, size, index);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_w_size(
    mut it: *const ecs_iter_t,
    mut size: size_t,
    mut index: int8_t,
) -> *mut ::core::ffi::c_void {
    return flecs_field_ptr(it, size, index, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_base_field_w_size(
    mut it: *const ecs_iter_t,
    mut size: size_t,
    mut index: int8_t,
) -> *mut ::core::ffi::c_void {
    return flecs_field_ptr(it, size, index, true_0 != 0);
}
unsafe extern "C" fn flecs_field_cr(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> *mut ecs_component_record_t {
    let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    let mut tr: *const ecs_table_record_t = *(*it).trs.offset(index as isize);
    if tr.is_null() {
        let mut q: *const ecs_query_t = (*it).query;
        if !q.is_null() {
            let mut cr_cache: *mut *mut ecs_component_record_t = (*(q as uintptr_t
                as *mut ecs_query_impl_t))
                .cr_cache;
            cr = *cr_cache.offset(index as isize);
            if cr.is_null() || (*cr).id != *(*it).ids.offset(index as isize) {
                let ref mut fresh0 = *cr_cache.offset(index as isize);
                *fresh0 = flecs_components_get(
                    (*it).world,
                    *(*it).ids.offset(index as isize),
                );
                cr = *fresh0;
            }
        } else {
            cr = flecs_components_get((*it).world, *(*it).ids.offset(index as isize));
        }
        if cr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                198 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !cr.is_null() {} else {
                __assert_fail(
                    b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    198 as ::core::ffi::c_uint,
                    b"ecs_component_record_t *flecs_field_cr(const ecs_iter_t *, int8_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    } else {
        cr = (*tr).hdr.cr as *mut ecs_component_record_t;
    }
    return cr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_field_shared(
    mut it: *const ecs_iter_t,
    mut size: size_t,
    mut index: int8_t,
) -> *mut ::core::ffi::c_void {
    if !ecs_field_is_set(it, index) {
        return NULL;
    }
    if (*flecs_field_cr(it, index)).flags
        & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!(flecs_field_cr(it, index)->flags & EcsIdSparse)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            217 as int32_t,
            b"use ecs_field_at to access fields for sparse components\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*flecs_field_cr(it, index)).flags
            & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0
        {} else {
            __assert_fail(
                b"!(flecs_field_cr(it, index)->flags & (1u << 21))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                217 as ::core::ffi::c_uint,
                b"void *flecs_field_shared(const ecs_iter_t *, size_t, int8_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src: ecs_entity_t = *(*it).sources.offset(index as isize);
    let mut r: *mut ecs_record_t = flecs_entities_get((*it).world, src);
    let mut table: *mut ecs_table_t = (*r).table;
    let mut row: int32_t = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
    let mut tr: *const ecs_table_record_t = *(*it).trs.offset(index as isize);
    if !tr.is_null() && (*tr).hdr.table == table {
        let mut col: *mut ecs_column_t = (*table)
            .data
            .columns
            .offset((*tr).column as isize) as *mut ecs_column_t;
        return ((*col).data as uintptr_t)
            .wrapping_add(((*(*col).ti).size * row as ecs_size_t) as uintptr_t)
            as *mut ::core::ffi::c_void;
    }
    let mut id: ecs_id_t = *(*it).ids.offset(index as isize);
    if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
        let mut column_index: int16_t = *(*table).component_map.offset(id as isize);
        if column_index as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            let mut col_0: *mut ecs_column_t = (*table)
                .data
                .columns
                .offset(
                    (column_index as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        as isize,
                ) as *mut ecs_column_t;
            return ((*col_0).data as uintptr_t)
                .wrapping_add(((*(*col_0).ti).size * row as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void;
        }
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get((*it).world, id);
    tr = flecs_component_get_table(cr, table);
    let mut col_1: *mut ecs_column_t = (*table)
        .data
        .columns
        .offset((*tr).column as isize) as *mut ecs_column_t;
    return ((*col_1).data as uintptr_t)
        .wrapping_add(((*(*col_1).ti).size * row as ecs_size_t) as uintptr_t)
        as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_at_w_size(
    mut it: *const ecs_iter_t,
    mut size: size_t,
    mut index: int8_t,
    mut row: int32_t,
) -> *mut ::core::ffi::c_void {
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"it->flags & EcsIterIsValid\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            255 as int32_t,
            b"operation invalid before calling next()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"it->flags & (1u << 0u)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                255 as ::core::ffi::c_uint,
                b"void *ecs_field_at_w_size(const ecs_iter_t *, size_t, int8_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            257 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                257 as ::core::ffi::c_uint,
                b"void *ecs_field_at_w_size(const ecs_iter_t *, size_t, int8_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            259 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                259 as ::core::ffi::c_uint,
                b"void *ecs_field_at_w_size(const ecs_iter_t *, size_t, int8_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == 0 || ecs_field_size(it, index) == size
        || ecs_field_size(it, index) == 0)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!size || ecs_field_size(it, index) == size || !ecs_field_size(it, index)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            262 as int32_t,
            b"mismatching size for field %d\0" as *const u8
                as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if size == 0 || ecs_field_size(it, index) == size
            || ecs_field_size(it, index) == 0
        {} else {
            __assert_fail(
                b"!size || ecs_field_size(it, index) == size || !ecs_field_size(it, index)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                262 as ::core::ffi::c_uint,
                b"void *ecs_field_at_w_size(const ecs_iter_t *, size_t, int8_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cr: *mut ecs_component_record_t = flecs_field_cr(it, index);
    if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"(cr->flags & EcsIdSparse)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            267 as int32_t,
            b"use ecs_field to access fields for non-sparse components\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"(cr->flags & (1u << 21))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                267 as ::core::ffi::c_uint,
                b"void *ecs_field_at_w_size(const ecs_iter_t *, size_t, int8_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).row_fields as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << index as ::core::ffi::c_int == 0
    {
        ecs_assert_log_(
            7 as int32_t,
            b"it->row_fields & (1ull << index)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            268 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if (*it).row_fields as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << index as ::core::ffi::c_int != 0
        {} else {
            __assert_fail(
                b"it->row_fields & (1ull << index)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                268 as ::core::ffi::c_uint,
                b"void *ecs_field_at_w_size(const ecs_iter_t *, size_t, int8_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src: ecs_entity_t = *(*it).sources.offset(index as isize);
    if src == 0 {
        src = *(*it).entities.offset(row as isize);
    }
    return flecs_sparse_get(
        (*cr).sparse as *const ecs_sparse_t,
        flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            false_0 != 0,
            size as uint64_t,
            b"illegal conversion from value (size) to type int32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t,
        src as uint64_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_is_readonly(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> bool {
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"it->flags & EcsIterIsValid\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            285 as int32_t,
            b"operation invalid before calling next()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"it->flags & (1u << 0u)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                285 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_readonly(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).query.is_null() {
        return false_0 != 0;
    }
    if (*(*it).query).terms.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->query->terms != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            291 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*(*it).query).terms.is_null() {} else {
            __assert_fail(
                b"it->query->terms != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                291 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_readonly(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            293 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                293 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_readonly(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            295 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                295 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_readonly(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut term: *const ecs_term_t = (*(*it).query).terms.offset(index as isize)
        as *mut ecs_term_t;
    if (*term).inout as ::core::ffi::c_int == EcsIn as ::core::ffi::c_int {
        return true_0 != 0
    } else if (*term).inout as ::core::ffi::c_int
        == EcsInOutDefault as ::core::ffi::c_int
    {
        if !ecs_term_match_this(term) {
            return true_0 != 0;
        }
        let mut src: *const ecs_term_ref_t = &raw const (*term).src;
        if (*src).id as ::core::ffi::c_ulonglong & EcsSelf == 0 {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_is_writeonly(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> bool {
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"it->flags & EcsIterIsValid\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            320 as int32_t,
            b"operation invalid before calling next()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"it->flags & (1u << 0u)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                320 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_writeonly(const ecs_iter_t *, int8_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).query.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            322 as int32_t,
            b"operation only valid for query iterators\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*it).query.is_null() {} else {
            __assert_fail(
                b"it->query != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                322 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_writeonly(const ecs_iter_t *, int8_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*it).query).terms.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->query->terms != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            323 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(*(*it).query).terms.is_null() {} else {
            __assert_fail(
                b"it->query->terms != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                323 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_writeonly(const ecs_iter_t *, int8_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            325 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                325 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_writeonly(const ecs_iter_t *, int8_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            327 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                327 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_writeonly(const ecs_iter_t *, int8_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut term: *const ecs_term_t = (*(*it).query).terms.offset(index as isize)
        as *mut ecs_term_t;
    return (*term).inout as ::core::ffi::c_int == EcsOut as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_is_set(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> bool {
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"it->flags & EcsIterIsValid\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            340 as int32_t,
            b"operation invalid before calling next()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"it->flags & (1u << 0u)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                340 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_set(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            342 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                342 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_set(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            344 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                344 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_set(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*it).set_fields as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << index as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_is_self(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> bool {
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            356 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                356 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_self(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            358 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                358 as ::core::ffi::c_uint,
                b"_Bool ecs_field_is_self(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*it).sources.is_null()
        || *(*it).sources.offset(index as isize) == 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_id(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> ecs_id_t {
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            370 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                370 as ::core::ffi::c_uint,
                b"ecs_id_t ecs_field_id(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            372 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                372 as ::core::ffi::c_uint,
                b"ecs_id_t ecs_field_id(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return *(*it).ids.offset(index as isize);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_column(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> int32_t {
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            384 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                384 as ::core::ffi::c_uint,
                b"int32_t ecs_field_column(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            386 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                386 as ::core::ffi::c_uint,
                b"int32_t ecs_field_column(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_field_is_set(it, index) {
        return -(1 as int32_t);
    }
    if !(*it).columns.is_null()
        && *(*it).columns.offset(index as isize) as ::core::ffi::c_int
            >= 0 as ::core::ffi::c_int
    {
        return ecs_table_column_to_type_index(
            (*it).table,
            *(*it).columns.offset(index as isize) as int32_t,
        );
    }
    if !(*it).trs.is_null() && !(*(*it).trs.offset(index as isize)).is_null() {
        return (**(*it).trs.offset(index as isize)).index as int32_t;
    }
    let mut src: ecs_entity_t = *(*it).sources.offset(index as isize);
    if !(src != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"src != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            401 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if src != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"src != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                401 as ::core::ffi::c_uint,
                b"int32_t ecs_field_column(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut r: *mut ecs_record_t = flecs_entities_get((*it).world, src);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            403 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !r.is_null() {} else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                403 as ::core::ffi::c_uint,
                b"int32_t ecs_field_column(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*r).table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            404 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !(*r).table.is_null() {} else {
            __assert_fail(
                b"r->table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                404 as ::core::ffi::c_uint,
                b"int32_t ecs_field_column(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cr: *mut ecs_component_record_t = flecs_components_get(
        (*it).world,
        *(*it).ids.offset(index as isize),
    );
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            407 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !cr.is_null() {} else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                407 as ::core::ffi::c_uint,
                b"int32_t ecs_field_column(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, (*r).table);
    if tr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"tr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            409 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if !tr.is_null() {} else {
            __assert_fail(
                b"tr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                409 as ::core::ffi::c_uint,
                b"int32_t ecs_field_column(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*tr).index as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_src(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> ecs_entity_t {
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            420 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                420 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_field_src(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            422 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                422 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_field_src(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*it).sources.is_null() {
        return *(*it).sources.offset(index as isize)
    } else {
        return 0 as ecs_entity_t
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_size(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> size_t {
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            439 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                439 as ::core::ffi::c_uint,
                b"size_t ecs_field_size(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            441 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                441 as ::core::ffi::c_uint,
                b"size_t ecs_field_size(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return *(*it).sizes.offset(index as isize) as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_field_stride(
    mut it: *const ecs_iter_t,
    mut index: int8_t,
) -> size_t {
    if !(index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            453 as int32_t,
            b"invalid field index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                453 as ::core::ffi::c_uint,
                b"size_t ecs_field_stride(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            455 as int32_t,
            b"field index %d out of bounds\0" as *const u8 as *const ::core::ffi::c_char,
            index as ::core::ffi::c_int,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (index as ::core::ffi::c_int) < (*it).field_count as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"index < it->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                455 as ::core::ffi::c_uint,
                b"size_t ecs_field_stride(const ecs_iter_t *, int8_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut column: int16_t = *(*it).columns.offset(index as isize);
    if column as ::core::ffi::c_int >= 0 as ::core::ffi::c_int && !(*it).table.is_null()
    {
        return (*(*(*(*it).table).data.columns.offset(column as isize)).ti).size
            as size_t;
    }
    return *(*it).sizes.offset(index as isize) as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_next(mut iter: *mut ecs_iter_t) -> bool {
    if iter.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"iter != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            470 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !iter.is_null() {} else {
            __assert_fail(
                b"iter != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                470 as ::core::ffi::c_uint,
                b"_Bool ecs_iter_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*iter).next.is_none() {
        ecs_assert_log_(
            2 as int32_t,
            b"iter->next != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            471 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*iter).next.is_some() {} else {
            __assert_fail(
                b"iter->next != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                471 as ::core::ffi::c_uint,
                b"_Bool ecs_iter_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*iter).next.expect("non-null function pointer")(iter);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_count(mut it: *mut ecs_iter_t) -> int32_t {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            480 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                480 as ::core::ffi::c_uint,
                b"int32_t ecs_iter_count(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*it).flags = ((*it).flags as ::core::ffi::c_uint
        | (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint) as ecs_flags32_t;
    let mut count: int32_t = 0 as int32_t;
    while ecs_iter_next(it) {
        count += (*it).count;
    }
    return count;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_first(mut it: *mut ecs_iter_t) -> ecs_entity_t {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            496 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                496 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_iter_first(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*it).flags = ((*it).flags as ::core::ffi::c_uint
        | (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint) as ecs_flags32_t;
    let mut result: ecs_entity_t = 0 as ecs_entity_t;
    if ecs_iter_next(it) {
        result = *(*it).entities.offset(0 as ::core::ffi::c_int as isize);
        ecs_iter_fini(it);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_is_true(mut it: *mut ecs_iter_t) -> bool {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            514 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                514 as ::core::ffi::c_uint,
                b"_Bool ecs_iter_is_true(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*it).flags = ((*it).flags as ::core::ffi::c_uint
        | (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint) as ecs_flags32_t;
    let mut result: bool = ecs_iter_next(it);
    if result {
        ecs_iter_fini(it);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_get_var(
    mut it: *mut ecs_iter_t,
    mut var_id: int32_t,
) -> ecs_entity_t {
    if !(var_id >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            535 as int32_t,
            b"invalid variable index %d\0" as *const u8 as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if var_id >= 0 as int32_t {} else {
            __assert_fail(
                b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                535 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_iter_get_var(ecs_iter_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(var_id < ecs_iter_get_var_count(it)) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            537 as int32_t,
            b"variable index %d out of bounds\0" as *const u8
                as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if var_id < ecs_iter_get_var_count(it) {} else {
            __assert_fail(
                b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                537 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_iter_get_var(ecs_iter_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_iter_get_vars(it).is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_iter_get_vars(it) != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            538 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !ecs_iter_get_vars(it).is_null() {} else {
            __assert_fail(
                b"ecs_iter_get_vars(it) != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                538 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_iter_get_var(ecs_iter_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut var: *mut ecs_var_t = (ecs_iter_get_vars
        as unsafe extern "C" fn(*const ecs_iter_t) -> *mut ecs_var_t)(it)
        .offset(var_id as isize) as *mut ecs_var_t;
    let mut e: ecs_entity_t = (*var).entity;
    if e == 0 {
        let mut table: *mut ecs_table_t = (*var).range.table;
        if table.is_null() && var_id == 0 {
            table = (*it).table;
        }
        if !table.is_null() {
            if (*var).range.count == 1 as int32_t
                || ecs_table_count(table) == 1 as int32_t
            {
                if !(ecs_table_count(table) > (*var).range.offset) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"ecs_table_count(table) > var->range.offset\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        551 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_2: {
                    if ecs_table_count(table) > (*var).range.offset {} else {
                        __assert_fail(
                            b"ecs_table_count(table) > var->range.offset\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            551 as ::core::ffi::c_uint,
                            b"ecs_entity_t ecs_iter_get_var(ecs_iter_t *, int32_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                e = *ecs_table_entities(table).offset((*var).range.offset as isize);
            }
        }
    } else {
        if !ecs_is_valid((*it).world, e) {
            ecs_assert_log_(
                7 as int32_t,
                b"ecs_is_valid(it->world, e)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                556 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if ecs_is_valid((*it).world, e) {} else {
                __assert_fail(
                    b"ecs_is_valid(it->world, e)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    556 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_iter_get_var(ecs_iter_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    return e;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_get_var_as_table(
    mut it: *mut ecs_iter_t,
    mut var_id: int32_t,
) -> *mut ecs_table_t {
    if !(var_id >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            569 as int32_t,
            b"invalid variable index %d\0" as *const u8 as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if var_id >= 0 as int32_t {} else {
            __assert_fail(
                b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                569 as ::core::ffi::c_uint,
                b"ecs_table_t *ecs_iter_get_var_as_table(ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(var_id < ecs_iter_get_var_count(it)) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            571 as int32_t,
            b"variable index %d out of bounds\0" as *const u8
                as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if var_id < ecs_iter_get_var_count(it) {} else {
            __assert_fail(
                b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                571 as ::core::ffi::c_uint,
                b"ecs_table_t *ecs_iter_get_var_as_table(ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_iter_get_vars(it).is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_iter_get_vars(it) != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            572 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !ecs_iter_get_vars(it).is_null() {} else {
            __assert_fail(
                b"ecs_iter_get_vars(it) != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                572 as ::core::ffi::c_uint,
                b"ecs_table_t *ecs_iter_get_var_as_table(ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut var: *mut ecs_var_t = (ecs_iter_get_vars
        as unsafe extern "C" fn(*const ecs_iter_t) -> *mut ecs_var_t)(it)
        .offset(var_id as isize) as *mut ecs_var_t;
    let mut table: *mut ecs_table_t = (*var).range.table;
    if table.is_null() && var_id == 0 {
        table = (*it).table;
    }
    if table.is_null() {
        let mut e: ecs_entity_t = (*var).entity;
        if e != 0 {
            let mut r: *mut ecs_record_t = flecs_entities_get((*it).world, e);
            if !r.is_null() {
                table = (*r).table;
                if ecs_table_count(table) != 1 as int32_t {
                    return ::core::ptr::null_mut::<ecs_table_t>();
                }
            }
        }
    }
    if !table.is_null() {
        if (*var).range.offset != 0 {
            return ::core::ptr::null_mut::<ecs_table_t>();
        }
        if (*var).range.count == 0 || ecs_table_count(table) == (*var).range.count {
            return table;
        }
    }
    return ::core::ptr::null_mut::<ecs_table_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_get_var_as_range(
    mut it: *mut ecs_iter_t,
    mut var_id: int32_t,
) -> ecs_table_range_t {
    if !(var_id >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            617 as int32_t,
            b"invalid variable index %d\0" as *const u8 as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if var_id >= 0 as int32_t {} else {
            __assert_fail(
                b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                617 as ::core::ffi::c_uint,
                b"ecs_table_range_t ecs_iter_get_var_as_range(ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(var_id < ecs_iter_get_var_count(it)) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            619 as int32_t,
            b"variable index %d out of bounds\0" as *const u8
                as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if var_id < ecs_iter_get_var_count(it) {} else {
            __assert_fail(
                b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                619 as ::core::ffi::c_uint,
                b"ecs_table_range_t ecs_iter_get_var_as_range(ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_iter_get_vars(it).is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_iter_get_vars(it) != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            620 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !ecs_iter_get_vars(it).is_null() {} else {
            __assert_fail(
                b"ecs_iter_get_vars(it) != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                620 as ::core::ffi::c_uint,
                b"ecs_table_range_t ecs_iter_get_var_as_range(ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_table_range_t = ecs_table_range_t {
        table: ::core::ptr::null_mut::<ecs_table_t>(),
        offset: 0,
        count: 0,
    };
    let mut var: *mut ecs_var_t = (ecs_iter_get_vars
        as unsafe extern "C" fn(*const ecs_iter_t) -> *mut ecs_var_t)(it)
        .offset(var_id as isize) as *mut ecs_var_t;
    let mut table: *mut ecs_table_t = (*var).range.table;
    if table.is_null() && var_id == 0 {
        table = (*it).table;
    }
    if table.is_null() {
        let mut e: ecs_entity_t = (*var).entity;
        if e != 0 {
            let mut r: *mut ecs_record_t = flecs_entities_get((*it).world, e);
            if !r.is_null() {
                result.table = (*r).table;
                result.offset = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
                result.count = 1 as ::core::ffi::c_int as int32_t;
            }
        }
    } else {
        result.table = table;
        result.offset = (*var).range.offset;
        result.count = (*var).range.count;
        if result.count == 0 {
            result.count = ecs_table_count(table);
        }
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_get_var_name(
    mut it: *const ecs_iter_t,
    mut var_id: int32_t,
) -> *const ::core::ffi::c_char {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            658 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                658 as ::core::ffi::c_uint,
                b"const char *ecs_iter_get_var_name(const ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if var_id == 0 as int32_t {
        return b"this\0" as *const u8 as *const ::core::ffi::c_char;
    }
    let mut query: *const ecs_query_t = (*it).query;
    if query.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            666 as int32_t,
            b"can only obtain variable name for iterators that iterate query\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !query.is_null() {} else {
            __assert_fail(
                b"query != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                666 as ::core::ffi::c_uint,
                b"const char *ecs_iter_get_var_name(const ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(var_id < (*query).var_count as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id < query->var_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            668 as int32_t,
            b"variable index out of range for query\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if var_id < (*query).var_count as int32_t {} else {
            __assert_fail(
                b"var_id < query->var_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                668 as ::core::ffi::c_uint,
                b"const char *ecs_iter_get_var_name(const ecs_iter_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return *(*query).vars.offset(var_id as isize);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_get_var_count(mut it: *const ecs_iter_t) -> int32_t {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            678 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                678 as ::core::ffi::c_uint,
                b"int32_t ecs_iter_get_var_count(const ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*it).query.is_null() {
        return (*(*it).query).var_count as int32_t;
    }
    return 1 as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_get_vars(mut it: *const ecs_iter_t) -> *mut ecs_var_t {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            691 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                691 as ::core::ffi::c_uint,
                b"ecs_var_t *ecs_iter_get_vars(const ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).query.is_null() {
        return ::core::ptr::null_mut::<ecs_var_t>();
    }
    if !(*it).chain_it.is_null() {
        return ecs_iter_get_vars((*it).chain_it);
    }
    return (*it).priv_.iter.query.vars as *mut ecs_var_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_var_is_constrained(
    mut it: *mut ecs_iter_t,
    mut var_id: int32_t,
) -> bool {
    if !(*it).chain_it.is_null() {
        return ecs_iter_var_is_constrained((*it).chain_it, var_id);
    }
    return (*it).constrained_vars as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << var_id != 0 as ::core::ffi::c_ulonglong;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_set_var(
    mut it: *mut ecs_iter_t,
    mut var_id: int32_t,
    mut entity: ecs_entity_t,
) {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            723 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                723 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var(ecs_iter_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*it).chain_it.is_null() {
        ecs_iter_set_var((*it).chain_it, var_id, entity);
        return;
    }
    if !(var_id >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            731 as int32_t,
            b"invalid variable index %d\0" as *const u8 as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if var_id >= 0 as int32_t {} else {
            __assert_fail(
                b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                731 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var(ecs_iter_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            732 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if entity != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                732 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var(ecs_iter_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"!(it->flags & EcsIterIsValid)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            734 as int32_t,
            b"cannot constrain variable while iterating\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {} else {
            __assert_fail(
                b"!(it->flags & (1u << 0u))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                734 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var(ecs_iter_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(var_id < 64 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id < FLECS_QUERY_VARIABLE_COUNT_MAX\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            737 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if var_id < 64 as int32_t {} else {
            __assert_fail(
                b"var_id < 64\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                737 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var(ecs_iter_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(var_id < ecs_iter_get_var_count(it)) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            739 as int32_t,
            b"variable index %d out of bounds\0" as *const u8
                as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if var_id < ecs_iter_get_var_count(it) {} else {
            __assert_fail(
                b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                739 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var(ecs_iter_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_iter_get_vars(it).is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_iter_get_vars(it) != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            740 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if !ecs_iter_get_vars(it).is_null() {} else {
            __assert_fail(
                b"ecs_iter_get_vars(it) != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                740 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var(ecs_iter_t *, int32_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut var: *mut ecs_var_t = (ecs_iter_get_vars
        as unsafe extern "C" fn(*const ecs_iter_t) -> *mut ecs_var_t)(it)
        .offset(var_id as isize) as *mut ecs_var_t;
    (*var).entity = entity;
    let mut r: *mut ecs_record_t = flecs_entities_get((*it).world, entity);
    if !r.is_null() {
        (*var).range.table = (*r).table;
        (*var).range.offset = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
        (*var).range.count = 1 as ::core::ffi::c_int as int32_t;
    } else {
        (*var).range.table = ::core::ptr::null_mut::<ecs_table_t>();
        (*var).range.offset = 0 as ::core::ffi::c_int as int32_t;
        (*var).range.count = 0 as ::core::ffi::c_int as int32_t;
    }
    (*it).constrained_vars = ((*it).constrained_vars as ::core::ffi::c_ulonglong
        | (1 as ::core::ffi::c_ulonglong) << var_id) as ecs_flags64_t;
    flecs_query_iter_constrain(it);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_set_var_as_table(
    mut it: *mut ecs_iter_t,
    mut var_id: int32_t,
    mut table: *const ecs_table_t,
) {
    let mut range: ecs_table_range_t = ecs_table_range_t {
        table: table as uintptr_t as *mut ecs_table_t,
        offset: 0,
        count: 0,
    };
    ecs_iter_set_var_as_range(it, var_id, &raw mut range);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_set_var_as_range(
    mut it: *mut ecs_iter_t,
    mut var_id: int32_t,
    mut range: *const ecs_table_range_t,
) {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            802 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                802 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var_as_range(ecs_iter_t *, int32_t, const ecs_table_range_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*it).chain_it.is_null() {
        ecs_iter_set_var_as_range((*it).chain_it, var_id, range);
        return;
    }
    if !(var_id >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            810 as int32_t,
            b"invalid variable index %d\0" as *const u8 as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if var_id >= 0 as int32_t {} else {
            __assert_fail(
                b"var_id >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                810 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var_as_range(ecs_iter_t *, int32_t, const ecs_table_range_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(var_id < ecs_iter_get_var_count(it)) {
        ecs_assert_log_(
            2 as int32_t,
            b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            813 as int32_t,
            b"variable index %d out of bounds\0" as *const u8
                as *const ::core::ffi::c_char,
            var_id,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if var_id < ecs_iter_get_var_count(it) {} else {
            __assert_fail(
                b"var_id < ecs_iter_get_var_count(it)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                813 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var_as_range(ecs_iter_t *, int32_t, const ecs_table_range_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if range.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"range != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            820 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !range.is_null() {} else {
            __assert_fail(
                b"range != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                820 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var_as_range(ecs_iter_t *, int32_t, const ecs_table_range_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*range).table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"range->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            821 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !(*range).table.is_null() {} else {
            __assert_fail(
                b"range->table != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                821 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var_as_range(ecs_iter_t *, int32_t, const ecs_table_range_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*range).offset == 0 || (*range).offset < ecs_table_count((*range).table)) {
        ecs_assert_log_(
            2 as int32_t,
            b"!range->offset || range->offset < ecs_table_count(range->table)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            823 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if (*range).offset == 0 || (*range).offset < ecs_table_count((*range).table)
        {} else {
            __assert_fail(
                b"!range->offset || range->offset < ecs_table_count(range->table)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                823 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var_as_range(ecs_iter_t *, int32_t, const ecs_table_range_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*range).offset + (*range).count <= ecs_table_count((*range).table)) {
        ecs_assert_log_(
            2 as int32_t,
            b"(range->offset + range->count) <= ecs_table_count(range->table)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            825 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if (*range).offset + (*range).count <= ecs_table_count((*range).table) {} else {
            __assert_fail(
                b"(range->offset + range->count) <= ecs_table_count(range->table)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                825 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var_as_range(ecs_iter_t *, int32_t, const ecs_table_range_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(it->flags & EcsIterIsValid)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            828 as int32_t,
            b"cannot set query variables while iterating\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_6: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {} else {
            __assert_fail(
                b"!(it->flags & (1u << 0u))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                828 as ::core::ffi::c_uint,
                b"void ecs_iter_set_var_as_range(ecs_iter_t *, int32_t, const ecs_table_range_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut var: *mut ecs_var_t = (ecs_iter_get_vars
        as unsafe extern "C" fn(*const ecs_iter_t) -> *mut ecs_var_t)(it)
        .offset(var_id as isize) as *mut ecs_var_t;
    (*var).range = *range;
    if (*range).count == 1 as int32_t {
        let mut table: *mut ecs_table_t = (*range).table;
        (*var).entity = *ecs_table_entities(table).offset((*range).offset as isize);
    } else {
        (*var).entity = 0 as ecs_entity_t;
    }
    (*it).constrained_vars = ((*it).constrained_vars as ::core::ffi::c_ulonglong
        | (1 as ::core::ffi::c_ulonglong) << var_id) as ecs_flags64_t;
    flecs_query_iter_constrain(it);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_get_group(mut it: *const ecs_iter_t) -> uint64_t {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            872 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                872 as ::core::ffi::c_uint,
                b"uint64_t ecs_iter_get_group(const ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*it).chain_it.is_null() {
        return ecs_iter_get_group((*it).chain_it);
    }
    if (*it).query.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            879 as int32_t,
            b"ecs_iter_get_group must be called on iterator that iterates a query\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*it).query.is_null() {} else {
            __assert_fail(
                b"it->query != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                879 as ::core::ffi::c_uint,
                b"uint64_t ecs_iter_get_group(const ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut qit: *const ecs_query_iter_t = &raw const (*it).priv_.iter.query;
    if (*qit).group.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"qit->group != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            883 as int32_t,
            b"ecs_iter_get_group must be called on iterator that iterates a cached query (query is uncached)\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(*qit).group.is_null() {} else {
            __assert_fail(
                b"qit->group != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                883 as ::core::ffi::c_uint,
                b"uint64_t ecs_iter_get_group(const ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*(*qit).group).info.id;
}
unsafe extern "C" fn ecs_chained_iter_fini(mut it: *mut ecs_iter_t) {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            895 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                895 as ::core::ffi::c_uint,
                b"void ecs_chained_iter_fini(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).chain_it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->chain_it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            896 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*it).chain_it.is_null() {} else {
            __assert_fail(
                b"it->chain_it != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                896 as ::core::ffi::c_uint,
                b"void ecs_chained_iter_fini(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_iter_fini((*it).chain_it);
    (*it).chain_it = ::core::ptr::null_mut::<ecs_iter_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_page_iter(
    mut it: *const ecs_iter_t,
    mut offset: int32_t,
    mut limit: int32_t,
) -> ecs_iter_t {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            908 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                908 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_page_iter(const ecs_iter_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).next.is_none() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->next != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            909 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*it).next.is_some() {} else {
            __assert_fail(
                b"it->next != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                909 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_page_iter(const ecs_iter_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_iter_t = *it;
    result.priv_.stack_cursor = ::core::ptr::null_mut::<ecs_stack_cursor_t>();
    result.priv_.iter.page = ecs_page_iter_t {
        offset: offset,
        limit: limit,
        remaining: limit,
    };
    result.next = Some(ecs_page_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
        as ecs_iter_next_action_t;
    result.fini = Some(
        ecs_chained_iter_fini as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_fini_action_t;
    result.chain_it = it as uintptr_t as *mut ecs_iter_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_page_next(mut it: *mut ecs_iter_t) -> bool {
    let mut current_block: u64;
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            931 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                931 as ::core::ffi::c_uint,
                b"_Bool ecs_page_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).chain_it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->chain_it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            932 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*it).chain_it.is_null() {} else {
            __assert_fail(
                b"it->chain_it != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                932 as ::core::ffi::c_uint,
                b"_Bool ecs_page_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*it).next
        == Some(ecs_page_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool))
    {
        ecs_assert_log_(
            2 as int32_t,
            b"it->next == ecs_page_next\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            933 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*it).next
            == Some(ecs_page_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
        {} else {
            __assert_fail(
                b"it->next == ecs_page_next\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                933 as ::core::ffi::c_uint,
                b"_Bool ecs_page_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut chain_it: *mut ecs_iter_t = (*it).chain_it;
    loop {
        if !ecs_iter_next(chain_it) {
            current_block = 1201892328890801187;
            break;
        }
        let mut iter: *mut ecs_page_iter_t = &raw mut (*it).priv_.iter.page;
        memcpy(
            it as *mut ::core::ffi::c_void,
            chain_it as *const ::core::ffi::c_void,
            224 as ::core::ffi::c_ulong as size_t,
        );
        if (*chain_it).table.is_null() && (*chain_it).count == 0 {
            current_block = 10194733585746885519;
            break;
        }
        let mut offset: int32_t = (*iter).offset;
        let mut limit: int32_t = (*iter).limit;
        if !(offset != 0 || limit != 0) {
            if (*it).count != 0 {
                current_block = 10194733585746885519;
                break;
            } else {
                current_block = 1201892328890801187;
                break;
            }
        } else {
            let mut count: int32_t = (*it).count;
            let mut remaining: int32_t = (*iter).remaining;
            if offset != 0 {
                if offset > count {
                    (*iter).offset -= count;
                    (*it).count = 0 as ::core::ffi::c_int as int32_t;
                    current_block = 15652330335145281839;
                } else {
                    (*iter).offset = 0 as ::core::ffi::c_int as int32_t;
                    (*it).offset = offset;
                    (*it).count -= offset;
                    count = (*it).count;
                    if !(*it).table.is_null() {
                        (*it).entities = (ecs_table_entities
                            as unsafe extern "C" fn(
                                *const ecs_table_t,
                            ) -> *const ecs_entity_t)((*it).table)
                            .offset((*it).offset as isize) as *const ecs_entity_t;
                    } else {
                        (*it).entities = (*it).entities.offset(offset as isize)
                            as *const ecs_entity_t;
                    }
                    current_block = 15597372965620363352;
                }
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {
                    if remaining != 0 {
                        if remaining > count {
                            (*iter).remaining -= count;
                        } else {
                            (*it).count = remaining;
                            (*iter).remaining = 0 as ::core::ffi::c_int as int32_t;
                        }
                    } else if limit != 0 {
                        current_block = 15639133720959526021;
                        break;
                    }
                }
                _ => {}
            }
            if !((*it).count == 0 as int32_t) {
                current_block = 10194733585746885519;
                break;
            }
        }
    }
    match current_block {
        10194733585746885519 => return true_0 != 0,
        15639133720959526021 => {
            ecs_iter_fini(chain_it);
        }
        _ => {}
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_worker_iter(
    mut it: *const ecs_iter_t,
    mut index: int32_t,
    mut count: int32_t,
) -> ecs_iter_t {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1013 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1013 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_worker_iter(const ecs_iter_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).next.is_none() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->next != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1014 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*it).next.is_some() {} else {
            __assert_fail(
                b"it->next != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1014 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_worker_iter(const ecs_iter_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(count > 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"count > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1015 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if count > 0 as int32_t {} else {
            __assert_fail(
                b"count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1015 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_worker_iter(const ecs_iter_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1017 as int32_t,
            b"invalid worker index %d\0" as *const u8 as *const ::core::ffi::c_char,
            index,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if index >= 0 as int32_t {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1017 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_worker_iter(const ecs_iter_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index < count) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1018 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if index < count {} else {
            __assert_fail(
                b"index < count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1018 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_worker_iter(const ecs_iter_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_iter_t = *it;
    result.priv_.stack_cursor = ::core::ptr::null_mut::<ecs_stack_cursor_t>();
    result.priv_.iter.worker = ecs_worker_iter_t {
        index: index,
        count: count,
    };
    result.next = Some(ecs_worker_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
        as ecs_iter_next_action_t;
    result.fini = Some(
        ecs_chained_iter_fini as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_fini_action_t;
    result.chain_it = it as uintptr_t as *mut ecs_iter_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_worker_next(mut it: *mut ecs_iter_t) -> bool {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1039 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1039 as ::core::ffi::c_uint,
                b"_Bool ecs_worker_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).chain_it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it->chain_it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1040 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*it).chain_it.is_null() {} else {
            __assert_fail(
                b"it->chain_it != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1040 as ::core::ffi::c_uint,
                b"_Bool ecs_worker_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*it).next
        == Some(ecs_worker_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool))
    {
        ecs_assert_log_(
            2 as int32_t,
            b"it->next == ecs_worker_next\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1041 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*it).next
            == Some(ecs_worker_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
        {} else {
            __assert_fail(
                b"it->next == ecs_worker_next\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/iter.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1041 as ::core::ffi::c_uint,
                b"_Bool ecs_worker_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut chain_it: *mut ecs_iter_t = (*it).chain_it;
    let mut iter: *mut ecs_worker_iter_t = &raw mut (*it).priv_.iter.worker;
    let mut res_count: int32_t = (*iter).count;
    let mut res_index: int32_t = (*iter).index;
    let mut per_worker: int32_t = 0;
    let mut first: int32_t = 0;
    loop {
        if !ecs_iter_next(chain_it) {
            return false_0 != 0;
        }
        memcpy(
            it as *mut ::core::ffi::c_void,
            chain_it as *const ::core::ffi::c_void,
            224 as ::core::ffi::c_ulong as size_t,
        );
        let mut count: int32_t = (*it).count;
        per_worker = count / res_count;
        first = per_worker * res_index;
        count -= per_worker * res_count;
        if count != 0 {
            if res_index < count {
                per_worker += 1;
                first += res_index;
            } else {
                first += count;
            }
        }
        if per_worker == 0 && (*it).table.is_null() {
            if res_index == 0 as int32_t {
                return true_0 != 0
            } else {
                ecs_iter_fini(chain_it);
                return false_0 != 0;
            }
        }
        if !(per_worker == 0) {
            break;
        }
    }
    (*it).frame_offset += first;
    (*it).count = per_worker;
    (*it).offset += first;
    if !(*it).table.is_null() {
        (*it).entities = (ecs_table_entities
            as unsafe extern "C" fn(
                *const ecs_table_t,
            ) -> *const ecs_entity_t)((*it).table)
            .offset((*it).offset as isize) as *const ecs_entity_t;
    } else {
        (*it).entities = (*it).entities.offset(first as isize) as *const ecs_entity_t;
    }
    return true_0 != 0;
}

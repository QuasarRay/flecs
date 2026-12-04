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
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_balloc(allocator: *mut ecs_block_allocator_t) -> *mut ::core::ffi::c_void;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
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
    fn ecs_query_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_table_get_dirty_state(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
    ) -> *mut int32_t;
    fn flecs_query_cache_is_trivial(cache: *const ecs_query_cache_t) -> bool;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_table_column_t {
    pub table: *mut ecs_table_t,
    pub column: int32_t,
}
pub const EcsIterNoData: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsIterFixedInChangeComputed: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 16 as ::core::ffi::c_uint;
pub const EcsIterFixedInChanged: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_uint;
pub const EcsIterSkip: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 18 as ::core::ffi::c_uint;
pub const EcsQueryHasChangeDetection: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
unsafe extern "C" fn flecs_query_get_tr(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
    mut table: *mut ecs_table_t,
) -> *const ecs_table_record_t {
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
    if cr.is_null() {
        return ::core::ptr::null::<ecs_table_record_t>();
    }
    return flecs_component_get_table(cr, table);
}
unsafe extern "C" fn flecs_query_get_column_for_field(
    mut q: *const ecs_query_t,
    mut match_0: *mut ecs_query_cache_match_t,
    mut field: int32_t,
    mut out: *mut flecs_table_column_t,
) {
    if !(field >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"field >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            36 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if field >= 0 as int32_t {} else {
            __assert_fail(
                b"field >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                36 as ::core::ffi::c_uint,
                b"void flecs_query_get_column_for_field(const ecs_query_t *, ecs_query_cache_match_t *, int32_t, flecs_table_column_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(field < (*q).field_count as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"field < q->field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            37 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if field < (*q).field_count as int32_t {} else {
            __assert_fail(
                b"field < q->field_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                37 as ::core::ffi::c_uint,
                b"void flecs_query_get_column_for_field(const ecs_query_t *, ecs_query_cache_match_t *, int32_t, flecs_table_column_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut column: int32_t = *(*match_0).base.columns.offset(field as isize) as int32_t;
    if column != -(1 as int32_t) {
        (*out).table = (*match_0).base.table;
        (*out).column = column;
        return;
    }
    if !((*match_0)._trs.is_null() || (*(*match_0)._trs.offset(field as isize)).is_null()
        || (**(*match_0)._trs.offset(field as isize)).column as ::core::ffi::c_int
            == -(1 as ::core::ffi::c_int))
    {
        ecs_assert_log_(
            7 as int32_t,
            b"!match->_trs || !match->_trs[field] || match->_trs[field]->column == -1\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            48 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*match_0)._trs.is_null()
            || (*(*match_0)._trs.offset(field as isize)).is_null()
            || (**(*match_0)._trs.offset(field as isize)).column as ::core::ffi::c_int
                == -(1 as ::core::ffi::c_int)
        {} else {
            __assert_fail(
                b"!match->_trs || !match->_trs[field] || match->_trs[field]->column == -1\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                48 as ::core::ffi::c_uint,
                b"void flecs_query_get_column_for_field(const ecs_query_t *, ecs_query_cache_match_t *, int32_t, flecs_table_column_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src: ecs_entity_t = if !(*match_0)._sources.is_null() {
        *(*match_0)._sources.offset(field as isize)
    } else {
        0 as ecs_entity_t
    };
    if src == 0 {
        (*out).table = ::core::ptr::null_mut::<ecs_table_t>();
        (*out).column = -(1 as ::core::ffi::c_int) as int32_t;
        return;
    }
    let mut r: *mut ecs_record_t = flecs_entities_get((*q).world, src);
    if r.is_null() || (*r).table.is_null() {
        (*out).table = ::core::ptr::null_mut::<ecs_table_t>();
        (*out).column = -(1 as ::core::ffi::c_int) as int32_t;
        return;
    }
    let mut id: ecs_id_t = if !(*match_0)._ids.is_null() {
        *(*match_0)._ids.offset(field as isize)
    } else {
        *(*q).ids.offset(field as isize)
    };
    let mut tr: *const ecs_table_record_t = flecs_query_get_tr(
        (*q).world,
        id,
        (*r).table,
    );
    if tr.is_null() {
        (*out).table = ::core::ptr::null_mut::<ecs_table_t>();
        (*out).column = -(1 as ::core::ffi::c_int) as int32_t;
        return;
    }
    (*out).table = (*r).table;
    (*out).column = (*tr).column as int32_t;
}
unsafe extern "C" fn flecs_query_get_match_monitor(
    mut impl_0: *mut ecs_query_impl_t,
    mut match_0: *mut ecs_query_cache_match_t,
) -> bool {
    if match_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"match != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            83 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !match_0.is_null() {} else {
            __assert_fail(
                b"match != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                83 as ::core::ffi::c_uint,
                b"_Bool flecs_query_get_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cache: *mut ecs_query_cache_t = (*impl_0).cache as *mut ecs_query_cache_t;
    if cache.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cache != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            86 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !cache.is_null() {} else {
            __assert_fail(
                b"cache != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                86 as ::core::ffi::c_uint,
                b"_Bool flecs_query_get_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_query_cache_is_trivial(cache) {
        ecs_assert_log_(
            1 as int32_t,
            b"!flecs_query_cache_is_trivial(cache)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            88 as int32_t,
            b"query was not created with change detection enabled\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !flecs_query_cache_is_trivial(cache) {} else {
            __assert_fail(
                b"!flecs_query_cache_is_trivial(cache)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                88 as ::core::ffi::c_uint,
                b"_Bool flecs_query_get_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*match_0)._monitor.is_null() {
        return false_0 != 0;
    }
    let mut monitor: *mut int32_t = flecs_balloc(&raw mut (*cache).allocators.monitors)
        as *mut int32_t;
    *monitor.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int
        as int32_t;
    let mut q: *const ecs_query_t = (*cache).query;
    let mut i: int32_t = 0;
    let mut field: int32_t = -(1 as int32_t);
    let mut term_count: int32_t = (*q).term_count as int32_t;
    let mut tc: flecs_table_column_t = flecs_table_column_t {
        table: ::core::ptr::null_mut::<ecs_table_t>(),
        column: 0,
    };
    let mut current_block_23: u64;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < term_count {
        if field == (*(*q).terms.offset(i as isize)).field_index as int32_t {
            if *monitor.offset((field + 1 as int32_t) as isize) != -(1 as int32_t) {
                current_block_23 = 1054647088692577877;
            } else {
                current_block_23 = 2838571290723028321;
            }
        } else {
            current_block_23 = 2838571290723028321;
        }
        match current_block_23 {
            2838571290723028321 => {
                field = (*(*q).terms.offset(i as isize)).field_index as int32_t;
                *monitor.offset((field + 1 as int32_t) as isize) = -(1
                    as ::core::ffi::c_int) as int32_t;
                if !((*(*q).terms.offset(i as isize)).inout as ::core::ffi::c_int
                    != EcsIn as ::core::ffi::c_int
                    && (*(*q).terms.offset(i as isize)).inout as ::core::ffi::c_int
                        != EcsInOut as ::core::ffi::c_int
                    && (*(*q).terms.offset(i as isize)).inout as ::core::ffi::c_int
                        != EcsInOutDefault as ::core::ffi::c_int)
                {
                    if !((*match_0).base.set_fields as ::core::ffi::c_ulonglong
                        & (1 as ::core::ffi::c_ulonglong) << field == 0)
                    {
                        flecs_query_get_column_for_field(q, match_0, field, &raw mut tc);
                        if !(tc.column == -(1 as int32_t)) {
                            *monitor.offset((field + 1 as int32_t) as isize) = 0
                                as ::core::ffi::c_int as int32_t;
                        }
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    (*match_0)._monitor = monitor;
    (*impl_0).pub_0.flags = ((*impl_0).pub_0.flags as ::core::ffi::c_uint
        | EcsQueryHasChangeDetection) as ecs_flags32_t;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_get_fixed_monitor(
    mut impl_0: *mut ecs_query_impl_t,
    mut check: bool,
) -> bool {
    let mut q: *mut ecs_query_t = &raw mut (*impl_0).pub_0;
    let mut world: *mut ecs_world_t = (*q).world;
    let mut terms: *mut ecs_term_t = (*q).terms;
    let mut i: int32_t = 0;
    let mut term_count: int32_t = (*q).term_count as int32_t;
    if (*impl_0).monitor.is_null() {
        (*impl_0).monitor = flecs_balloc_w_dbg_info(
            flecs_allocator_get(
                &raw mut (*(*impl_0).stage).allocator,
                ::core::mem::size_of::<int32_t>() as ecs_size_t
                    * (*q).field_count as ecs_size_t,
            ),
            b"int32_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut int32_t;
        check = false_0 != 0;
    }
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < term_count {
        let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        let mut field_index: int16_t = (*term).field_index as int16_t;
        if !((*q).read_fields
            & flecs_ito_(
                ::core::mem::size_of::<uint32_t>() as size_t,
                flecs_signed_uint32_t__ != 0,
                ((1 as ::core::ffi::c_int) << field_index as ::core::ffi::c_int)
                    < 0 as ::core::ffi::c_int,
                ((1 as ::core::ffi::c_int) << field_index as ::core::ffi::c_int)
                    as uint64_t,
                b"illegal conversion from value (1 << field_index) to type uint32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_flags32_t == 0)
        {
            if !((*term).src.id as ::core::ffi::c_ulonglong & EcsIsEntity == 0) {
                let mut src: ecs_entity_t = ((*term).src.id as ::core::ffi::c_ulonglong
                    & !EcsTermRefFlags) as ecs_entity_t;
                if !(src != 0 as ecs_entity_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"src != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        170 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if src != 0 as ecs_entity_t {} else {
                        __assert_fail(
                            b"src != 0\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            170 as ::core::ffi::c_uint,
                            b"_Bool flecs_query_get_fixed_monitor(ecs_query_impl_t *, _Bool)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut r: *mut ecs_record_t = flecs_entities_get(world, src);
                if !(r.is_null() || (*r).table.is_null()) {
                    let mut cr: *mut ecs_component_record_t = flecs_components_get(
                        world,
                        (*term).id,
                    );
                    if !cr.is_null() {
                        let mut tr: *const ecs_table_record_t = flecs_component_get_table(
                            cr,
                            (*r).table,
                        );
                        if !tr.is_null() {
                            let mut dirty_state: *mut int32_t = flecs_table_get_dirty_state(
                                world,
                                (*r).table,
                            );
                            if dirty_state.is_null() {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"dirty_state != NULL\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    189 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_0: {
                                if !dirty_state.is_null() {} else {
                                    __assert_fail(
                                        b"dirty_state != ((void*)0)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        189 as ::core::ffi::c_uint,
                                        b"_Bool flecs_query_get_fixed_monitor(ecs_query_impl_t *, _Bool)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            if !check {
                                *(*impl_0).monitor.offset(field_index as isize) = *dirty_state
                                    .offset(
                                        ((*tr).column as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int) as isize,
                                    );
                            } else if *(*impl_0).monitor.offset(field_index as isize)
                                != *dirty_state
                                    .offset(
                                        ((*tr).column as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int) as isize,
                                    )
                            {
                                return true_0 != 0
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    return !check;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_update_fixed_monitor(
    mut impl_0: *mut ecs_query_impl_t,
) -> bool {
    return flecs_query_get_fixed_monitor(impl_0, false_0 != 0);
}
unsafe extern "C" fn flecs_query_check_fixed_monitor(
    mut impl_0: *mut ecs_query_impl_t,
) -> bool {
    return flecs_query_get_fixed_monitor(impl_0, true_0 != 0);
}
unsafe extern "C" fn flecs_query_check_match_monitor_term(
    mut impl_0: *mut ecs_query_impl_t,
    mut match_0: *mut ecs_query_cache_match_t,
    mut field: int32_t,
) -> bool {
    if match_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"match != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            223 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !match_0.is_null() {} else {
            __assert_fail(
                b"match != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                223 as ::core::ffi::c_uint,
                b"_Bool flecs_query_check_match_monitor_term(ecs_query_impl_t *, ecs_query_cache_match_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cache: *mut ecs_query_cache_t = (*impl_0).cache as *mut ecs_query_cache_t;
    if cache.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cache != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            226 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !cache.is_null() {} else {
            __assert_fail(
                b"cache != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                226 as ::core::ffi::c_uint,
                b"_Bool flecs_query_check_match_monitor_term(ecs_query_impl_t *, ecs_query_cache_match_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_query_cache_is_trivial(cache) {
        ecs_assert_log_(
            1 as int32_t,
            b"!flecs_query_cache_is_trivial(cache)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            228 as int32_t,
            b"query was not created with change detection enabled\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !flecs_query_cache_is_trivial(cache) {} else {
            __assert_fail(
                b"!flecs_query_cache_is_trivial(cache)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                228 as ::core::ffi::c_uint,
                b"_Bool flecs_query_check_match_monitor_term(ecs_query_impl_t *, ecs_query_cache_match_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_query_get_match_monitor(impl_0, match_0) {
        return true_0 != 0;
    }
    let mut monitor: *mut int32_t = (*match_0)._monitor;
    let mut state: int32_t = *monitor.offset(field as isize);
    if state == -(1 as int32_t) {
        return false_0 != 0;
    }
    let mut table: *mut ecs_table_t = (*match_0).base.table;
    if !table.is_null() {
        let mut dirty_state: *mut int32_t = flecs_table_get_dirty_state(
            (*(*cache).query).stage,
            table,
        );
        if dirty_state.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"dirty_state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                244 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !dirty_state.is_null() {} else {
                __assert_fail(
                    b"dirty_state != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    244 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_check_match_monitor_term(ecs_query_impl_t *, ecs_query_cache_match_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if field == 0 {
            return *monitor.offset(0 as ::core::ffi::c_int as isize)
                != *dirty_state.offset(0 as ::core::ffi::c_int as isize);
        }
    } else if field == 0 {
        return false_0 != 0
    }
    let mut cur: flecs_table_column_t = flecs_table_column_t {
        table: ::core::ptr::null_mut::<ecs_table_t>(),
        column: 0,
    };
    flecs_query_get_column_for_field(
        &raw mut (*impl_0).pub_0,
        match_0,
        field - 1 as int32_t,
        &raw mut cur,
    );
    if !(cur.column != -(1 as int32_t)) {
        ecs_assert_log_(
            7 as int32_t,
            b"cur.column != -1\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            255 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if cur.column != -(1 as int32_t) {} else {
            __assert_fail(
                b"cur.column != -1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                255 as ::core::ffi::c_uint,
                b"_Bool flecs_query_check_match_monitor_term(ecs_query_impl_t *, ecs_query_cache_match_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return *monitor.offset(field as isize)
        != *flecs_table_get_dirty_state((*(*cache).query).stage, cur.table)
            .offset((cur.column + 1 as int32_t) as isize);
}
unsafe extern "C" fn flecs_query_check_cache_monitor(
    mut impl_0: *mut ecs_query_impl_t,
) -> bool {
    let mut cache: *mut ecs_query_cache_t = (*impl_0).cache as *mut ecs_query_cache_t;
    if cache.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cache != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            266 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cache.is_null() {} else {
            __assert_fail(
                b"cache != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                266 as ::core::ffi::c_uint,
                b"_Bool flecs_query_check_cache_monitor(ecs_query_impl_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cache).match_count != (*cache).prev_match_count {
        return true_0 != 0;
    }
    let mut cur: *const ecs_query_cache_group_t = (*cache).first_group;
    while !cur.is_null() {
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw const (*cur).tables);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut qm: *mut ecs_query_cache_match_t = ecs_vec_get(
                &raw const (*cur).tables,
                ::core::mem::size_of::<ecs_query_cache_match_t>() as ecs_size_t,
                i,
            ) as *mut ecs_query_cache_match_t;
            if flecs_query_check_table_monitor(impl_0, qm, -(1 as int32_t)) {
                return true_0 != 0;
            }
            if !(*qm).wildcard_matches.is_null() {
                let mut wc_qms: *mut ecs_query_cache_match_t = ecs_vec_first(
                    (*qm).wildcard_matches,
                ) as *mut ecs_query_cache_match_t;
                let mut j: int32_t = 0;
                let mut wc_count: int32_t = ecs_vec_count((*qm).wildcard_matches);
                j = 0 as ::core::ffi::c_int as int32_t;
                while j < wc_count {
                    if flecs_query_check_table_monitor(
                        impl_0,
                        wc_qms.offset(j as isize) as *mut ecs_query_cache_match_t,
                        -(1 as int32_t),
                    ) {
                        return true_0 != 0;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        cur = (*cur).next;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_init_query_monitors(mut impl_0: *mut ecs_query_impl_t) {
    let mut cache: *mut ecs_query_cache_t = (*impl_0).cache as *mut ecs_query_cache_t;
    if !cache.is_null() {
        let mut cur: *const ecs_query_cache_group_t = (*cache).first_group;
        while !cur.is_null() {
            let mut i: int32_t = 0;
            let mut count: int32_t = ecs_vec_count(&raw const (*cur).tables);
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut qm: *mut ecs_query_cache_match_t = ecs_vec_get(
                    &raw const (*cur).tables,
                    ::core::mem::size_of::<ecs_query_cache_match_t>() as ecs_size_t,
                    i,
                ) as *mut ecs_query_cache_match_t;
                flecs_query_get_match_monitor(impl_0, qm);
                if !(*qm).wildcard_matches.is_null() {
                    let mut wc_qms: *mut ecs_query_cache_match_t = ecs_vec_first(
                        (*qm).wildcard_matches,
                    ) as *mut ecs_query_cache_match_t;
                    let mut j: int32_t = 0;
                    let mut wc_count: int32_t = ecs_vec_count((*qm).wildcard_matches);
                    j = 0 as ::core::ffi::c_int as int32_t;
                    while j < wc_count {
                        flecs_query_get_match_monitor(
                            impl_0,
                            wc_qms.offset(j as isize) as *mut ecs_query_cache_match_t,
                        );
                        j += 1;
                    }
                }
                i += 1;
            }
            cur = (*cur).next;
        }
    }
}
unsafe extern "C" fn flecs_query_check_match_monitor(
    mut impl_0: *mut ecs_query_impl_t,
    mut match_0: *mut ecs_query_cache_match_t,
    mut it: *const ecs_iter_t,
) -> bool {
    if match_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"match != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            334 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !match_0.is_null() {} else {
            __assert_fail(
                b"match != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                334 as ::core::ffi::c_uint,
                b"_Bool flecs_query_check_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *, const ecs_iter_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cache: *mut ecs_query_cache_t = (*impl_0).cache as *mut ecs_query_cache_t;
    if cache.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cache != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            337 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !cache.is_null() {} else {
            __assert_fail(
                b"cache != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                337 as ::core::ffi::c_uint,
                b"_Bool flecs_query_check_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *, const ecs_iter_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_query_cache_is_trivial(cache) {
        ecs_assert_log_(
            1 as int32_t,
            b"!flecs_query_cache_is_trivial(cache)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            339 as int32_t,
            b"query was not created with change detection enabled\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !flecs_query_cache_is_trivial(cache) {} else {
            __assert_fail(
                b"!flecs_query_cache_is_trivial(cache)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                339 as ::core::ffi::c_uint,
                b"_Bool flecs_query_check_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *, const ecs_iter_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_query_get_match_monitor(impl_0, match_0) {
        return true_0 != 0;
    }
    let mut monitor: *mut int32_t = (*match_0)._monitor;
    let mut table: *mut ecs_table_t = (*match_0).base.table;
    let mut dirty_state: *mut int32_t = ::core::ptr::null_mut::<int32_t>();
    if !table.is_null() {
        dirty_state = flecs_table_get_dirty_state((*(*cache).query).stage, table);
        if dirty_state.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"dirty_state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                351 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !dirty_state.is_null() {} else {
                __assert_fail(
                    b"dirty_state != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    351 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_check_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *, const ecs_iter_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if *monitor.offset(0 as ::core::ffi::c_int as isize)
            != *dirty_state.offset(0 as ::core::ffi::c_int as isize)
        {
            return true_0 != 0;
        }
    }
    let mut query: *const ecs_query_t = (*cache).query;
    let mut world: *mut ecs_world_t = (*query).stage;
    let mut i: int32_t = 0;
    let mut field_count: int32_t = (*query).field_count as int32_t;
    let mut set_fields: ecs_flags64_t = 0 as ecs_flags64_t;
    if !it.is_null() {
        set_fields = (*it).set_fields as ecs_flags64_t;
    } else {
        set_fields = (*match_0).base.set_fields as ecs_flags64_t;
    }
    let mut sources: *mut ecs_entity_t = (*match_0)._sources;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < field_count {
        let mut mon: int32_t = *monitor.offset((i + 1 as int32_t) as isize);
        if !(mon == -(1 as int32_t)) {
            let mut set_field_index: int32_t = i;
            if !it.is_null() && !(*cache).field_map.is_null() {
                set_field_index = *(*cache).field_map.offset(i as isize) as int32_t;
            }
            if !(set_fields as ::core::ffi::c_ulonglong
                & (1 as ::core::ffi::c_ulonglong) << set_field_index == 0)
            {
                let mut column: int32_t = *(*match_0).base.columns.offset(i as isize)
                    as int32_t;
                let mut src: ecs_entity_t = if !sources.is_null() {
                    *sources.offset(i as isize)
                } else {
                    0 as ecs_entity_t
                };
                if src == 0 {
                    if column >= 0 as int32_t {
                        if dirty_state.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"dirty_state != NULL\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                392 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_3: {
                            if !dirty_state.is_null() {} else {
                                __assert_fail(
                                    b"dirty_state != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    392 as ::core::ffi::c_uint,
                                    b"_Bool flecs_query_check_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *, const ecs_iter_t *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        if mon != *dirty_state.offset((column + 1 as int32_t) as isize) {
                            return true_0 != 0;
                        }
                    }
                } else {
                    if (*match_0)._sources.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"match->_sources != NULL\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            404 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_4: {
                        if !(*match_0)._sources.is_null() {} else {
                            __assert_fail(
                                b"match->_sources != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                404 as ::core::ffi::c_uint,
                                b"_Bool flecs_query_check_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *, const ecs_iter_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let mut tc: flecs_table_column_t = flecs_table_column_t {
                        table: ::core::ptr::null_mut::<ecs_table_t>(),
                        column: 0,
                    };
                    flecs_query_get_column_for_field(query, match_0, i, &raw mut tc);
                    if !(tc.table.is_null() || tc.column < 0 as int32_t) {
                        let mut src_dirty_state: *mut int32_t = flecs_table_get_dirty_state(
                            world,
                            tc.table,
                        );
                        if mon
                            != *src_dirty_state
                                .offset((tc.column + 1 as int32_t) as isize)
                        {
                            return true_0 != 0;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_check_table_monitor_match(
    mut impl_0: *mut ecs_query_impl_t,
    mut qm: *mut ecs_query_cache_match_t,
    mut field: int32_t,
) -> bool {
    if field == -(1 as int32_t) {
        if flecs_query_check_match_monitor(
            impl_0,
            qm,
            ::core::ptr::null::<ecs_iter_t>(),
        ) {
            return true_0 != 0;
        }
    } else if flecs_query_check_match_monitor_term(impl_0, qm, field) {
        return true_0 != 0
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_check_table_monitor(
    mut impl_0: *mut ecs_query_impl_t,
    mut qm: *mut ecs_query_cache_match_t,
    mut field: int32_t,
) -> bool {
    if flecs_query_check_table_monitor_match(impl_0, qm, field) {
        return true_0 != 0;
    }
    if !(*qm).wildcard_matches.is_null() {
        let mut wc_qms: *mut ecs_query_cache_match_t = ecs_vec_first(
            (*qm).wildcard_matches,
        ) as *mut ecs_query_cache_match_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count((*qm).wildcard_matches);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            if flecs_query_check_table_monitor_match(
                impl_0,
                wc_qms.offset(i as isize) as *mut ecs_query_cache_match_t,
                field,
            ) {
                return true_0 != 0;
            }
            i += 1;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_mark_fields_dirty(
    mut impl_0: *mut ecs_query_impl_t,
    mut it: *mut ecs_iter_t,
) {
    let mut q: *mut ecs_query_t = &raw mut (*impl_0).pub_0;
    let mut world: *mut ecs_world_t = (*q).world;
    if !(*world).has_dirty_state {
        return;
    }
    let mut write_fields: ecs_flags32_t = (*q).write_fields & !(*q).fixed_fields
        & (*it).set_fields & !(*impl_0).dont_fragment_fields;
    if write_fields == 0 || (*it).flags & EcsIterNoData as ecs_flags32_t != 0 {
        return;
    }
    let mut i: int16_t = 0;
    let mut field_count: int16_t = (*q).field_count as int16_t;
    let mut current_block_25: u64;
    i = 0 as int16_t;
    while (i as ::core::ffi::c_int) < field_count as ::core::ffi::c_int {
        let mut field_bit: ecs_flags32_t = ((1 as ::core::ffi::c_uint)
            << i as ::core::ffi::c_int) as ecs_flags32_t;
        if !(write_fields & field_bit == 0) {
            let mut src: ecs_entity_t = *(*it).sources.offset(i as isize);
            let mut table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
            if src == 0 {
                table = (*it).table;
                current_block_25 = 1054647088692577877;
            } else {
                let mut r: *mut ecs_record_t = flecs_entities_get(world, src);
                if r.is_null()
                    || {
                        table = (*r).table;
                        table.is_null()
                    }
                {
                    current_block_25 = 15619007995458559411;
                } else if (*q).shared_readonly_fields
                    & flecs_ito_(
                        ::core::mem::size_of::<uint32_t>() as size_t,
                        flecs_signed_uint32_t__ != 0,
                        ((1 as ::core::ffi::c_int) << i as ::core::ffi::c_int)
                            < 0 as ::core::ffi::c_int,
                        ((1 as ::core::ffi::c_int) << i as ::core::ffi::c_int)
                            as uint64_t,
                        b"illegal conversion from value (1 << i) to type uint32_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as ecs_flags32_t != 0
                {
                    current_block_25 = 15619007995458559411;
                } else {
                    current_block_25 = 1054647088692577877;
                }
            }
            match current_block_25 {
                15619007995458559411 => {}
                _ => {
                    let mut tr: *const ecs_table_record_t = if !(*it).trs.is_null() {
                        *(*it).trs.offset(i as isize)
                    } else {
                        ::core::ptr::null::<ecs_table_record_t>()
                    };
                    if tr.is_null() {
                        tr = flecs_query_get_tr(
                            world,
                            *(*it).ids.offset(i as isize),
                            table,
                        );
                        if tr.is_null() {
                            current_block_25 = 15619007995458559411;
                        } else {
                            current_block_25 = 2838571290723028321;
                        }
                    } else {
                        current_block_25 = 2838571290723028321;
                    }
                    match current_block_25 {
                        15619007995458559411 => {}
                        _ => {
                            let mut type_index: int32_t = (*tr).index as int32_t;
                            if !(type_index >= 0 as int32_t) {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"type_index >= 0\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    515 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label: {
                                if type_index >= 0 as int32_t {} else {
                                    __assert_fail(
                                        b"type_index >= 0\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        515 as ::core::ffi::c_uint,
                                        b"void flecs_query_mark_fields_dirty(ecs_query_impl_t *, ecs_iter_t *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            if table.is_null() {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"table != NULL\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    517 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_0: {
                                if !table.is_null() {} else {
                                    __assert_fail(
                                        b"table != ((void*)0)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        517 as ::core::ffi::c_uint,
                                        b"void flecs_query_mark_fields_dirty(ecs_query_impl_t *, ecs_iter_t *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            let mut dirty_state: *mut int32_t = (*table).dirty_state;
                            if !dirty_state.is_null() {
                                if !(type_index < (*table).type_0.count) {
                                    ecs_assert_log_(
                                        7 as int32_t,
                                        b"type_index < table->type.count\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        523 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label_1: {
                                    if type_index < (*table).type_0.count {} else {
                                        __assert_fail(
                                            b"type_index < table->type.count\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            523 as ::core::ffi::c_uint,
                                            b"void flecs_query_mark_fields_dirty(ecs_query_impl_t *, ecs_iter_t *)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                let mut column: int32_t = *(*table)
                                    .column_map
                                    .offset(type_index as isize) as int32_t;
                                let ref mut fresh0 = *dirty_state
                                    .offset((column + 1 as int32_t) as isize);
                                *fresh0 += 1;
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_mark_fixed_fields_dirty(
    mut impl_0: *mut ecs_query_impl_t,
    mut it: *mut ecs_iter_t,
) {
    let mut q: *mut ecs_query_t = &raw mut (*impl_0).pub_0;
    let mut world: *mut ecs_world_t = (*q).world;
    if !(*world).has_dirty_state {
        return;
    }
    let mut fixed_write_fields: ecs_flags32_t = (*q).write_fields & (*q).fixed_fields;
    if fixed_write_fields == 0 {
        return;
    }
    let mut i: int32_t = 0;
    let mut field_count: int32_t = (*q).field_count as int32_t;
    let mut current_block_18: u64;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < field_count {
        if !(fixed_write_fields
            & flecs_ito_(
                ::core::mem::size_of::<uint32_t>() as size_t,
                flecs_signed_uint32_t__ != 0,
                (1 as ::core::ffi::c_int) << i < 0 as ::core::ffi::c_int,
                ((1 as ::core::ffi::c_int) << i) as uint64_t,
                b"illegal conversion from value (1 << i) to type uint32_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as ecs_flags32_t == 0)
        {
            let mut src: ecs_entity_t = *(*it).sources.offset(i as isize);
            if !(src != 0 as ecs_entity_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"src != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    553 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if src != 0 as ecs_entity_t {} else {
                    __assert_fail(
                        b"src != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        553 as ::core::ffi::c_uint,
                        b"void flecs_query_mark_fixed_fields_dirty(ecs_query_impl_t *, ecs_iter_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut r: *mut ecs_record_t = flecs_entities_get(world, src);
            let mut table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
            if !(r.is_null()
                || {
                    table = (*r).table;
                    table.is_null()
                })
            {
                let mut dirty_state: *mut int32_t = (*table).dirty_state;
                if !dirty_state.is_null() {
                    let mut tr: *const ecs_table_record_t = if !(*it).trs.is_null() {
                        *(*it).trs.offset(i as isize)
                    } else {
                        ::core::ptr::null::<ecs_table_record_t>()
                    };
                    if tr.is_null() {
                        tr = flecs_query_get_tr(
                            world,
                            *(*it).ids.offset(i as isize),
                            table,
                        );
                        if tr.is_null() {
                            current_block_18 = 15619007995458559411;
                        } else {
                            current_block_18 = 26972500619410423;
                        }
                    } else {
                        current_block_18 = 26972500619410423;
                    }
                    match current_block_18 {
                        15619007995458559411 => {}
                        _ => {
                            if !((*tr).column as ::core::ffi::c_int
                                >= 0 as ::core::ffi::c_int)
                            {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"tr->column >= 0\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    574 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_0: {
                                if (*tr).column as ::core::ffi::c_int
                                    >= 0 as ::core::ffi::c_int
                                {} else {
                                    __assert_fail(
                                        b"tr->column >= 0\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        574 as ::core::ffi::c_uint,
                                        b"void flecs_query_mark_fixed_fields_dirty(ecs_query_impl_t *, ecs_iter_t *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            let mut column: int32_t = *(*table)
                                .column_map
                                .offset((*tr).index as isize) as int32_t;
                            let ref mut fresh1 = *dirty_state
                                .offset((column + 1 as int32_t) as isize);
                            *fresh1 += 1;
                        }
                    }
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_sync_match_monitor(
    mut impl_0: *mut ecs_query_impl_t,
    mut match_0: *mut ecs_query_cache_match_t,
) {
    if match_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"match != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            585 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !match_0.is_null() {} else {
            __assert_fail(
                b"match != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                585 as ::core::ffi::c_uint,
                b"void flecs_query_sync_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cache: *mut ecs_query_cache_t = (*impl_0).cache as *mut ecs_query_cache_t;
    if cache.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cache != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            588 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !cache.is_null() {} else {
            __assert_fail(
                b"cache != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                588 as ::core::ffi::c_uint,
                b"void flecs_query_sync_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_query_cache_is_trivial(cache) {
        ecs_assert_log_(
            1 as int32_t,
            b"!flecs_query_cache_is_trivial(cache)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            590 as int32_t,
            b"query was not created with change detection enabled\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !flecs_query_cache_is_trivial(cache) {} else {
            __assert_fail(
                b"!flecs_query_cache_is_trivial(cache)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                590 as ::core::ffi::c_uint,
                b"void flecs_query_sync_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*match_0)._monitor.is_null() {
        if (*impl_0).pub_0.flags & EcsQueryHasChangeDetection as ecs_flags32_t != 0 {
            flecs_query_get_match_monitor(impl_0, match_0);
        } else {
            return
        }
    }
    let mut monitor: *mut int32_t = (*match_0)._monitor;
    let mut table: *mut ecs_table_t = (*match_0).base.table;
    if !table.is_null() {
        let mut dirty_state: *mut int32_t = flecs_table_get_dirty_state(
            (*(*cache).query).stage,
            table,
        );
        if dirty_state.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"dirty_state != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                605 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !dirty_state.is_null() {} else {
                __assert_fail(
                    b"dirty_state != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    605 as ::core::ffi::c_uint,
                    b"void flecs_query_sync_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        *monitor.offset(0 as ::core::ffi::c_int as isize) = *dirty_state
            .offset(0 as ::core::ffi::c_int as isize);
    }
    let mut q: *mut ecs_query_t = (*cache).query;
    let mut tc: flecs_table_column_t = flecs_table_column_t {
        table: ::core::ptr::null_mut::<ecs_table_t>(),
        column: 0,
    };
    let mut t: int32_t = 0;
    let mut term_count: int32_t = (*q).term_count as int32_t;
    t = 0 as ::core::ffi::c_int as int32_t;
    while t < term_count {
        let mut field: int32_t = (*(*q).terms.offset(t as isize)).field_index as int32_t;
        if !(*monitor.offset((field + 1 as int32_t) as isize) == -(1 as int32_t)) {
            flecs_query_get_column_for_field(q, match_0, field, &raw mut tc);
            if !tc.table.is_null() {
                if !((*q).stage == (*q).world) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"q->stage == q->world\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        625 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_3: {
                    if (*q).stage == (*q).world {} else {
                        __assert_fail(
                            b"q->stage == q->world\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            625 as ::core::ffi::c_uint,
                            b"void flecs_query_sync_match_monitor(ecs_query_impl_t *, ecs_query_cache_match_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                *monitor.offset((field + 1 as int32_t) as isize) = *flecs_table_get_dirty_state(
                        (*q).stage,
                        tc.table,
                    )
                    .offset((tc.column + 1 as int32_t) as isize);
            }
        }
        t += 1;
    }
    (*cache).prev_match_count = (*cache).match_count;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_changed(mut q: *mut ecs_query_t) -> bool {
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            639 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                639 as ::core::ffi::c_uint,
                b"_Bool ecs_query_changed(ecs_query_t *)\0" as *const u8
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
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            639 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                639 as ::core::ffi::c_uint,
                b"_Bool ecs_query_changed(ecs_query_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_query_impl_t = q as uintptr_t as *mut ecs_query_impl_t;
    if !((*q).cache_kind as ::core::ffi::c_uint
        != EcsQueryCacheNone as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        ecs_assert_log_(
            1 as int32_t,
            b"q->cache_kind != EcsQueryCacheNone\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            643 as int32_t,
            b"change detection is only supported on cached queries\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*q).cache_kind as ::core::ffi::c_uint
            != EcsQueryCacheNone as ::core::ffi::c_int as ::core::ffi::c_uint
        {} else {
            __assert_fail(
                b"q->cache_kind != EcsQueryCacheNone\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                643 as ::core::ffi::c_uint,
                b"_Bool ecs_query_changed(ecs_query_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*q).read_fields & (*q).fixed_fields != 0 {
        if (*impl_0).monitor.is_null() {
            flecs_query_get_fixed_monitor(impl_0, false_0 != 0);
        }
    }
    if !(*impl_0).monitor.is_null() {
        if flecs_query_check_fixed_monitor(impl_0) {
            return true_0 != 0;
        }
    }
    if !(*impl_0).cache.is_null() {
        if (*impl_0).pub_0.flags & EcsQueryHasChangeDetection as ecs_flags32_t == 0 {
            flecs_query_init_query_monitors(impl_0);
        }
        return flecs_query_check_cache_monitor(impl_0);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_changed(mut it: *mut ecs_iter_t) -> bool {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            679 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                679 as ::core::ffi::c_uint,
                b"_Bool ecs_iter_changed(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*it).next
        == Some(ecs_query_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool))
    {
        ecs_assert_log_(
            6 as int32_t,
            b"it->next == ecs_query_next\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            680 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*it).next
            == Some(ecs_query_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
        {} else {
            __assert_fail(
                b"it->next == ecs_query_next\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                680 as ::core::ffi::c_uint,
                b"_Bool ecs_iter_changed(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"ECS_BIT_IS_SET(it->flags, EcsIterIsValid)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            682 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"((it->flags) & ((1u << 0u)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                682 as ::core::ffi::c_uint,
                b"_Bool ecs_iter_changed(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_query_impl_t = (*it).query as uintptr_t
        as *mut ecs_query_impl_t;
    let mut q: *mut ecs_query_t = &raw mut (*impl_0).pub_0;
    if (*q).read_fields & (*q).fixed_fields != 0 {
        if (*it).flags & EcsIterFixedInChangeComputed as ecs_flags32_t == 0 {
            (*it).flags = ((*it).flags as ::core::ffi::c_uint
                | EcsIterFixedInChangeComputed) as ecs_flags32_t;
            if flecs_query_check_fixed_monitor(impl_0) as ::core::ffi::c_int != 0 {
                (*it).flags = ((*it).flags as ::core::ffi::c_uint
                    | (1 as ::core::ffi::c_uint) << 17 as ::core::ffi::c_uint)
                    as ecs_flags32_t;
            } else {
                (*it).flags = ((*it).flags as ::core::ffi::c_uint
                    & !((1 as ::core::ffi::c_uint) << 17 as ::core::ffi::c_uint))
                    as ecs_flags32_t;
            };
        }
        if (*it).flags & EcsIterFixedInChanged as ecs_flags32_t != 0 {
            return true_0 != 0;
        }
    }
    if !(*impl_0).cache.is_null() {
        let mut qm: *mut ecs_query_cache_match_t = (*it).priv_.iter.query.elem;
        if qm.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"qm != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                706 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !qm.is_null() {} else {
                __assert_fail(
                    b"qm != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    706 as ::core::ffi::c_uint,
                    b"_Bool ecs_iter_changed(ecs_iter_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        return flecs_query_check_match_monitor(impl_0, qm, it);
    } else {
        return false_0 != 0
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_iter_skip(mut it: *mut ecs_iter_t) {
    if !((*it).next
        == Some(ecs_query_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool))
    {
        ecs_assert_log_(
            2 as int32_t,
            b"it->next == ecs_query_next\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            718 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*it).next
            == Some(ecs_query_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
        {} else {
            __assert_fail(
                b"it->next == ecs_query_next\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                718 as ::core::ffi::c_uint,
                b"void ecs_iter_skip(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"ECS_BIT_IS_SET(it->flags, EcsIterIsValid)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            720 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*it).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"((it->flags) & ((1u << 0u)))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/cache/change_detection.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                720 as ::core::ffi::c_uint,
                b"void ecs_iter_skip(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterSkip) as ecs_flags32_t;
}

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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn ecs_map_reclaim(map: *mut ecs_map_t);
    fn ecs_strbuf_append(
        buffer: *mut ecs_strbuf_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    fn ecs_strbuf_list_push(
        buffer: *mut ecs_strbuf_t,
        list_open: *const ::core::ffi::c_char,
        separator: *const ::core::ffi::c_char,
    );
    fn ecs_strbuf_list_pop(
        buffer: *mut ecs_strbuf_t,
        list_close: *const ::core::ffi::c_char,
    );
    fn ecs_strbuf_list_append(
        buffer: *mut ecs_strbuf_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_strbuf_list_appendstr(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
    );
    fn ecs_strbuf_written(buffer: *const ecs_strbuf_t) -> int32_t;
    static mut ecs_os_api: ecs_os_api_t;
    static ECS_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsThis: ecs_entity_t;
    static EcsPredEq: ecs_entity_t;
    static EcsPredMatch: ecs_entity_t;
    static EcsPredLookup: ecs_entity_t;
    static EcsScopeOpen: ecs_entity_t;
    static EcsScopeClose: ecs_entity_t;
    fn flecs_poly_is_(object: *const ::core::ffi::c_void, type_0: int32_t) -> bool;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_get_path_w_sep_buf(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
        buf: *mut ecs_strbuf_t,
        escape: bool,
    );
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_flag_str(component_flags: uint64_t) -> *const ::core::ffi::c_char;
    fn ecs_term_ref_is_set(ref_0: *const ecs_term_ref_t) -> bool;
    fn ecs_term_match_0(term: *const ecs_term_t) -> bool;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_colorize_buf(
        msg: *mut ::core::ffi::c_char,
        enable_colors: bool,
        buf: *mut ecs_strbuf_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_strbuf_list_elem {
    pub count: int32_t,
    pub separator: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_strbuf_t {
    pub content: *mut ::core::ffi::c_char,
    pub length: ecs_size_t,
    pub size: ecs_size_t,
    pub list_stack: [ecs_strbuf_list_elem; 32],
    pub list_sp: int32_t,
    pub small_string: [::core::ffi::c_char; 512],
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
pub const EcsQueryLookup: C2RustUnnamed_7 = 55;
pub const EcsQueryPredNeqMatch: C2RustUnnamed_7 = 32;
pub const EcsQueryPredEqMatch: C2RustUnnamed_7 = 31;
pub const EcsQueryPredNeqName: C2RustUnnamed_7 = 30;
pub const EcsQueryPredEqName: C2RustUnnamed_7 = 29;
pub const EcsVarTable: C2RustUnnamed_6 = 1;
pub const EcsQueryMemberNeq: C2RustUnnamed_7 = 34;
pub const EcsQueryMemberEq: C2RustUnnamed_7 = 33;
pub const EcsQueryToggleOption: C2RustUnnamed_7 = 36;
pub const EcsQueryToggle: C2RustUnnamed_7 = 35;
pub const EcsQueryIfSet: C2RustUnnamed_7 = 24;
pub const EcsQueryTriv: C2RustUnnamed_7 = 4;
pub const EcsQueryIfVar: C2RustUnnamed_7 = 23;
pub const EcsQueryOptional: C2RustUnnamed_7 = 22;
pub const EcsQueryOr: C2RustUnnamed_7 = 21;
pub const EcsQueryNot: C2RustUnnamed_7 = 25;
pub const EcsQueryNothing: C2RustUnnamed_7 = 64;
pub const EcsQueryYield: C2RustUnnamed_7 = 63;
pub const EcsQueryPairEq: C2RustUnnamed_7 = 62;
pub const EcsQueryContain: C2RustUnnamed_7 = 61;
pub const EcsQuerySetId: C2RustUnnamed_7 = 60;
pub const EcsQuerySetIds: C2RustUnnamed_7 = 59;
pub const EcsQuerySetFixed: C2RustUnnamed_7 = 58;
pub const EcsQuerySetThis: C2RustUnnamed_7 = 57;
pub const EcsQuerySetVars: C2RustUnnamed_7 = 56;
pub const EcsQueryChildrenWc: C2RustUnnamed_7 = 54;
pub const EcsQueryChildren: C2RustUnnamed_7 = 53;
pub const EcsQueryTreeWith: C2RustUnnamed_7 = 44;
pub const EcsQueryTreeSelfUpNot: C2RustUnnamed_7 = 52;
pub const EcsQueryTreeUpNot: C2RustUnnamed_7 = 51;
pub const EcsQueryTreeSelfUpPost: C2RustUnnamed_7 = 50;
pub const EcsQueryTreeUpPost: C2RustUnnamed_7 = 49;
pub const EcsQueryTreeSelfUpPre: C2RustUnnamed_7 = 48;
pub const EcsQueryTreeUpPre: C2RustUnnamed_7 = 47;
pub const EcsQueryTreePost: C2RustUnnamed_7 = 46;
pub const EcsQueryTreePre: C2RustUnnamed_7 = 45;
pub const EcsQueryTreeWildcard: C2RustUnnamed_7 = 43;
pub const EcsQueryTree: C2RustUnnamed_7 = 42;
pub const EcsQuerySparseUp: C2RustUnnamed_7 = 40;
pub const EcsQuerySparseSelfUp: C2RustUnnamed_7 = 39;
pub const EcsQuerySparseNot: C2RustUnnamed_7 = 38;
pub const EcsQuerySparseWith: C2RustUnnamed_7 = 41;
pub const EcsQuerySparse: C2RustUnnamed_7 = 37;
pub const EcsQueryPredNeq: C2RustUnnamed_7 = 28;
pub const EcsQueryPredEq: C2RustUnnamed_7 = 27;
pub const EcsQueryEnd: C2RustUnnamed_7 = 26;
pub const EcsQueryReset: C2RustUnnamed_7 = 20;
pub const EcsQueryEach: C2RustUnnamed_7 = 19;
pub const EcsQueryIdsAll: C2RustUnnamed_7 = 18;
pub const EcsQueryIdsLeft: C2RustUnnamed_7 = 17;
pub const EcsQueryIdsRight: C2RustUnnamed_7 = 16;
pub const EcsQueryIds: C2RustUnnamed_7 = 15;
pub const EcsQueryNotFrom: C2RustUnnamed_7 = 14;
pub const EcsQueryOrFrom: C2RustUnnamed_7 = 13;
pub const EcsQueryAndFrom: C2RustUnnamed_7 = 12;
pub const EcsQueryTrav: C2RustUnnamed_7 = 11;
pub const EcsQueryWithWcTgt: C2RustUnnamed_7 = 10;
pub const EcsQueryWith: C2RustUnnamed_7 = 9;
pub const EcsQuerySelfUp: C2RustUnnamed_7 = 8;
pub const EcsQueryUp: C2RustUnnamed_7 = 7;
pub const EcsQueryIsCache: C2RustUnnamed_7 = 6;
pub const EcsQueryCache: C2RustUnnamed_7 = 5;
pub const EcsQueryAndWcTgt: C2RustUnnamed_7 = 3;
pub const EcsQueryAndAny: C2RustUnnamed_7 = 2;
pub const EcsQueryAnd: C2RustUnnamed_7 = 1;
pub const EcsQueryAll: C2RustUnnamed_7 = 0;
pub type ecs_write_flags_t = ecs_flags64_t;
pub type C2RustUnnamed_6 = ::core::ffi::c_uint;
pub const EcsVarAny: C2RustUnnamed_6 = 2;
pub const EcsVarEntity: C2RustUnnamed_6 = 0;
pub type C2RustUnnamed_7 = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_compile_ctrlflow_t {
    pub lbl_query: ecs_query_lbl_t,
    pub lbl_begin: ecs_query_lbl_t,
    pub lbl_cond_eval: ecs_query_lbl_t,
    pub written_or: ecs_write_flags_t,
    pub cond_written_or: ecs_write_flags_t,
    pub src_or: ecs_query_ref_t,
    pub src_written_or: bool,
    pub in_or: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_compile_ctx_t {
    pub ops: *mut ecs_vec_t,
    pub written: ecs_write_flags_t,
    pub cond_written: ecs_write_flags_t,
    pub ctrlflow: [ecs_query_compile_ctrlflow_t; 8],
    pub cur: *mut ecs_query_compile_ctrlflow_t,
    pub scope: int32_t,
    pub scope_is_not: ecs_flags32_t,
    pub oper: ecs_oper_kind_t,
    pub skipped: int32_t,
}
pub const EcsOsApiLogWithColors: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsTermMatchAny: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsTermMatchAnySrc: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsTermTransitive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsTermIdInherited: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ecs_world_t_magic: ::core::ffi::c_int = 0x65637377 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_STRBUF_INIT: ecs_strbuf_t = ecs_strbuf_t {
    content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    length: 0,
    size: 0,
    list_stack: [ecs_strbuf_list_elem {
        count: 0,
        separator: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 32],
    list_sp: 0,
    small_string: [0; 512],
};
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
pub const EcsVarNone: ecs_var_id_t = -(1 as ::core::ffi::c_int) as ecs_var_id_t;
pub const EcsThisName: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"this\0")
};
pub const EcsQueryIsEntity: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const EcsQueryIsVar: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const EcsQuerySrc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EcsQueryFirst: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EcsQuerySecond: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const flecs_signed_int16_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint8_t__: ::core::ffi::c_int = false_0;
#[no_mangle]
pub unsafe extern "C" fn flecs_utovar(mut val: uint64_t) -> ecs_var_id_t {
    return flecs_ito_(
        ::core::mem::size_of::<uint8_t>() as size_t,
        flecs_signed_uint8_t__ != 0,
        false_0 != 0,
        val,
        b"illegal conversion from value (val) to type uint8_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as ecs_var_id_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_op_str(
    mut kind: uint16_t,
) -> *const ::core::ffi::c_char {
    match kind as ::core::ffi::c_int {
        0 => return b"all         \0" as *const u8 as *const ::core::ffi::c_char,
        1 => return b"and         \0" as *const u8 as *const ::core::ffi::c_char,
        2 => return b"and_any     \0" as *const u8 as *const ::core::ffi::c_char,
        3 => return b"and_wct     \0" as *const u8 as *const ::core::ffi::c_char,
        4 => return b"triv        \0" as *const u8 as *const ::core::ffi::c_char,
        5 => return b"cache       \0" as *const u8 as *const ::core::ffi::c_char,
        6 => return b"xcache      \0" as *const u8 as *const ::core::ffi::c_char,
        7 => return b"up          \0" as *const u8 as *const ::core::ffi::c_char,
        8 => return b"selfup      \0" as *const u8 as *const ::core::ffi::c_char,
        9 => return b"with        \0" as *const u8 as *const ::core::ffi::c_char,
        10 => return b"with_wct    \0" as *const u8 as *const ::core::ffi::c_char,
        11 => return b"trav        \0" as *const u8 as *const ::core::ffi::c_char,
        12 => return b"andfrom     \0" as *const u8 as *const ::core::ffi::c_char,
        13 => return b"orfrom      \0" as *const u8 as *const ::core::ffi::c_char,
        14 => return b"notfrom     \0" as *const u8 as *const ::core::ffi::c_char,
        15 => return b"ids         \0" as *const u8 as *const ::core::ffi::c_char,
        16 => return b"idsr        \0" as *const u8 as *const ::core::ffi::c_char,
        17 => return b"idsl        \0" as *const u8 as *const ::core::ffi::c_char,
        18 => return b"idsa        \0" as *const u8 as *const ::core::ffi::c_char,
        19 => return b"each        \0" as *const u8 as *const ::core::ffi::c_char,
        20 => return b"reset       \0" as *const u8 as *const ::core::ffi::c_char,
        21 => return b"or          \0" as *const u8 as *const ::core::ffi::c_char,
        22 => return b"option      \0" as *const u8 as *const ::core::ffi::c_char,
        23 => return b"ifvar       \0" as *const u8 as *const ::core::ffi::c_char,
        24 => return b"ifset       \0" as *const u8 as *const ::core::ffi::c_char,
        26 => return b"end         \0" as *const u8 as *const ::core::ffi::c_char,
        25 => return b"not         \0" as *const u8 as *const ::core::ffi::c_char,
        27 => return b"eq          \0" as *const u8 as *const ::core::ffi::c_char,
        28 => return b"neq         \0" as *const u8 as *const ::core::ffi::c_char,
        29 => return b"eq_nm       \0" as *const u8 as *const ::core::ffi::c_char,
        30 => return b"neq_nm      \0" as *const u8 as *const ::core::ffi::c_char,
        31 => return b"eq_m        \0" as *const u8 as *const ::core::ffi::c_char,
        32 => return b"neq_m       \0" as *const u8 as *const ::core::ffi::c_char,
        33 => return b"membereq    \0" as *const u8 as *const ::core::ffi::c_char,
        34 => return b"memberneq   \0" as *const u8 as *const ::core::ffi::c_char,
        35 => return b"toggle      \0" as *const u8 as *const ::core::ffi::c_char,
        36 => return b"togglopt    \0" as *const u8 as *const ::core::ffi::c_char,
        37 => return b"sparse      \0" as *const u8 as *const ::core::ffi::c_char,
        41 => return b"sparse_w    \0" as *const u8 as *const ::core::ffi::c_char,
        38 => return b"sparse_not  \0" as *const u8 as *const ::core::ffi::c_char,
        39 => return b"sparse_sup  \0" as *const u8 as *const ::core::ffi::c_char,
        40 => return b"sparse_up   \0" as *const u8 as *const ::core::ffi::c_char,
        42 => return b"tree        \0" as *const u8 as *const ::core::ffi::c_char,
        43 => return b"tree_wc     \0" as *const u8 as *const ::core::ffi::c_char,
        45 => return b"tree_pre    \0" as *const u8 as *const ::core::ffi::c_char,
        46 => return b"tree_post   \0" as *const u8 as *const ::core::ffi::c_char,
        47 => return b"treeup_pre  \0" as *const u8 as *const ::core::ffi::c_char,
        48 => return b"treesup_pre \0" as *const u8 as *const ::core::ffi::c_char,
        49 => return b"treeup_post \0" as *const u8 as *const ::core::ffi::c_char,
        50 => return b"treesup_post\0" as *const u8 as *const ::core::ffi::c_char,
        51 => return b"treeup_not  \0" as *const u8 as *const ::core::ffi::c_char,
        52 => return b"treesup_not \0" as *const u8 as *const ::core::ffi::c_char,
        44 => return b"tree_w      \0" as *const u8 as *const ::core::ffi::c_char,
        53 => return b"children    \0" as *const u8 as *const ::core::ffi::c_char,
        54 => return b"children_wc \0" as *const u8 as *const ::core::ffi::c_char,
        55 => return b"lookup      \0" as *const u8 as *const ::core::ffi::c_char,
        56 => return b"setvars     \0" as *const u8 as *const ::core::ffi::c_char,
        57 => return b"setthis     \0" as *const u8 as *const ::core::ffi::c_char,
        58 => return b"setfix      \0" as *const u8 as *const ::core::ffi::c_char,
        59 => return b"setids      \0" as *const u8 as *const ::core::ffi::c_char,
        60 => return b"setid       \0" as *const u8 as *const ::core::ffi::c_char,
        61 => return b"contain     \0" as *const u8 as *const ::core::ffi::c_char,
        62 => return b"pair_eq     \0" as *const u8 as *const ::core::ffi::c_char,
        63 => return b"yield       \0" as *const u8 as *const ::core::ffi::c_char,
        64 => return b"nothing     \0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"!invalid    \0" as *const u8 as *const ::core::ffi::c_char,
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_itolbl(mut val: int64_t) -> ecs_query_lbl_t {
    return flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        val < 0 as int64_t,
        val as uint64_t,
        b"illegal conversion from value (val) to type int16_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as ecs_query_lbl_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_itovar(mut val: int64_t) -> ecs_var_id_t {
    return flecs_ito_(
        ::core::mem::size_of::<uint8_t>() as size_t,
        flecs_signed_uint8_t__ != 0,
        val < 0 as int64_t,
        val as uint64_t,
        b"illegal conversion from value (val) to type uint8_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as ecs_var_id_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_term_is_builtin_pred(mut term: *mut ecs_term_t) -> bool {
    if (*term).first.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
        let mut id: ecs_entity_t = ((*term).first.id as ::core::ffi::c_ulonglong
            & !EcsTermRefFlags) as ecs_entity_t;
        if id == EcsPredEq || id == EcsPredMatch || id == EcsPredLookup {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_term_ref_var_name(
    mut ref_0: *mut ecs_term_ref_t,
) -> *const ::core::ffi::c_char {
    if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsVariable == 0 {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == EcsThis as ::core::ffi::c_ulonglong
    {
        return EcsThisName.as_ptr();
    }
    return (*ref_0).name;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_term_ref_is_wildcard(
    mut ref_0: *mut ecs_term_ref_t,
) -> bool {
    if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && ((*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsWildcard as ::core::ffi::c_ulonglong
            || (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                == EcsAny as ::core::ffi::c_ulonglong)
    {
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_term_is_fixed_id(
    mut q: *mut ecs_query_t,
    mut term: *mut ecs_term_t,
) -> bool {
    if (*term).flags_ as ::core::ffi::c_uint & (EcsTermTransitive | EcsTermIdInherited)
        != 0
    {
        return false_0 != 0;
    }
    if (*term).oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int {
        return false_0 != 0;
    }
    if term != (*q).terms
        && (*term.offset(-(1 as ::core::ffi::c_int) as isize)).oper as ::core::ffi::c_int
            == EcsOr as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if ecs_id_is_wildcard((*term).id) {
        return false_0 != 0;
    }
    if (*term).flags_ as ::core::ffi::c_uint & (EcsTermMatchAny | EcsTermMatchAnySrc)
        != 0
    {
        return false_0 != 0;
    }
    if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
        || (*term).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int
    {
        if term == (*q).terms {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_term_is_or(
    mut q: *const ecs_query_t,
    mut term: *const ecs_term_t,
) -> bool {
    let mut first_term: bool = term == (*q).terms as *const ecs_term_t;
    return (*term).oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int
        || !first_term
            && (*term.offset(-(1 as ::core::ffi::c_int) as isize)).oper
                as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_ref_flags(
    mut flags: ecs_flags16_t,
    mut kind: ecs_flags16_t,
) -> ecs_flags16_t {
    return (flags as ::core::ffi::c_int >> kind as ::core::ffi::c_int
        & (EcsQueryIsVar | EcsQueryIsEntity)) as ecs_flags16_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_is_written(
    mut var_id: ecs_var_id_t,
    mut written: uint64_t,
) -> bool {
    if var_id as ::core::ffi::c_int == EcsVarNone as ::core::ffi::c_int {
        return true_0 != 0;
    }
    if !((var_id as ::core::ffi::c_int) < 64 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"var_id < EcsQueryMaxVarCount\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                as *const ::core::ffi::c_char,
            195 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (var_id as ::core::ffi::c_int) < 64 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"var_id < (64)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                195 as ::core::ffi::c_uint,
                b"_Bool flecs_query_is_written(ecs_var_id_t, uint64_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return written as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << var_id as ::core::ffi::c_int
        != 0 as ::core::ffi::c_ulonglong;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_write(
    mut var_id: ecs_var_id_t,
    mut written: *mut uint64_t,
) {
    if !((var_id as ::core::ffi::c_int) < 64 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"var_id < EcsQueryMaxVarCount\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                as *const ::core::ffi::c_char,
            203 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (var_id as ::core::ffi::c_int) < 64 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"var_id < (64)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                203 as ::core::ffi::c_uint,
                b"void flecs_query_write(ecs_var_id_t, uint64_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    *written = (*written as ::core::ffi::c_ulonglong
        | (1 as ::core::ffi::c_ulonglong) << var_id as ::core::ffi::c_int) as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_write_ctx(
    mut var_id: ecs_var_id_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut cond_write: bool,
) {
    let mut is_written: bool = flecs_query_is_written(
        var_id,
        (*ctx).written as uint64_t,
    );
    flecs_query_write(var_id, &raw mut (*ctx).written);
    if !is_written {
        if cond_write {
            flecs_query_write(var_id, &raw mut (*ctx).cond_written);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_ref_is_written(
    mut op: *const ecs_query_op_t,
    mut ref_0: *const ecs_query_ref_t,
    mut kind: ecs_flags16_t,
    mut written: uint64_t,
) -> bool {
    let mut flags: ecs_flags16_t = flecs_query_ref_flags(
        (*op).flags as ecs_flags16_t,
        kind,
    );
    if flags as ::core::ffi::c_int & EcsQueryIsEntity != 0 {
        if flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
        {
            ecs_assert_log_(
                7 as int32_t,
                b"!(flags & EcsQueryIsVar)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                229 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int == 0
            {} else {
                __assert_fail(
                    b"!(flags & (1 << 1))\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    229 as ::core::ffi::c_uint,
                    b"_Bool flecs_ref_is_written(const ecs_query_op_t *, const ecs_query_ref_t *, ecs_flags16_t, uint64_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*ref_0).entity != 0 {
            return true_0 != 0;
        }
    } else if flags as ::core::ffi::c_int & EcsQueryIsVar != 0 {
        return flecs_query_is_written((*ref_0).var, written)
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_get_allocator(
    mut it: *const ecs_iter_t,
) -> *mut ecs_allocator_t {
    let mut world: *mut ecs_world_t = (*it).world;
    if flecs_poly_is_(
        world as *const ::core::ffi::c_void,
        ecs_world_t_magic as int32_t,
    ) {
        return &raw mut (*world).allocator
    } else {
        if !flecs_poly_is_(world as *const ::core::ffi::c_void, 0x65637373 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"flecs_poly_is(world, ecs_stage_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                247 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if flecs_poly_is_(
                world as *const ::core::ffi::c_void,
                0x65637373 as int32_t,
            ) {} else {
                __assert_fail(
                    b"flecs_poly_is_(world, (0x65637373))\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    247 as ::core::ffi::c_uint,
                    b"ecs_allocator_t *flecs_query_get_allocator(const ecs_iter_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        return &raw mut (*(world as *mut ecs_stage_t)).allocator;
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_iter_set_id(
    mut it: *mut ecs_iter_t,
    mut field: int8_t,
    mut id: ecs_id_t,
) -> ecs_id_t {
    if (*it).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_uint != 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"!(it->flags & EcsIterImmutableCacheData)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                as *const ::core::ffi::c_char,
            258 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*it).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_uint == 0 {} else {
            __assert_fail(
                b"!(it->flags & (1u << 21u))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                258 as ::core::ffi::c_uint,
                b"ecs_id_t flecs_query_iter_set_id(ecs_iter_t *, int8_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *(*it).ids.offset(field as isize) = id;
    return id;
}
unsafe extern "C" fn flecs_query_op_ref_str(
    mut query: *const ecs_query_impl_t,
    mut ref_0: *mut ecs_query_ref_t,
    mut flags: ecs_flags16_t,
    mut buf: *mut ecs_strbuf_t,
) -> int32_t {
    let mut color_chars: int32_t = 0 as int32_t;
    if flags as ::core::ffi::c_int & EcsQueryIsVar != 0 {
        if !(((*ref_0).var as int32_t) < (*query).var_count) {
            ecs_assert_log_(
                7 as int32_t,
                b"ref->var < query->var_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                271 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if ((*ref_0).var as int32_t) < (*query).var_count {} else {
                __assert_fail(
                    b"ref->var < query->var_count\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    271 as ::core::ffi::c_uint,
                    b"int32_t flecs_query_op_ref_str(const ecs_query_impl_t *, ecs_query_ref_t *, ecs_flags16_t, ecs_strbuf_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut var: *mut ecs_query_var_t = (*query).vars.offset((*ref_0).var as isize)
            as *mut ecs_query_var_t;
        ecs_strbuf_appendstrn(
            buf,
            b"#[green]$#[reset]\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        if (*var).kind as ::core::ffi::c_int == EcsVarTable as ::core::ffi::c_int {
            ecs_strbuf_appendch(buf, '[' as i32 as ::core::ffi::c_char);
        }
        ecs_strbuf_appendstrn(
            buf,
            b"#[green]\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        if !(*var).name.is_null() {
            ecs_strbuf_appendstr(buf, (*var).name);
        } else if (*var).id != 0 {
            if !(*var).label.is_null() {
                ecs_strbuf_appendstr(buf, (*var).label);
                ecs_strbuf_appendch(buf, '\'' as i32 as ::core::ffi::c_char);
            }
            ecs_strbuf_append(
                buf,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                (*var).id as ::core::ffi::c_int,
            );
        } else {
            ecs_strbuf_appendstrn(
                buf,
                b"this\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        ecs_strbuf_appendstrn(
            buf,
            b"#[reset]\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        if (*var).kind as ::core::ffi::c_int == EcsVarTable as ::core::ffi::c_int {
            ecs_strbuf_appendch(buf, ']' as i32 as ::core::ffi::c_char);
        }
        color_chars = strlen(
            b"#[green]#[reset]#[green]#[reset]\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t as int32_t;
    } else if flags as ::core::ffi::c_int & EcsQueryIsEntity != 0 {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            (*query).pub_0.stage,
            0 as ecs_entity_t,
            (*ref_0).entity,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_strbuf_appendstrn(
            buf,
            b"#[blue]\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendstr(buf, path);
        ecs_strbuf_appendstrn(
            buf,
            b"#[reset]\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
        color_chars = strlen(
            b"#[blue]#[reset]\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ecs_size_t as int32_t;
    }
    return color_chars;
}
unsafe extern "C" fn flecs_query_str_append_bitset(
    mut buf: *mut ecs_strbuf_t,
    mut bitset: ecs_flags64_t,
) {
    ecs_strbuf_list_push(
        buf,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut b: int8_t = 0;
    b = 0 as int8_t;
    while (b as ::core::ffi::c_int) < 64 as ::core::ffi::c_int {
        if bitset as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << b as ::core::ffi::c_int != 0
        {
            ecs_strbuf_list_append(
                buf,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                b as ::core::ffi::c_int,
            );
        }
        b += 1;
    }
    ecs_strbuf_list_pop(buf, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_query_plan_w_profile(
    mut q: *const ecs_query_t,
    mut it: *const ecs_iter_t,
    mut buf: *mut ecs_strbuf_t,
) {
    let mut impl_0: *mut ecs_query_impl_t = q as uintptr_t as *mut ecs_query_impl_t;
    let mut ops: *mut ecs_query_op_t = (*impl_0).ops;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*impl_0).op_count;
    let mut indent: int32_t = 0 as int32_t;
    if count == 0 {
        ecs_strbuf_append(buf, b"\0" as *const u8 as *const ::core::ffi::c_char);
        return;
    }
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut op: *mut ecs_query_op_t = ops.offset(i as isize) as *mut ecs_query_op_t;
        let mut flags: ecs_flags16_t = (*op).flags as ecs_flags16_t;
        let mut src_flags: ecs_flags16_t = flecs_query_ref_flags(
            flags,
            EcsQuerySrc as ecs_flags16_t,
        );
        let mut first_flags: ecs_flags16_t = flecs_query_ref_flags(
            flags,
            EcsQueryFirst as ecs_flags16_t,
        );
        let mut second_flags: ecs_flags16_t = flecs_query_ref_flags(
            flags,
            EcsQuerySecond as ecs_flags16_t,
        );
        if !it.is_null() {
            let mut rit: *const ecs_query_iter_t = &raw const (*it).priv_.iter.query;
            ecs_strbuf_append(
                buf,
                b"#[green]%4d -> #[red]%4d <- #[grey]  |   \0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*rit).profile.offset(i as isize))
                    .count[0 as ::core::ffi::c_int as usize],
                (*(*rit).profile.offset(i as isize))
                    .count[1 as ::core::ffi::c_int as usize],
            );
        }
        ecs_strbuf_append(
            buf,
            b"#[normal]%2d. [#[grey]%2d#[reset], #[green]%2d#[reset]]  \0" as *const u8
                as *const ::core::ffi::c_char,
            i,
            (*op).prev as ::core::ffi::c_int,
            (*op).next as ::core::ffi::c_int,
        );
        let mut hidden_chars: int32_t = 0;
        let mut start: int32_t = ecs_strbuf_written(buf);
        if (*op).kind as ::core::ffi::c_int == EcsQueryEnd as ::core::ffi::c_int {
            indent -= 1;
        }
        ecs_strbuf_append(
            buf,
            b"%*s\0" as *const u8 as *const ::core::ffi::c_char,
            indent,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_strbuf_appendstr(buf, flecs_query_op_str((*op).kind as uint16_t));
        ecs_strbuf_appendstr(buf, b" \0" as *const u8 as *const ::core::ffi::c_char);
        let mut written: int32_t = ecs_strbuf_written(buf);
        let mut j: int32_t = 0 as int32_t;
        while j < 12 as int32_t - (written - start) {
            ecs_strbuf_appendch(buf, ' ' as i32 as ::core::ffi::c_char);
            j += 1;
        }
        hidden_chars = flecs_query_op_ref_str(
            impl_0,
            &raw mut (*op).src,
            src_flags,
            buf,
        );
        if (*op).kind as ::core::ffi::c_int == EcsQueryNot as ::core::ffi::c_int
            || (*op).kind as ::core::ffi::c_int == EcsQueryOr as ::core::ffi::c_int
            || (*op).kind as ::core::ffi::c_int == EcsQueryOptional as ::core::ffi::c_int
            || (*op).kind as ::core::ffi::c_int == EcsQueryIfVar as ::core::ffi::c_int
            || (*op).kind as ::core::ffi::c_int == EcsQueryIfSet as ::core::ffi::c_int
        {
            indent += 1;
        }
        if (*op).kind as ::core::ffi::c_int == EcsQueryTriv as ::core::ffi::c_int {
            flecs_query_str_append_bitset(buf, (*op).src.entity as ecs_flags64_t);
        }
        if (*op).kind as ::core::ffi::c_int == EcsQueryIfSet as ::core::ffi::c_int {
            ecs_strbuf_append(
                buf,
                b"[%d]\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*op).other as ::core::ffi::c_int,
            );
        } else {
            let mut is_toggle: bool = (*op).kind as ::core::ffi::c_int
                == EcsQueryToggle as ::core::ffi::c_int
                || (*op).kind as ::core::ffi::c_int
                    == EcsQueryToggleOption as ::core::ffi::c_int;
            if first_flags == 0 && second_flags == 0 && !is_toggle {
                ecs_strbuf_appendstr(
                    buf,
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                written = ecs_strbuf_written(buf) - hidden_chars;
                let mut j_0: int32_t = 0 as int32_t;
                while j_0 < 30 as int32_t - (written - start) {
                    ecs_strbuf_appendch(buf, ' ' as i32 as ::core::ffi::c_char);
                    j_0 += 1;
                }
                if is_toggle {
                    if (*op).first.entity != 0 {
                        flecs_query_str_append_bitset(
                            buf,
                            (*op).first.entity as ecs_flags64_t,
                        );
                    }
                    if (*op).second.entity != 0 {
                        if (*op).first.entity != 0 {
                            ecs_strbuf_appendstrn(
                                buf,
                                b", !\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) as int32_t,
                            );
                        }
                        flecs_query_str_append_bitset(
                            buf,
                            (*op).second.entity as ecs_flags64_t,
                        );
                    }
                    ecs_strbuf_appendstr(
                        buf,
                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else {
                    ecs_strbuf_appendstr(
                        buf,
                        b"(\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if (*op).kind as ::core::ffi::c_int
                        == EcsQueryMemberEq as ::core::ffi::c_int
                        || (*op).kind as ::core::ffi::c_int
                            == EcsQueryMemberNeq as ::core::ffi::c_int
                    {
                        let mut offset: uint32_t = (*op).first.entity as uint32_t;
                        let mut size: uint32_t = ((*op).first.entity
                            >> 32 as ::core::ffi::c_int) as uint32_t;
                        ecs_strbuf_append(
                            buf,
                            b"#[yellow]elem#[reset]([%d], 0x%x, 0x%x)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*op).field_index as ::core::ffi::c_int,
                            size,
                            offset,
                        );
                    } else {
                        flecs_query_op_ref_str(
                            impl_0,
                            &raw mut (*op).first,
                            first_flags,
                            buf,
                        );
                    }
                    if second_flags != 0 {
                        ecs_strbuf_appendstr(
                            buf,
                            b", \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        flecs_query_op_ref_str(
                            impl_0,
                            &raw mut (*op).second,
                            second_flags,
                            buf,
                        );
                    } else {
                        match (*op).kind as ::core::ffi::c_int {
                            29 | 30 | 31 | 32 => {
                                let mut term_index: int8_t = (*op).term_index;
                                ecs_strbuf_appendstr(
                                    buf,
                                    b", #[yellow]\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                ecs_strbuf_appendstr(
                                    buf,
                                    (*(*q).terms.offset(term_index as isize)).second.name,
                                );
                                ecs_strbuf_appendstr(
                                    buf,
                                    b"\"#[reset]\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                            55 => {
                                let mut src_id: ecs_var_id_t = (*op).src.var;
                                ecs_strbuf_appendstr(
                                    buf,
                                    b", #[yellow]\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                ecs_strbuf_appendstr(
                                    buf,
                                    (*(*impl_0).vars.offset(src_id as isize)).lookup,
                                );
                                ecs_strbuf_appendstr(
                                    buf,
                                    b"\"#[reset]\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                            _ => {}
                        }
                    }
                    ecs_strbuf_appendch(buf, ')' as i32 as ::core::ffi::c_char);
                    ecs_strbuf_appendch(buf, '\n' as i32 as ::core::ffi::c_char);
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_plan_w_profile(
    mut q: *const ecs_query_t,
    mut it: *const ecs_iter_t,
) -> *mut ::core::ffi::c_char {
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                as *const ::core::ffi::c_char,
            472 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                472 as ::core::ffi::c_uint,
                b"char *ecs_query_plan_w_profile(const ecs_query_t *, const ecs_iter_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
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
            b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                as *const ::core::ffi::c_char,
            472 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                472 as ::core::ffi::c_uint,
                b"char *ecs_query_plan_w_profile(const ecs_query_t *, const ecs_iter_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    flecs_query_plan_w_profile(q, it, &raw mut buf);
    let mut str: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut buf);
    flecs_colorize_buf(
        str,
        ecs_os_api.flags_ & EcsOsApiLogWithColors as ecs_flags32_t != 0,
        &raw mut buf,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
    return ecs_strbuf_get(&raw mut buf);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_plan(
    mut q: *const ecs_query_t,
) -> *mut ::core::ffi::c_char {
    return ecs_query_plan_w_profile(q, ::core::ptr::null::<ecs_iter_t>());
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_plans(
    mut q: *const ecs_query_t,
) -> *mut ::core::ffi::c_char {
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                as *const ::core::ffi::c_char,
            495 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                495 as ::core::ffi::c_uint,
                b"char *ecs_query_plans(const ecs_query_t *)\0" as *const u8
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
            b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                as *const ::core::ffi::c_char,
            495 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                495 as ::core::ffi::c_uint,
                b"char *ecs_query_plans(const ecs_query_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    flecs_query_plan_w_profile(q, ::core::ptr::null::<ecs_iter_t>(), &raw mut buf);
    let mut impl_0: *mut ecs_query_impl_t = q as uintptr_t as *mut ecs_query_impl_t;
    if !(*impl_0).cache.is_null() {
        ecs_strbuf_appendstr(
            &raw mut buf,
            b"---\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        flecs_query_plan_w_profile(
            (*(*impl_0).cache).query,
            ::core::ptr::null::<ecs_iter_t>(),
            &raw mut buf,
        );
    }
    let mut str: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut buf);
    flecs_colorize_buf(
        str,
        ecs_os_api.flags_ & EcsOsApiLogWithColors as ecs_flags32_t != 0,
        &raw mut buf,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
    return ecs_strbuf_get(&raw mut buf);
}
unsafe extern "C" fn flecs_query_str_add_id(
    mut world: *const ecs_world_t,
    mut buf: *mut ecs_strbuf_t,
    mut term: *const ecs_term_t,
    mut ref_0: *const ecs_term_ref_t,
    mut is_src: bool,
) {
    let mut is_added: bool = false_0 != 0;
    let mut ref_id: ecs_entity_t = ((*ref_0).id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && !ecs_id_is_wildcard(ref_id as ecs_id_t)
    {
        ecs_strbuf_appendstrn(
            buf,
            b"$\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if ref_id != 0 {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            ref_id,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_strbuf_appendstr(buf, path);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
    } else if !(*ref_0).name.is_null() {
        ecs_strbuf_appendstr(buf, (*ref_0).name);
    } else {
        ecs_strbuf_appendstrn(
            buf,
            b"#0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    is_added = true_0 != 0;
    let mut flags: ecs_flags64_t = ((*ref_0).id as ::core::ffi::c_ulonglong
        & EcsTermRefFlags) as ecs_flags64_t;
    if flags as ::core::ffi::c_ulonglong & EcsTraverseFlags == 0 {
        flags = (flags as ::core::ffi::c_ulonglong | EcsSelf) as ecs_flags64_t;
    }
    if flags as ::core::ffi::c_ulonglong & EcsTraverseFlags != EcsSelf {
        if is_added {
            ecs_strbuf_list_push(
                buf,
                b"|\0" as *const u8 as *const ::core::ffi::c_char,
                b"|\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            ecs_strbuf_list_push(
                buf,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                b"|\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if is_src {
            if flags as ::core::ffi::c_ulonglong & EcsSelf != 0 {
                ecs_strbuf_list_appendstr(
                    buf,
                    b"self\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if flags as ::core::ffi::c_ulonglong & EcsCascade != 0 {
                ecs_strbuf_list_appendstr(
                    buf,
                    b"cascade\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if flags as ::core::ffi::c_ulonglong & EcsUp != 0 {
                ecs_strbuf_list_appendstr(
                    buf,
                    b"up\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if flags as ::core::ffi::c_ulonglong & EcsDesc != 0 {
                ecs_strbuf_list_appendstr(
                    buf,
                    b"desc\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if (*term).trav != 0 {
                let mut rel_path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    (*term).trav,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_strbuf_appendstrn(
                    buf,
                    b" \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
                ecs_strbuf_appendstr(buf, rel_path);
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(rel_path as *mut ::core::ffi::c_void);
            }
        }
        ecs_strbuf_list_pop(buf, b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_term_to_buf(
    mut world: *const ecs_world_t,
    mut term: *const ecs_term_t,
    mut buf: *mut ecs_strbuf_t,
    mut t: int32_t,
) {
    let mut first: *const ecs_term_ref_t = &raw const (*term).first;
    let mut second: *const ecs_term_ref_t = &raw const (*term).second;
    let mut first_id: ecs_entity_t = ((*first).id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    let mut src_set: bool = !ecs_term_match_0(term);
    let mut second_set: bool = ecs_term_ref_is_set(second);
    if first_id == EcsScopeOpen {
        ecs_strbuf_appendstrn(
            buf,
            b"{\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        return;
    } else if first_id == EcsScopeClose {
        ecs_strbuf_appendstrn(
            buf,
            b"}\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        return;
    }
    if ((*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == EcsPredEq as ::core::ffi::c_ulonglong
        || (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsPredMatch as ::core::ffi::c_ulonglong)
        && (*term).first.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
    {
        ecs_strbuf_appendstrn(
            buf,
            b"$\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        if (*term).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsThis as ::core::ffi::c_ulonglong
            && (*term).src.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        {
            ecs_strbuf_appendstrn(
                buf,
                b"this\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        } else if (*term).src.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 {
            if !(*term).src.name.is_null() {
                ecs_strbuf_appendstr(buf, (*term).src.name);
            } else {
                ecs_strbuf_appendstr(
                    buf,
                    b"<<invalid variable name>>\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        if (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsPredEq as ::core::ffi::c_ulonglong
        {
            if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int {
                ecs_strbuf_appendstrn(
                    buf,
                    b" != \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            } else {
                ecs_strbuf_appendstrn(
                    buf,
                    b" == \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
        } else if (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsPredMatch as ::core::ffi::c_ulonglong
        {
            ecs_strbuf_appendstrn(
                buf,
                b" ~= \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        if (*term).second.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
            if (*term).second.id != 0 as ecs_entity_t {
                ecs_get_path_w_sep_buf(
                    world,
                    0 as ecs_entity_t,
                    ((*term).second.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags)
                        as ecs_entity_t,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    buf,
                    false_0 != 0,
                );
            }
        } else if (*term).second.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 {
            ecs_strbuf_appendstrn(
                buf,
                b"$\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
            if !(*term).second.name.is_null() {
                ecs_strbuf_appendstr(buf, (*term).second.name);
            } else if (*term).second.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                == EcsThis as ::core::ffi::c_ulonglong
            {
                ecs_strbuf_appendstrn(
                    buf,
                    b"this\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
        } else if (*term).second.id as ::core::ffi::c_ulonglong & EcsIsName != 0 {
            ecs_strbuf_appendstrn(
                buf,
                b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
            if (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                == EcsPredMatch as ::core::ffi::c_ulonglong
                && (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
            {
                ecs_strbuf_appendstrn(
                    buf,
                    b"!\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            ecs_strbuf_appendstr(buf, (*term).second.name);
            ecs_strbuf_appendstrn(
                buf,
                b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        return;
    }
    if t == 0
        || !((*term.offset(-(1 as ::core::ffi::c_int) as isize)).oper
            as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int)
    {
        if (*term).inout as ::core::ffi::c_int == EcsIn as ::core::ffi::c_int {
            ecs_strbuf_appendstrn(
                buf,
                b"[in] \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        } else if (*term).inout as ::core::ffi::c_int == EcsInOut as ::core::ffi::c_int {
            ecs_strbuf_appendstrn(
                buf,
                b"[inout] \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        } else if (*term).inout as ::core::ffi::c_int == EcsOut as ::core::ffi::c_int {
            ecs_strbuf_appendstrn(
                buf,
                b"[out] \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        } else if (*term).inout as ::core::ffi::c_int
            == EcsInOutNone as ::core::ffi::c_int
            && (*term).oper as ::core::ffi::c_int != EcsNot as ::core::ffi::c_int
        {
            ecs_strbuf_appendstrn(
                buf,
                b"[none] \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
    }
    if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int {
        ecs_strbuf_appendstrn(
            buf,
            b"!\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else if (*term).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int {
        ecs_strbuf_appendstrn(
            buf,
            b"?\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if !src_set {
        flecs_query_str_add_id(world, buf, term, &raw const (*term).first, false_0 != 0);
        if !second_set {
            ecs_strbuf_appendstrn(
                buf,
                b"()\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        } else {
            ecs_strbuf_appendstrn(
                buf,
                b"(#0,\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
            flecs_query_str_add_id(
                world,
                buf,
                term,
                &raw const (*term).second,
                false_0 != 0,
            );
            ecs_strbuf_appendstrn(
                buf,
                b")\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
    } else {
        let mut flags: ecs_id_t = ((*term).id as ::core::ffi::c_ulonglong
            & ECS_ID_FLAGS_MASK) as ecs_id_t;
        if flags != 0 && flags & ECS_PAIR == 0 {
            ecs_strbuf_appendstr(buf, ecs_id_flag_str(flags as uint64_t));
            ecs_strbuf_appendch(buf, '|' as i32 as ::core::ffi::c_char);
        }
        flecs_query_str_add_id(world, buf, term, &raw const (*term).first, false_0 != 0);
        ecs_strbuf_appendstrn(
            buf,
            b"(\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        flecs_query_str_add_id(world, buf, term, &raw const (*term).src, true_0 != 0);
        if second_set {
            ecs_strbuf_appendstrn(
                buf,
                b",\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
            flecs_query_str_add_id(
                world,
                buf,
                term,
                &raw const (*term).second,
                false_0 != 0,
            );
        }
        ecs_strbuf_appendstrn(
            buf,
            b")\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_str(
    mut world: *const ecs_world_t,
    mut term: *const ecs_term_t,
) -> *mut ::core::ffi::c_char {
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    flecs_term_to_buf(world, term, &raw mut buf, 0 as int32_t);
    return ecs_strbuf_get(&raw mut buf);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_str(
    mut q: *const ecs_query_t,
) -> *mut ::core::ffi::c_char {
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                as *const ::core::ffi::c_char,
            723 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/util.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                723 as ::core::ffi::c_uint,
                b"char *ecs_query_str(const ecs_query_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut world: *mut ecs_world_t = (*q).stage;
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut terms: *const ecs_term_t = (*q).terms;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*q).term_count as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut term: *const ecs_term_t = terms.offset(i as isize) as *const ecs_term_t;
        flecs_term_to_buf(world, term, &raw mut buf, i);
        if i != count - 1 as int32_t {
            if (*term).oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int {
                ecs_strbuf_appendstrn(
                    &raw mut buf,
                    b" || \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            } else if (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                != EcsScopeOpen as ::core::ffi::c_ulonglong
            {
                if (*term.offset(1 as ::core::ffi::c_int as isize)).first.id
                    as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                    != EcsScopeClose as ::core::ffi::c_ulonglong
                {
                    ecs_strbuf_appendstrn(
                        &raw mut buf,
                        b", \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            }
        }
        i += 1;
    }
    return ecs_strbuf_get(&raw mut buf);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_apply_iter_flags(
    mut it: *mut ecs_iter_t,
    mut query: *const ecs_query_t,
) {
    if (*query).flags & (1 as ecs_flags32_t) << 16 as ::core::ffi::c_uint != 0 {
        (*it).flags = ((*it).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*it).flags = ((*it).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
    if (*query).data_fields == 0 as ecs_flags32_t {
        (*it).flags = ((*it).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*it).flags = ((*it).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
    if (*query).flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {
        (*it).flags = ((*it).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 10 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*it).flags = ((*it).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 10 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_reclaim(mut query: *mut ecs_query_t) {
    let mut impl_0: *mut ecs_query_impl_t = query as uintptr_t as *mut ecs_query_impl_t;
    let mut cache: *mut ecs_query_cache_t = (*impl_0).cache as *mut ecs_query_cache_t;
    if !cache.is_null() {
        ecs_map_reclaim(&raw mut (*cache).tables);
        ecs_map_reclaim(&raw mut (*cache).groups);
    }
}

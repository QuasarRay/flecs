use ::c2rust_bitfields;
extern "C" {
    pub type ecs_script_runtime_t;
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn ecs_vec_init_if(vec: *mut ecs_vec_t, size: ecs_size_t);
    fn ecs_vec_fini(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    );
    fn ecs_vec_set_min_count_zeromem(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    );
    fn ecs_vec_set_count(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    );
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_vec_last(vec: *const ecs_vec_t, size: ecs_size_t) -> *mut ::core::ffi::c_void;
    static mut ecs_block_allocator_alloc_count: int64_t;
    static mut ecs_block_allocator_free_count: int64_t;
    static mut ecs_stack_allocator_alloc_count: int64_t;
    static mut ecs_stack_allocator_free_count: int64_t;
    static mut ecs_os_api_malloc_count: int64_t;
    static mut ecs_os_api_realloc_count: int64_t;
    static mut ecs_os_api_calloc_count: int64_t;
    static mut ecs_os_api_free_count: int64_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_table(
        cr: *const ecs_component_record_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_record_t;
    static EcsQuery: ecs_entity_t;
    static EcsObserver: ecs_entity_t;
    static EcsSystem: ecs_entity_t;
    static EcsEmpty: ecs_entity_t;
    static FLECS_IDEcsPipelineID_: ecs_entity_t;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_count_id(world: *const ecs_world_t, entity: ecs_id_t) -> int32_t;
    fn ecs_query_iter(
        world: *const ecs_world_t,
        query: *const ecs_query_t,
    ) -> ecs_iter_t;
    fn ecs_query_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_query_count(query: *const ecs_query_t) -> ecs_query_count_t;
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
    static mut ecs_http_request_received_count: int64_t;
    static mut ecs_http_request_invalid_count: int64_t;
    static mut ecs_http_request_handled_ok_count: int64_t;
    static mut ecs_http_request_handled_error_count: int64_t;
    static mut ecs_http_request_not_handled_count: int64_t;
    static mut ecs_http_request_preflight_count: int64_t;
    static mut ecs_http_send_ok_count: int64_t;
    static mut ecs_http_send_error_count: int64_t;
    static mut ecs_http_busy_count: int64_t;
    fn flecs_entity_index_count(index: *const ecs_entity_index_t) -> int32_t;
    fn flecs_entity_index_not_alive_count(index: *const ecs_entity_index_t) -> int32_t;
    fn flecs_poly_get_(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        tag: ecs_entity_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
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
pub type flecs_poly_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_count_t {
    pub results: int32_t,
    pub entities: int32_t,
    pub tables: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_system_t {
    pub hdr: ecs_header_t,
    pub run: ecs_run_action_t,
    pub action: ecs_iter_action_t,
    pub query: *mut ecs_query_t,
    pub group_id: uint64_t,
    pub group_id_set: bool,
    pub tick_source: ecs_entity_t,
    pub multi_threaded: bool,
    pub immediate: bool,
    pub name: *const ::core::ffi::c_char,
    pub ctx: *mut ::core::ffi::c_void,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx_free: ecs_ctx_free_t,
    pub time_spent: ::core::ffi::c_float,
    pub time_passed: ::core::ffi::c_float,
    pub last_frame: int64_t,
    pub dtor: flecs_poly_dtor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_gauge_t {
    pub avg: [::core::ffi::c_float; 60],
    pub min: [::core::ffi::c_float; 60],
    pub max: [::core::ffi::c_float; 60],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_counter_t {
    pub rate: ecs_gauge_t,
    pub value: [::core::ffi::c_double; 60],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union ecs_metric_t {
    pub gauge: ecs_gauge_t,
    pub counter: ecs_counter_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_world_stats_t {
    pub first_: int64_t,
    pub entities: C2RustUnnamed_14,
    pub components: C2RustUnnamed_13,
    pub tables: C2RustUnnamed_12,
    pub queries: C2RustUnnamed_11,
    pub commands: C2RustUnnamed_10,
    pub frame: C2RustUnnamed_9,
    pub performance: C2RustUnnamed_8,
    pub memory: C2RustUnnamed_7,
    pub http: C2RustUnnamed_6,
    pub last_: int64_t,
    pub t: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_6 {
    pub request_received_count: ecs_metric_t,
    pub request_invalid_count: ecs_metric_t,
    pub request_handled_ok_count: ecs_metric_t,
    pub request_handled_error_count: ecs_metric_t,
    pub request_not_handled_count: ecs_metric_t,
    pub request_preflight_count: ecs_metric_t,
    pub send_ok_count: ecs_metric_t,
    pub send_error_count: ecs_metric_t,
    pub busy_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub alloc_count: ecs_metric_t,
    pub realloc_count: ecs_metric_t,
    pub free_count: ecs_metric_t,
    pub outstanding_alloc_count: ecs_metric_t,
    pub block_alloc_count: ecs_metric_t,
    pub block_free_count: ecs_metric_t,
    pub block_outstanding_alloc_count: ecs_metric_t,
    pub stack_alloc_count: ecs_metric_t,
    pub stack_free_count: ecs_metric_t,
    pub stack_outstanding_alloc_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
    pub world_time_raw: ecs_metric_t,
    pub world_time: ecs_metric_t,
    pub frame_time: ecs_metric_t,
    pub system_time: ecs_metric_t,
    pub emit_time: ecs_metric_t,
    pub merge_time: ecs_metric_t,
    pub rematch_time: ecs_metric_t,
    pub fps: ecs_metric_t,
    pub delta_time: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub frame_count: ecs_metric_t,
    pub merge_count: ecs_metric_t,
    pub rematch_count: ecs_metric_t,
    pub pipeline_build_count: ecs_metric_t,
    pub systems_ran: ecs_metric_t,
    pub observers_ran: ecs_metric_t,
    pub event_emit_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub add_count: ecs_metric_t,
    pub remove_count: ecs_metric_t,
    pub delete_count: ecs_metric_t,
    pub clear_count: ecs_metric_t,
    pub set_count: ecs_metric_t,
    pub ensure_count: ecs_metric_t,
    pub modified_count: ecs_metric_t,
    pub other_count: ecs_metric_t,
    pub discard_count: ecs_metric_t,
    pub batched_entity_count: ecs_metric_t,
    pub batched_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
    pub query_count: ecs_metric_t,
    pub observer_count: ecs_metric_t,
    pub system_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_12 {
    pub count: ecs_metric_t,
    pub empty_count: ecs_metric_t,
    pub create_count: ecs_metric_t,
    pub delete_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_13 {
    pub tag_count: ecs_metric_t,
    pub component_count: ecs_metric_t,
    pub pair_count: ecs_metric_t,
    pub type_count: ecs_metric_t,
    pub create_count: ecs_metric_t,
    pub delete_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub count: ecs_metric_t,
    pub not_alive_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_stats_t {
    pub first_: int64_t,
    pub result_count: ecs_metric_t,
    pub matched_table_count: ecs_metric_t,
    pub matched_entity_count: ecs_metric_t,
    pub last_: int64_t,
    pub t: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_system_stats_t {
    pub first_: int64_t,
    pub time_spent: ecs_metric_t,
    pub last_: int64_t,
    pub task: bool,
    pub query: ecs_query_stats_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_sync_stats_t {
    pub first_: int64_t,
    pub time_spent: ecs_metric_t,
    pub commands_enqueued: ecs_metric_t,
    pub last_: int64_t,
    pub system_count: int32_t,
    pub multi_threaded: bool,
    pub immediate: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_pipeline_stats_t {
    pub canary_: int8_t,
    pub systems: ecs_vec_t,
    pub sync_points: ecs_vec_t,
    pub t: int32_t,
    pub system_count: int32_t,
    pub active_system_count: int32_t,
    pub rebuild_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPipeline {
    pub state: *mut ecs_pipeline_state_t,
}
pub const EcsQueryMatchThis: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_uint;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_STAT_WINDOW: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn t_next(mut t: int32_t) -> int32_t {
    return (t + 1 as int32_t) % ECS_STAT_WINDOW as int32_t;
}
unsafe extern "C" fn t_prev(mut t: int32_t) -> int32_t {
    return (t - 1 as int32_t + ECS_STAT_WINDOW as int32_t) % ECS_STAT_WINDOW as int32_t;
}
unsafe extern "C" fn flecs_gauge_record(
    mut m: *mut ecs_metric_t,
    mut t: int32_t,
    mut value: ::core::ffi::c_float,
) {
    (*m).gauge.avg[t as usize] = value;
    (*m).gauge.min[t as usize] = value;
    (*m).gauge.max[t as usize] = value;
}
unsafe extern "C" fn flecs_counter_record(
    mut m: *mut ecs_metric_t,
    mut t: int32_t,
    mut value: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut tp: int32_t = t_prev(t);
    let mut prev: ::core::ffi::c_double = (*m).counter.value[tp as usize];
    (*m).counter.value[t as usize] = value;
    let mut gauge_value: ::core::ffi::c_double = value - prev;
    if gauge_value < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        gauge_value = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
    }
    flecs_gauge_record(m, t, gauge_value as ::core::ffi::c_float);
    return gauge_value;
}
unsafe extern "C" fn flecs_metric_print(
    mut name: *const ::core::ffi::c_char,
    mut value: ::core::ffi::c_float,
) {
    let mut len: ecs_size_t = strlen(name) as ecs_size_t;
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        70 as int32_t,
        b"%s: %*s %.2f\0" as *const u8 as *const ::core::ffi::c_char,
        name,
        32 as ecs_size_t - len,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        value as ::core::ffi::c_double,
    );
}
unsafe extern "C" fn flecs_gauge_print(
    mut name: *const ::core::ffi::c_char,
    mut t: int32_t,
    mut m: *const ecs_metric_t,
) {
    flecs_metric_print(name, (*m).gauge.avg[t as usize]);
}
unsafe extern "C" fn flecs_counter_print(
    mut name: *const ::core::ffi::c_char,
    mut t: int32_t,
    mut m: *const ecs_metric_t,
) {
    flecs_metric_print(name, (*m).counter.rate.avg[t as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_metric_reduce(
    mut dst: *mut ecs_metric_t,
    mut src: *const ecs_metric_t,
    mut t_dst: int32_t,
    mut t_src: int32_t,
) {
    if dst.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"dst != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            95 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !dst.is_null() {} else {
            __assert_fail(
                b"dst != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                95 as ::core::ffi::c_uint,
                b"void ecs_metric_reduce(ecs_metric_t *, const ecs_metric_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if src.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"src != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            96 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !src.is_null() {} else {
            __assert_fail(
                b"src != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                96 as ::core::ffi::c_uint,
                b"void ecs_metric_reduce(ecs_metric_t *, const ecs_metric_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut min_set: bool = false_0 != 0;
    (*dst).gauge.avg[t_dst as usize] = 0 as ::core::ffi::c_int as ::core::ffi::c_float;
    (*dst).gauge.min[t_dst as usize] = 0 as ::core::ffi::c_int as ::core::ffi::c_float;
    (*dst).gauge.max[t_dst as usize] = 0 as ::core::ffi::c_int as ::core::ffi::c_float;
    let mut fwindow: ::core::ffi::c_float = ECS_STAT_WINDOW as ::core::ffi::c_float;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < ECS_STAT_WINDOW as int32_t {
        let mut t: int32_t = (t_src + i) % ECS_STAT_WINDOW as int32_t;
        (*dst).gauge.avg[t_dst as usize] += (*src).gauge.avg[t as usize] / fwindow;
        if !min_set || (*src).gauge.min[t as usize] < (*dst).gauge.min[t_dst as usize] {
            (*dst).gauge.min[t_dst as usize] = (*src).gauge.min[t as usize];
            min_set = true_0 != 0;
        }
        if (*src).gauge.max[t as usize] > (*dst).gauge.max[t_dst as usize] {
            (*dst).gauge.max[t_dst as usize] = (*src).gauge.max[t as usize];
        }
        i += 1;
    }
    (*dst).counter.value[t_dst as usize] = (*src).counter.value[t_src as usize];
}
#[no_mangle]
pub unsafe extern "C" fn ecs_metric_reduce_last(
    mut m: *mut ecs_metric_t,
    mut prev: int32_t,
    mut count: int32_t,
) {
    if m.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"m != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            131 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !m.is_null() {} else {
            __assert_fail(
                b"m != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                131 as ::core::ffi::c_uint,
                b"void ecs_metric_reduce_last(ecs_metric_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut t: int32_t = t_next(prev);
    if (*m).gauge.min[t as usize] < (*m).gauge.min[prev as usize] {
        (*m).gauge.min[prev as usize] = (*m).gauge.min[t as usize];
    }
    if (*m).gauge.max[t as usize] > (*m).gauge.max[prev as usize] {
        (*m).gauge.max[prev as usize] = (*m).gauge.max[t as usize];
    }
    let mut fcount: ::core::ffi::c_float = (count + 1 as int32_t)
        as ::core::ffi::c_float;
    let mut cur: ::core::ffi::c_float = (*m).gauge.avg[prev as usize];
    let mut next: ::core::ffi::c_float = (*m).gauge.avg[t as usize];
    cur *= (fcount - 1 as ::core::ffi::c_int as ::core::ffi::c_float) / fcount;
    next *= 1 as ::core::ffi::c_int as ::core::ffi::c_float / fcount;
    (*m).gauge.avg[prev as usize] = cur + next;
    (*m).counter.value[prev as usize] = (*m).counter.value[t as usize];
}
#[no_mangle]
pub unsafe extern "C" fn ecs_metric_copy(
    mut m: *mut ecs_metric_t,
    mut dst: int32_t,
    mut src: int32_t,
) {
    if m.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"m != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            161 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !m.is_null() {} else {
            __assert_fail(
                b"m != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                161 as ::core::ffi::c_uint,
                b"void ecs_metric_copy(ecs_metric_t *, int32_t, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(dst != src) {
        ecs_assert_log_(
            2 as int32_t,
            b"dst != src\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            162 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if dst != src {} else {
            __assert_fail(
                b"dst != src\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                162 as ::core::ffi::c_uint,
                b"void ecs_metric_copy(ecs_metric_t *, int32_t, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*m).gauge.avg[dst as usize] = (*m).gauge.avg[src as usize];
    (*m).gauge.min[dst as usize] = (*m).gauge.min[src as usize];
    (*m).gauge.max[dst as usize] = (*m).gauge.max[src as usize];
    (*m).counter.value[dst as usize] = (*m).counter.value[src as usize];
}
unsafe extern "C" fn flecs_stats_reduce(
    mut dst_cur: *mut ecs_metric_t,
    mut dst_last: *mut ecs_metric_t,
    mut src_cur: *mut ecs_metric_t,
    mut t_dst: int32_t,
    mut t_src: int32_t,
) {
    while dst_cur <= dst_last {
        ecs_metric_reduce(dst_cur, src_cur, t_dst, t_src);
        dst_cur = dst_cur.offset(1);
        src_cur = src_cur.offset(1);
    }
}
unsafe extern "C" fn flecs_stats_reduce_last(
    mut dst_cur: *mut ecs_metric_t,
    mut dst_last: *mut ecs_metric_t,
    mut src_cur: *mut ecs_metric_t,
    mut t_dst: int32_t,
    mut t_src: int32_t,
    mut count: int32_t,
) {
    let mut t_dst_next: int32_t = t_next(t_dst);
    while dst_cur <= dst_last {
        ecs_metric_reduce_last(dst_cur, t_dst, count);
        (*dst_cur).gauge.avg[t_dst_next as usize] = (*src_cur).gauge.avg[t_src as usize];
        (*dst_cur).gauge.min[t_dst_next as usize] = (*src_cur).gauge.min[t_src as usize];
        (*dst_cur).gauge.max[t_dst_next as usize] = (*src_cur).gauge.max[t_src as usize];
        (*dst_cur).counter.value[t_dst_next as usize] = (*src_cur)
            .counter
            .value[t_src as usize];
        dst_cur = dst_cur.offset(1);
        src_cur = src_cur.offset(1);
    }
}
unsafe extern "C" fn flecs_stats_repeat_last(
    mut cur: *mut ecs_metric_t,
    mut last: *mut ecs_metric_t,
    mut t: int32_t,
) {
    let mut prev: int32_t = t_prev(t);
    while cur <= last {
        ecs_metric_copy(cur, t, prev);
        cur = cur.offset(1);
    }
}
unsafe extern "C" fn flecs_stats_copy_last(
    mut dst_cur: *mut ecs_metric_t,
    mut dst_last: *mut ecs_metric_t,
    mut src_cur: *mut ecs_metric_t,
    mut t_dst: int32_t,
    mut t_src: int32_t,
) {
    while dst_cur <= dst_last {
        (*dst_cur).gauge.avg[t_dst as usize] = (*src_cur).gauge.avg[t_src as usize];
        (*dst_cur).gauge.min[t_dst as usize] = (*src_cur).gauge.min[t_src as usize];
        (*dst_cur).gauge.max[t_dst as usize] = (*src_cur).gauge.max[t_src as usize];
        (*dst_cur).counter.value[t_dst as usize] = (*src_cur)
            .counter
            .value[t_src as usize];
        dst_cur = dst_cur.offset(1);
        src_cur = src_cur.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_world_stats_get(
    mut world: *const ecs_world_t,
    mut s: *mut ecs_world_stats_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            236 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                236 as ::core::ffi::c_uint,
                b"void ecs_world_stats_get(const ecs_world_t *, ecs_world_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if s.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"s != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            237 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !s.is_null() {} else {
            __assert_fail(
                b"s != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                237 as ::core::ffi::c_uint,
                b"void ecs_world_stats_get(const ecs_world_t *, ecs_world_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    (*s).t = t_next((*s).t);
    let mut t: int32_t = (*s).t;
    let mut delta_frame_count: ::core::ffi::c_double = flecs_counter_record(
        &raw mut (*s).frame.frame_count,
        t,
        (*world).info.frame_count_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).frame.merge_count,
        t,
        (*world).info.merge_count_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).frame.rematch_count,
        t,
        (*world).info.rematch_count_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).frame.pipeline_build_count,
        t,
        (*world).info.pipeline_build_count_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).frame.systems_ran,
        t,
        (*world).info.systems_ran_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).frame.observers_ran,
        t,
        (*world).info.observers_ran_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).frame.event_emit_count,
        t,
        (*world).event_id as ::core::ffi::c_double,
    );
    let mut delta_world_time: ::core::ffi::c_double = flecs_counter_record(
        &raw mut (*s).performance.world_time_raw,
        t,
        (*world).info.world_time_total_raw,
    );
    flecs_counter_record(
        &raw mut (*s).performance.world_time,
        t,
        (*world).info.world_time_total,
    );
    flecs_counter_record(
        &raw mut (*s).performance.frame_time,
        t,
        (*world).info.frame_time_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).performance.system_time,
        t,
        (*world).info.system_time_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).performance.emit_time,
        t,
        (*world).info.emit_time_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).performance.merge_time,
        t,
        (*world).info.merge_time_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).performance.rematch_time,
        t,
        (*world).info.rematch_time_total as ::core::ffi::c_double,
    );
    flecs_gauge_record(
        &raw mut (*s).performance.delta_time,
        t,
        delta_world_time as ::core::ffi::c_float,
    );
    let mut fresh0: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
    if !(memcmp(
        &raw mut delta_world_time as *const ::core::ffi::c_void,
        &raw mut fresh0 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>(),
    ) == 0 as ::core::ffi::c_int)
        && {
            let mut fresh1: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
            !(memcmp(
                &raw mut delta_frame_count as *const ::core::ffi::c_void,
                &raw mut fresh1 as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>(),
            ) == 0 as ::core::ffi::c_int)
        }
    {
        flecs_gauge_record(
            &raw mut (*s).performance.fps,
            t,
            (1 as ::core::ffi::c_int as ::core::ffi::c_double
                / (delta_world_time / delta_frame_count)) as ::core::ffi::c_float,
        );
    } else {
        flecs_gauge_record(
            &raw mut (*s).performance.fps,
            t,
            0 as ::core::ffi::c_int as ::core::ffi::c_float,
        );
    }
    flecs_gauge_record(
        &raw mut (*s).entities.count,
        t,
        flecs_entity_index_count(&raw const (*world).store.entity_index)
            as ::core::ffi::c_float,
    );
    flecs_gauge_record(
        &raw mut (*s).entities.not_alive_count,
        t,
        flecs_entity_index_not_alive_count(&raw const (*world).store.entity_index)
            as ::core::ffi::c_float,
    );
    flecs_gauge_record(
        &raw mut (*s).components.tag_count,
        t,
        (*world).info.tag_id_count as ::core::ffi::c_float,
    );
    flecs_gauge_record(
        &raw mut (*s).components.component_count,
        t,
        (*world).info.component_id_count as ::core::ffi::c_float,
    );
    flecs_gauge_record(
        &raw mut (*s).components.pair_count,
        t,
        (*world).info.pair_id_count as ::core::ffi::c_float,
    );
    flecs_gauge_record(
        &raw mut (*s).components.type_count,
        t,
        (if !(&raw const (*world).type_info).is_null() {
            (*world).type_info.count() as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_float,
    );
    flecs_counter_record(
        &raw mut (*s).components.create_count,
        t,
        (*world).info.id_create_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).components.delete_count,
        t,
        (*world).info.id_delete_total as ::core::ffi::c_double,
    );
    flecs_gauge_record(
        &raw mut (*s).queries.query_count,
        t,
        ecs_count_id(world, EcsQuery as ecs_id_t) as ::core::ffi::c_float,
    );
    flecs_gauge_record(
        &raw mut (*s).queries.observer_count,
        t,
        ecs_count_id(world, EcsObserver as ecs_id_t) as ::core::ffi::c_float,
    );
    if ecs_is_alive(world, EcsSystem) {
        flecs_gauge_record(
            &raw mut (*s).queries.system_count,
            t,
            ecs_count_id(world, EcsSystem as ecs_id_t) as ::core::ffi::c_float,
        );
    }
    flecs_counter_record(
        &raw mut (*s).tables.create_count,
        t,
        (*world).info.table_create_total as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).tables.delete_count,
        t,
        (*world).info.table_delete_total as ::core::ffi::c_double,
    );
    flecs_gauge_record(
        &raw mut (*s).tables.count,
        t,
        (*world).info.table_count as ::core::ffi::c_float,
    );
    flecs_counter_record(
        &raw mut (*s).commands.add_count,
        t,
        (*world).info.cmd.add_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.remove_count,
        t,
        (*world).info.cmd.remove_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.delete_count,
        t,
        (*world).info.cmd.delete_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.clear_count,
        t,
        (*world).info.cmd.clear_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.set_count,
        t,
        (*world).info.cmd.set_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.ensure_count,
        t,
        (*world).info.cmd.ensure_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.modified_count,
        t,
        (*world).info.cmd.modified_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.other_count,
        t,
        (*world).info.cmd.other_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.discard_count,
        t,
        (*world).info.cmd.discard_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.batched_entity_count,
        t,
        (*world).info.cmd.batched_entity_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).commands.batched_count,
        t,
        (*world).info.cmd.batched_command_count as ::core::ffi::c_double,
    );
    let mut outstanding_allocs: int64_t = ecs_os_api_malloc_count
        + ecs_os_api_calloc_count - ecs_os_api_free_count;
    flecs_counter_record(
        &raw mut (*s).memory.alloc_count,
        t,
        (ecs_os_api_malloc_count + ecs_os_api_calloc_count) as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).memory.realloc_count,
        t,
        ecs_os_api_realloc_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).memory.free_count,
        t,
        ecs_os_api_free_count as ::core::ffi::c_double,
    );
    flecs_gauge_record(
        &raw mut (*s).memory.outstanding_alloc_count,
        t,
        outstanding_allocs as ::core::ffi::c_float,
    );
    outstanding_allocs = ecs_block_allocator_alloc_count
        - ecs_block_allocator_free_count;
    flecs_counter_record(
        &raw mut (*s).memory.block_alloc_count,
        t,
        ecs_block_allocator_alloc_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).memory.block_free_count,
        t,
        ecs_block_allocator_free_count as ::core::ffi::c_double,
    );
    flecs_gauge_record(
        &raw mut (*s).memory.block_outstanding_alloc_count,
        t,
        outstanding_allocs as ::core::ffi::c_float,
    );
    outstanding_allocs = ecs_stack_allocator_alloc_count
        - ecs_stack_allocator_free_count;
    flecs_counter_record(
        &raw mut (*s).memory.stack_alloc_count,
        t,
        ecs_stack_allocator_alloc_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).memory.stack_free_count,
        t,
        ecs_stack_allocator_free_count as ::core::ffi::c_double,
    );
    flecs_gauge_record(
        &raw mut (*s).memory.stack_outstanding_alloc_count,
        t,
        outstanding_allocs as ::core::ffi::c_float,
    );
    flecs_counter_record(
        &raw mut (*s).http.request_received_count,
        t,
        ecs_http_request_received_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).http.request_invalid_count,
        t,
        ecs_http_request_invalid_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).http.request_handled_ok_count,
        t,
        ecs_http_request_handled_ok_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).http.request_handled_error_count,
        t,
        ecs_http_request_handled_error_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).http.request_not_handled_count,
        t,
        ecs_http_request_not_handled_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).http.request_preflight_count,
        t,
        ecs_http_request_preflight_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).http.send_ok_count,
        t,
        ecs_http_send_ok_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).http.send_error_count,
        t,
        ecs_http_send_error_count as ::core::ffi::c_double,
    );
    flecs_counter_record(
        &raw mut (*s).http.busy_count,
        t,
        ecs_http_busy_count as ::core::ffi::c_double,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_world_stats_reduce(
    mut dst: *mut ecs_world_stats_t,
    mut src: *const ecs_world_stats_t,
) {
    (*dst).t = t_next((*dst).t);
    flecs_stats_reduce(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).t,
        (*src).t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_world_stats_reduce_last(
    mut dst: *mut ecs_world_stats_t,
    mut src: *const ecs_world_stats_t,
    mut count: int32_t,
) {
    (*dst).t = t_prev((*dst).t);
    flecs_stats_reduce_last(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).t,
        (*src).t,
        count,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_world_stats_repeat_last(mut stats: *mut ecs_world_stats_t) {
    (*stats).t = t_next((*stats).t);
    flecs_stats_repeat_last(
        (&raw mut (*stats).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*stats).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*stats).t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_world_stats_copy_last(
    mut dst: *mut ecs_world_stats_t,
    mut src: *const ecs_world_stats_t,
) {
    flecs_stats_copy_last(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).t,
        t_next((*src).t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_stats_get(
    mut world: *const ecs_world_t,
    mut query: *const ecs_query_t,
    mut s: *mut ecs_query_stats_t,
) {
    if query.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            369 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !query.is_null() {} else {
            __assert_fail(
                b"query != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                369 as ::core::ffi::c_uint,
                b"void ecs_query_stats_get(const ecs_world_t *, const ecs_query_t *, ecs_query_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if s.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"s != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            370 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !s.is_null() {} else {
            __assert_fail(
                b"s != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                370 as ::core::ffi::c_uint,
                b"void ecs_query_stats_get(const ecs_world_t *, const ecs_query_t *, ecs_query_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*s).t = t_next((*s).t);
    let mut t: int32_t = (*s).t;
    let mut counts: ecs_query_count_t = ecs_query_count(query);
    flecs_gauge_record(
        &raw mut (*s).result_count,
        t,
        counts.results as ::core::ffi::c_float,
    );
    flecs_gauge_record(
        &raw mut (*s).matched_table_count,
        t,
        counts.tables as ::core::ffi::c_float,
    );
    flecs_gauge_record(
        &raw mut (*s).matched_entity_count,
        t,
        counts.entities as ::core::ffi::c_float,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_cache_stats_reduce(
    mut dst: *mut ecs_query_stats_t,
    mut src: *const ecs_query_stats_t,
) {
    (*dst).t = t_next((*dst).t);
    flecs_stats_reduce(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).t,
        (*src).t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_cache_stats_reduce_last(
    mut dst: *mut ecs_query_stats_t,
    mut src: *const ecs_query_stats_t,
    mut count: int32_t,
) {
    (*dst).t = t_prev((*dst).t);
    flecs_stats_reduce_last(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).t,
        (*src).t,
        count,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_cache_stats_repeat_last(
    mut stats: *mut ecs_query_stats_t,
) {
    (*stats).t = t_next((*stats).t);
    flecs_stats_repeat_last(
        (&raw mut (*stats).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*stats).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*stats).t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_cache_stats_copy_last(
    mut dst: *mut ecs_query_stats_t,
    mut src: *const ecs_query_stats_t,
) {
    flecs_stats_copy_last(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).t,
        t_next((*src).t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_system_stats_get(
    mut world: *const ecs_world_t,
    mut system: ecs_entity_t,
    mut s: *mut ecs_system_stats_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            422 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                422 as ::core::ffi::c_uint,
                b"_Bool ecs_system_stats_get(const ecs_world_t *, ecs_entity_t, ecs_system_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if s.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"s != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            423 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !s.is_null() {} else {
            __assert_fail(
                b"s != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                423 as ::core::ffi::c_uint,
                b"_Bool ecs_system_stats_get(const ecs_world_t *, ecs_entity_t, ecs_system_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(system != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"system != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            424 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if system != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"system != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                424 as ::core::ffi::c_uint,
                b"_Bool ecs_system_stats_get(const ecs_world_t *, ecs_entity_t, ecs_system_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut ptr: *const ecs_system_t = flecs_poly_get_(world, system, EcsSystem)
        as *mut ecs_system_t;
    if ptr.is_null() {
        return false_0 != 0;
    }
    ecs_query_stats_get(world, (*ptr).query, &raw mut (*s).query);
    let mut t: int32_t = (*s).query.t;
    flecs_counter_record(
        &raw mut (*s).time_spent,
        t,
        (*ptr).time_spent as ::core::ffi::c_double,
    );
    (*s).task = (*(*ptr).query).flags & EcsQueryMatchThis as ecs_flags32_t == 0;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_system_stats_reduce(
    mut dst: *mut ecs_system_stats_t,
    mut src: *const ecs_system_stats_t,
) {
    ecs_query_cache_stats_reduce(&raw mut (*dst).query, &raw const (*src).query);
    (*dst).task = (*src).task;
    flecs_stats_reduce(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).query.t,
        (*src).query.t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_system_stats_reduce_last(
    mut dst: *mut ecs_system_stats_t,
    mut src: *const ecs_system_stats_t,
    mut count: int32_t,
) {
    ecs_query_cache_stats_reduce_last(
        &raw mut (*dst).query,
        &raw const (*src).query,
        count,
    );
    (*dst).task = (*src).task;
    flecs_stats_reduce_last(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).query.t,
        (*src).query.t,
        count,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_system_stats_repeat_last(
    mut stats: *mut ecs_system_stats_t,
) {
    ecs_query_cache_stats_repeat_last(&raw mut (*stats).query);
    flecs_stats_repeat_last(
        (&raw mut (*stats).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*stats).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*stats).query.t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_system_stats_copy_last(
    mut dst: *mut ecs_system_stats_t,
    mut src: *const ecs_system_stats_t,
) {
    ecs_query_cache_stats_copy_last(&raw mut (*dst).query, &raw const (*src).query);
    (*dst).task = (*src).task;
    flecs_stats_copy_last(
        (&raw mut (*dst).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw mut (*dst).last_ as uintptr_t)
            .wrapping_add(
                -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (&raw const (*src).first_ as uintptr_t)
            .wrapping_add(::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_metric_t,
        (*dst).query.t,
        t_next((*src).query.t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_pipeline_stats_get(
    mut stage: *mut ecs_world_t,
    mut pipeline: ecs_entity_t,
    mut s: *mut ecs_pipeline_stats_t,
) -> bool {
    if stage.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"stage != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            493 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !stage.is_null() {} else {
            __assert_fail(
                b"stage != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                493 as ::core::ffi::c_uint,
                b"_Bool ecs_pipeline_stats_get(ecs_world_t *, ecs_entity_t, ecs_pipeline_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if s.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"s != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            494 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !s.is_null() {} else {
            __assert_fail(
                b"s != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                494 as ::core::ffi::c_uint,
                b"_Bool ecs_pipeline_stats_get(ecs_world_t *, ecs_entity_t, ecs_pipeline_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(pipeline != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"pipeline != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            495 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if pipeline != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"pipeline != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                495 as ::core::ffi::c_uint,
                b"_Bool ecs_pipeline_stats_get(ecs_world_t *, ecs_entity_t, ecs_pipeline_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut world: *const ecs_world_t = ecs_get_world(
        stage as *const ::core::ffi::c_void,
    );
    let mut pqc: *const EcsPipeline = ecs_get_id(
        world,
        pipeline,
        FLECS_IDEcsPipelineID_ as ecs_id_t,
    ) as *const EcsPipeline;
    if pqc.is_null() {
        return false_0 != 0;
    }
    let mut pq: *mut ecs_pipeline_state_t = (*pqc).state;
    if pq.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pq != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            504 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !pq.is_null() {} else {
            __assert_fail(
                b"pq != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                504 as ::core::ffi::c_uint,
                b"_Bool ecs_pipeline_stats_get(ecs_world_t *, ecs_entity_t, ecs_pipeline_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut sys_count: int32_t = 0 as int32_t;
    let mut active_sys_count: int32_t = 0 as int32_t;
    let mut cr_empty: *mut ecs_component_record_t = flecs_components_get(
        world,
        EcsEmpty as ecs_id_t,
    );
    let mut it: ecs_iter_t = ecs_query_iter(stage, (*pq).query);
    while ecs_query_next(&raw mut it) {
        if !cr_empty.is_null()
            && !flecs_component_get_table(cr_empty, it.table).is_null()
        {
            continue;
        }
        active_sys_count += it.count;
    }
    it = ecs_query_iter(stage, (*pq).query);
    while ecs_query_next(&raw mut it) {
        sys_count += it.count;
    }
    let mut ops: *mut ecs_vec_t = &raw mut (*pq).ops;
    let mut op: *mut ecs_pipeline_op_t = ecs_vec_first(ops) as *mut ecs_pipeline_op_t;
    let mut op_last: *mut ecs_pipeline_op_t = ecs_vec_last(
        ops,
        ::core::mem::size_of::<ecs_pipeline_op_t>() as ecs_size_t,
    ) as *mut ecs_pipeline_op_t;
    let mut pip_count: int32_t = active_sys_count + ecs_vec_count(ops);
    if sys_count == 0 {
        return false_0 != 0;
    }
    if !op.is_null() {
        let mut systems: *mut ecs_entity_t = ::core::ptr::null_mut::<ecs_entity_t>();
        if pip_count != 0 {
            ecs_vec_init_if(
                &raw mut (*s).systems,
                ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
            );
            ecs_vec_set_count(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*s).systems,
                ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                pip_count,
            );
            systems = ecs_vec_first(&raw mut (*s).systems) as *mut ecs_entity_t;
            it = ecs_query_iter(stage, (*pq).query);
            let mut i: int32_t = 0;
            let mut i_system: int32_t = 0 as int32_t;
            let mut ran_since_merge: int32_t = 0 as int32_t;
            while ecs_query_next(&raw mut it) {
                if !cr_empty.is_null()
                    && !flecs_component_get_table(cr_empty, it.table).is_null()
                {
                    continue;
                }
                i = 0 as ::core::ffi::c_int as int32_t;
                while i < it.count {
                    let fresh2 = i_system;
                    i_system = i_system + 1;
                    *systems.offset(fresh2 as isize) = *it.entities.offset(i as isize);
                    ran_since_merge += 1;
                    if op != op_last && ran_since_merge == (*op).count {
                        ran_since_merge = 0 as ::core::ffi::c_int as int32_t;
                        op = op.offset(1);
                        let fresh3 = i_system;
                        i_system = i_system + 1;
                        *systems.offset(fresh3 as isize) = 0 as ecs_entity_t;
                    }
                    i += 1;
                }
            }
            let fresh4 = i_system;
            i_system = i_system + 1;
            *systems.offset(fresh4 as isize) = 0 as ecs_entity_t;
            if !(pip_count == i_system) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"pip_count == i_system\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    567 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if pip_count == i_system {} else {
                    __assert_fail(
                        b"pip_count == i_system\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        567 as ::core::ffi::c_uint,
                        b"_Bool ecs_pipeline_stats_get(ecs_world_t *, ecs_entity_t, ecs_pipeline_stats_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        } else {
            ecs_vec_fini(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*s).systems,
                ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
            );
        }
        let mut i_0: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(ops);
        if count != 0 {
            ecs_vec_init_if(
                &raw mut (*s).sync_points,
                ::core::mem::size_of::<ecs_sync_stats_t>() as ecs_size_t,
            );
            ecs_vec_set_min_count_zeromem(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*s).sync_points,
                ::core::mem::size_of::<ecs_sync_stats_t>() as ecs_size_t,
                count,
            );
            op = ecs_vec_first(ops) as *mut ecs_pipeline_op_t;
            i_0 = 0 as ::core::ffi::c_int as int32_t;
            while i_0 < count {
                let mut cur: *mut ecs_pipeline_op_t = op.offset(i_0 as isize)
                    as *mut ecs_pipeline_op_t;
                let mut el: *mut ecs_sync_stats_t = ecs_vec_get(
                    &raw mut (*s).sync_points,
                    ::core::mem::size_of::<ecs_sync_stats_t>() as ecs_size_t,
                    i_0,
                ) as *mut ecs_sync_stats_t;
                flecs_counter_record(
                    &raw mut (*el).time_spent,
                    (*s).t,
                    (*cur).time_spent,
                );
                flecs_counter_record(
                    &raw mut (*el).commands_enqueued,
                    (*s).t,
                    (*cur).commands_enqueued as ::core::ffi::c_double,
                );
                (*el).system_count = (*cur).count;
                (*el).multi_threaded = (*cur).multi_threaded;
                (*el).immediate = (*cur).immediate;
                i_0 += 1;
            }
        }
    }
    (*s).t = t_next((*s).t);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_pipeline_stats_fini(mut stats: *mut ecs_pipeline_stats_t) {
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*stats).systems,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*stats).sync_points,
        ::core::mem::size_of::<ecs_sync_stats_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_pipeline_stats_reduce(
    mut dst: *mut ecs_pipeline_stats_t,
    mut src: *const ecs_pipeline_stats_t,
) {
    let mut system_count: int32_t = ecs_vec_count(&raw const (*src).systems);
    ecs_vec_init_if(
        &raw mut (*dst).systems,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    ecs_vec_set_count(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*dst).systems,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        system_count,
    );
    let mut dst_systems: *mut ecs_entity_t = ecs_vec_first(&raw mut (*dst).systems)
        as *mut ecs_entity_t;
    let mut src_systems: *mut ecs_entity_t = ecs_vec_first(&raw const (*src).systems)
        as *mut ecs_entity_t;
    memcpy(
        dst_systems as *mut ::core::ffi::c_void,
        src_systems as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t)
            .wrapping_mul(system_count as size_t),
    );
    let mut i: int32_t = 0;
    let mut sync_count: int32_t = ecs_vec_count(&raw const (*src).sync_points);
    ecs_vec_init_if(
        &raw mut (*dst).sync_points,
        ::core::mem::size_of::<ecs_sync_stats_t>() as ecs_size_t,
    );
    ecs_vec_set_min_count_zeromem(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*dst).sync_points,
        ::core::mem::size_of::<ecs_sync_stats_t>() as ecs_size_t,
        sync_count,
    );
    let mut dst_syncs: *mut ecs_sync_stats_t = ecs_vec_first(&raw mut (*dst).sync_points)
        as *mut ecs_sync_stats_t;
    let mut src_syncs: *mut ecs_sync_stats_t = ecs_vec_first(
        &raw const (*src).sync_points,
    ) as *mut ecs_sync_stats_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < sync_count {
        let mut dst_el: *mut ecs_sync_stats_t = dst_syncs.offset(i as isize)
            as *mut ecs_sync_stats_t;
        let mut src_el: *mut ecs_sync_stats_t = src_syncs.offset(i as isize)
            as *mut ecs_sync_stats_t;
        flecs_stats_reduce(
            (&raw mut (*dst_el).first_ as uintptr_t)
                .wrapping_add(
                    ::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (&raw mut (*dst_el).last_ as uintptr_t)
                .wrapping_add(
                    -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (&raw mut (*src_el).first_ as uintptr_t)
                .wrapping_add(
                    ::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (*dst).t,
            (*src).t,
        );
        (*dst_el).system_count = (*src_el).system_count;
        (*dst_el).multi_threaded = (*src_el).multi_threaded;
        (*dst_el).immediate = (*src_el).immediate;
        i += 1;
    }
    (*dst).t = t_next((*dst).t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_pipeline_stats_reduce_last(
    mut dst: *mut ecs_pipeline_stats_t,
    mut src: *const ecs_pipeline_stats_t,
    mut count: int32_t,
) {
    let mut i: int32_t = 0;
    let mut sync_count: int32_t = ecs_vec_count(&raw const (*src).sync_points);
    let mut dst_syncs: *mut ecs_sync_stats_t = ecs_vec_first(&raw mut (*dst).sync_points)
        as *mut ecs_sync_stats_t;
    let mut src_syncs: *mut ecs_sync_stats_t = ecs_vec_first(
        &raw const (*src).sync_points,
    ) as *mut ecs_sync_stats_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < sync_count {
        let mut dst_el: *mut ecs_sync_stats_t = dst_syncs.offset(i as isize)
            as *mut ecs_sync_stats_t;
        let mut src_el: *mut ecs_sync_stats_t = src_syncs.offset(i as isize)
            as *mut ecs_sync_stats_t;
        flecs_stats_reduce_last(
            (&raw mut (*dst_el).first_ as uintptr_t)
                .wrapping_add(
                    ::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (&raw mut (*dst_el).last_ as uintptr_t)
                .wrapping_add(
                    -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (&raw mut (*src_el).first_ as uintptr_t)
                .wrapping_add(
                    ::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (*dst).t,
            (*src).t,
            count,
        );
        (*dst_el).system_count = (*src_el).system_count;
        (*dst_el).multi_threaded = (*src_el).multi_threaded;
        (*dst_el).immediate = (*src_el).immediate;
        i += 1;
    }
    (*dst).t = t_prev((*dst).t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_pipeline_stats_repeat_last(
    mut stats: *mut ecs_pipeline_stats_t,
) {
    let mut i: int32_t = 0;
    let mut sync_count: int32_t = ecs_vec_count(&raw mut (*stats).sync_points);
    let mut syncs: *mut ecs_sync_stats_t = ecs_vec_first(&raw mut (*stats).sync_points)
        as *mut ecs_sync_stats_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < sync_count {
        let mut el: *mut ecs_sync_stats_t = syncs.offset(i as isize)
            as *mut ecs_sync_stats_t;
        flecs_stats_repeat_last(
            (&raw mut (*el).first_ as uintptr_t)
                .wrapping_add(
                    ::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (&raw mut (*el).last_ as uintptr_t)
                .wrapping_add(
                    -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (*stats).t,
        );
        i += 1;
    }
    (*stats).t = t_next((*stats).t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_pipeline_stats_copy_last(
    mut dst: *mut ecs_pipeline_stats_t,
    mut src: *const ecs_pipeline_stats_t,
) {
    let mut i: int32_t = 0;
    let mut sync_count: int32_t = ecs_vec_count(&raw const (*src).sync_points);
    ecs_vec_init_if(
        &raw mut (*dst).sync_points,
        ::core::mem::size_of::<ecs_sync_stats_t>() as ecs_size_t,
    );
    ecs_vec_set_min_count_zeromem(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*dst).sync_points,
        ::core::mem::size_of::<ecs_sync_stats_t>() as ecs_size_t,
        sync_count,
    );
    let mut dst_syncs: *mut ecs_sync_stats_t = ecs_vec_first(&raw mut (*dst).sync_points)
        as *mut ecs_sync_stats_t;
    let mut src_syncs: *mut ecs_sync_stats_t = ecs_vec_first(
        &raw const (*src).sync_points,
    ) as *mut ecs_sync_stats_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < sync_count {
        let mut dst_el: *mut ecs_sync_stats_t = dst_syncs.offset(i as isize)
            as *mut ecs_sync_stats_t;
        let mut src_el: *mut ecs_sync_stats_t = src_syncs.offset(i as isize)
            as *mut ecs_sync_stats_t;
        flecs_stats_copy_last(
            (&raw mut (*dst_el).first_ as uintptr_t)
                .wrapping_add(
                    ::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (&raw mut (*dst_el).last_ as uintptr_t)
                .wrapping_add(
                    -(::core::mem::size_of::<ecs_metric_t>() as ecs_size_t) as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (&raw mut (*src_el).first_ as uintptr_t)
                .wrapping_add(
                    ::core::mem::size_of::<int64_t>() as ecs_size_t as uintptr_t,
                ) as *mut ::core::ffi::c_void as *mut ecs_metric_t,
            (*dst).t,
            t_next((*src).t),
        );
        (*dst_el).system_count = (*src_el).system_count;
        (*dst_el).multi_threaded = (*src_el).multi_threaded;
        (*dst_el).immediate = (*src_el).immediate;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_world_stats_log(
    mut world: *const ecs_world_t,
    mut s: *const ecs_world_stats_t,
) {
    let mut t: int32_t = (*s).t;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            704 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                704 as ::core::ffi::c_uint,
                b"void ecs_world_stats_log(const ecs_world_t *, const ecs_world_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if s.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"s != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                as *const ::core::ffi::c_char,
            705 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !s.is_null() {} else {
            __assert_fail(
                b"s != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                705 as ::core::ffi::c_uint,
                b"void ecs_world_stats_log(const ecs_world_t *, const ecs_world_stats_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_counter_print(
        b"Frame\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).frame.frame_count,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        710 as int32_t,
        b"-------------------------------------\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    flecs_counter_print(
        b"pipeline rebuilds\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).frame.pipeline_build_count,
    );
    flecs_counter_print(
        b"systems ran\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).frame.systems_ran,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        713 as int32_t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_metric_print(
        b"target FPS\0" as *const u8 as *const ::core::ffi::c_char,
        (*world).info.target_fps,
    );
    flecs_metric_print(
        b"time scale\0" as *const u8 as *const ::core::ffi::c_char,
        (*world).info.time_scale,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        716 as int32_t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_gauge_print(
        b"actual FPS\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).performance.fps,
    );
    flecs_counter_print(
        b"frame time\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).performance.frame_time,
    );
    flecs_counter_print(
        b"system time\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).performance.system_time,
    );
    flecs_counter_print(
        b"merge time\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).performance.merge_time,
    );
    flecs_counter_print(
        b"simulation time elapsed\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).performance.world_time,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        722 as int32_t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_gauge_print(
        b"tag id count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).components.tag_count,
    );
    flecs_gauge_print(
        b"component id count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).components.component_count,
    );
    flecs_gauge_print(
        b"pair id count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).components.pair_count,
    );
    flecs_gauge_print(
        b"type count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).components.type_count,
    );
    flecs_counter_print(
        b"id create count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).components.create_count,
    );
    flecs_counter_print(
        b"id delete count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).components.delete_count,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        729 as int32_t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_gauge_print(
        b"alive entity count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).entities.count,
    );
    flecs_gauge_print(
        b"not alive entity count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).entities.not_alive_count,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        732 as int32_t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_gauge_print(
        b"query count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).queries.query_count,
    );
    flecs_gauge_print(
        b"observer count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).queries.observer_count,
    );
    flecs_gauge_print(
        b"system count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).queries.system_count,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        736 as int32_t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_gauge_print(
        b"table count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).tables.count,
    );
    flecs_gauge_print(
        b"empty table count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).tables.empty_count,
    );
    flecs_counter_print(
        b"table create count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).tables.create_count,
    );
    flecs_counter_print(
        b"table delete count\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).tables.delete_count,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        741 as int32_t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_counter_print(
        b"add commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.add_count,
    );
    flecs_counter_print(
        b"remove commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.remove_count,
    );
    flecs_counter_print(
        b"delete commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.delete_count,
    );
    flecs_counter_print(
        b"clear commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.clear_count,
    );
    flecs_counter_print(
        b"set commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.set_count,
    );
    flecs_counter_print(
        b"ensure commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.ensure_count,
    );
    flecs_counter_print(
        b"modified commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.modified_count,
    );
    flecs_counter_print(
        b"other commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.other_count,
    );
    flecs_counter_print(
        b"discarded commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.discard_count,
    );
    flecs_counter_print(
        b"batched entities\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.batched_entity_count,
    );
    flecs_counter_print(
        b"batched commands\0" as *const u8 as *const ::core::ffi::c_char,
        t,
        &raw const (*s).commands.batched_count,
    );
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/stats/stats.c\0" as *const u8
            as *const ::core::ffi::c_char,
        753 as int32_t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
}

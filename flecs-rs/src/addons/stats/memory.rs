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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_size(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_get_dense(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn flecs_sparse_ids(sparse: *const ecs_sparse_t) -> *const uint64_t;
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_time_measure(start: *mut ecs_time_t) -> ::core::ffi::c_double;
    fn flecs_hashmap_iter(map: *mut ecs_hashmap_t) -> flecs_hashmap_iter_t;
    fn flecs_hashmap_next_(
        it: *mut flecs_hashmap_iter_t,
        key_size: ecs_size_t,
        key_out: *mut ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    static ECS_PAIR: ecs_id_t;
    static FLECS_IDEcsIdentifierID_: ecs_entity_t;
    static FLECS_IDEcsPolyID_: ecs_entity_t;
    static FLECS_IDEcsTreeSpawnerID_: ecs_entity_t;
    static EcsQuery: ecs_entity_t;
    static EcsObserver: ecs_entity_t;
    static EcsSystem: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsName: ecs_entity_t;
    static EcsSymbol: ecs_entity_t;
    static EcsAlias: ecs_entity_t;
    static FLECS_IDEcsPipelineID_: ecs_entity_t;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_count_id(world: *const ecs_world_t, entity: ecs_id_t) -> int32_t;
    fn ecs_component_init(
        world: *mut ecs_world_t,
        desc: *const ecs_component_desc_t,
    ) -> ecs_entity_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_each_id(world: *const ecs_world_t, component: ecs_id_t) -> ecs_iter_t;
    fn ecs_each_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_field_at_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
        row: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_table_size(table: *const ecs_table_t) -> int32_t;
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
    static FLECS_IDEcsRestID_: ecs_entity_t;
    static mut FLECS_IDEcsWorldStatsID_: ecs_entity_t;
    static mut FLECS_IDEcsSystemStatsID_: ecs_entity_t;
    static mut FLECS_IDEcsPipelineStatsID_: ecs_entity_t;
    static mut EcsPeriod1s: ecs_entity_t;
    static mut EcsPeriod1m: ecs_entity_t;
    static mut EcsPeriod1h: ecs_entity_t;
    static mut EcsPeriod1d: ecs_entity_t;
    static mut EcsPeriod1w: ecs_entity_t;
    static mut EcsBytes: ecs_entity_t;
    static FLECS_IDEcsDocDescriptionID_: ecs_entity_t;
    static EcsDocUuid: ecs_entity_t;
    static EcsDocBrief: ecs_entity_t;
    static EcsDocDetail: ecs_entity_t;
    static EcsDocLink: ecs_entity_t;
    static EcsDocColor: ecs_entity_t;
    static FLECS_IDEcsTypeSerializerID_: ecs_entity_t;
    static FLECS_IDEcsConstantsID_: ecs_entity_t;
    static FLECS_IDEcsStructID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_f64_tID_: ecs_entity_t;
    fn ecs_struct_init(
        world: *mut ecs_world_t,
        desc: *const ecs_struct_desc_t,
    ) -> ecs_entity_t;
    fn ecs_opaque_init(
        world: *mut ecs_world_t,
        desc: *const ecs_opaque_desc_t,
    ) -> ecs_entity_t;
    fn flecs_name_index_is_init(hm: *const ecs_hashmap_t) -> bool;
    static flecs_table_empty_component_map: [int16_t; 0];
    static mut flecs_this_array: ecs_query_var_t;
    fn flecs_query_cache_is_trivial(cache: *const ecs_query_cache_t) -> bool;
    fn flecs_query_cache_elem_size(cache: *const ecs_query_cache_t) -> ecs_size_t;
    fn flecs_query_cache_borrows_columns(cache: *const ecs_query_cache_t) -> bool;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_sparse_page_t {
    pub sparse: *mut int32_t,
    pub data: *mut ::core::ffi::c_void,
}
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
pub type ecs_fini_action_t = Option<
    unsafe extern "C" fn(*mut ecs_world_t, *mut ::core::ffi::c_void) -> (),
>;
pub type flecs_poly_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_hm_bucket_t {
    pub next: *mut ecs_hm_bucket_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_hashmap_iter_t {
    pub it: ecs_map_iter_t,
    pub bucket: *mut ecs_hm_bucket_t,
    pub map: *const ecs_hashmap_t,
}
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
pub struct EcsIdentifier {
    pub value: *mut ::core::ffi::c_char,
    pub length: ecs_size_t,
    pub hash: uint64_t,
    pub index_hash: uint64_t,
    pub index: *mut ecs_hashmap_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPoly {
    pub poly: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_tree_spawner_child_t {
    pub child_name: *const ::core::ffi::c_char,
    pub table: *mut ecs_table_t,
    pub child: uint32_t,
    pub parent_index: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_tree_spawner_t {
    pub children: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsTreeSpawner {
    pub data: [ecs_tree_spawner_t; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_server_t {
    pub should_run: bool,
    pub running: bool,
    pub sock: ecs_http_socket_t,
    pub lock: ecs_os_mutex_t,
    pub thread: ecs_os_thread_t,
    pub callback: ecs_http_reply_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub cache_timeout: ::core::ffi::c_double,
    pub cache_purge_timeout: ::core::ffi::c_double,
    pub connections: ecs_sparse_t,
    pub initialized: bool,
    pub port: uint16_t,
    pub ipaddr: *const ::core::ffi::c_char,
    pub dequeue_timeout: ::core::ffi::c_double,
    pub stats_timeout: ::core::ffi::c_double,
    pub request_time: ::core::ffi::c_double,
    pub request_time_total: ::core::ffi::c_double,
    pub requests_processed: int32_t,
    pub requests_processed_total: int32_t,
    pub dequeue_count: int32_t,
    pub send_queue: ecs_http_send_queue_t,
    pub request_cache: ecs_hashmap_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_send_queue_t {
    pub requests: [ecs_http_send_request_t; 256],
    pub head: int32_t,
    pub tail: int32_t,
    pub thread: ecs_os_thread_t,
    pub wait_ms: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_send_request_t {
    pub sock: ecs_http_socket_t,
    pub headers: *mut ::core::ffi::c_char,
    pub header_length: int32_t,
    pub content: *mut ::core::ffi::c_char,
    pub content_length: int32_t,
}
pub type ecs_http_socket_t = ::core::ffi::c_int;
pub type ecs_http_reply_action_t = Option<
    unsafe extern "C" fn(
        *const ecs_http_request_t,
        *mut ecs_http_reply_t,
        *mut ::core::ffi::c_void,
    ) -> bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_reply_t {
    pub code: ::core::ffi::c_int,
    pub body: ecs_strbuf_t,
    pub status: *const ::core::ffi::c_char,
    pub content_type: *const ::core::ffi::c_char,
    pub headers: ecs_strbuf_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_t {
    pub id: uint64_t,
    pub method: ecs_http_method_t,
    pub path: *mut ::core::ffi::c_char,
    pub body: *mut ::core::ffi::c_char,
    pub headers: [ecs_http_key_value_t; 32],
    pub params: [ecs_http_key_value_t; 32],
    pub header_count: int32_t,
    pub param_count: int32_t,
    pub conn: *mut ecs_http_connection_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_connection_t {
    pub id: uint64_t,
    pub server: *mut ecs_http_server_t,
    pub host: [::core::ffi::c_char; 128],
    pub port: [::core::ffi::c_char; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_key_value_t {
    pub key: *const ::core::ffi::c_char,
    pub value: *const ::core::ffi::c_char,
}
pub type ecs_http_method_t = ::core::ffi::c_uint;
pub const EcsHttpMethodUnsupported: ecs_http_method_t = 5;
pub const EcsHttpOptions: ecs_http_method_t = 4;
pub const EcsHttpDelete: ecs_http_method_t = 3;
pub const EcsHttpPut: ecs_http_method_t = 2;
pub const EcsHttpPost: ecs_http_method_t = 1;
pub const EcsHttpGet: ecs_http_method_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_rest_ctx_t {
    pub world: *mut ecs_world_t,
    pub srv: *mut ecs_http_server_t,
    pub rc: int32_t,
    pub cmd_captures: ecs_map_t,
    pub last_time: ::core::ffi::c_double,
    pub readonly: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsRest {
    pub port: uint16_t,
    pub ipaddr: *mut ::core::ffi::c_char,
    pub impl_0: *mut ecs_rest_ctx_t,
    pub readonly: bool,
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
pub struct EcsStatsHeader {
    pub elapsed: ::core::ffi::c_float,
    pub reduce_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsSystemStats {
    pub hdr: EcsStatsHeader,
    pub stats: ecs_map_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPipelineStats {
    pub hdr: EcsStatsHeader,
    pub stats: ecs_map_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_entities_memory_t {
    pub alive_count: int32_t,
    pub not_alive_count: int32_t,
    pub bytes_entity_index: ecs_size_t,
    pub bytes_names: ecs_size_t,
    pub bytes_doc_strings: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_component_memory_t {
    pub instances: int32_t,
    pub bytes_table_components: ecs_size_t,
    pub bytes_table_components_unused: ecs_size_t,
    pub bytes_toggle_bitsets: ecs_size_t,
    pub bytes_sparse_components: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_component_index_memory_t {
    pub count: int32_t,
    pub bytes_component_record: ecs_size_t,
    pub bytes_table_cache: ecs_size_t,
    pub bytes_name_index: ecs_size_t,
    pub bytes_ordered_children: ecs_size_t,
    pub bytes_reachable_cache: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_memory_t {
    pub count: int32_t,
    pub cached_count: int32_t,
    pub bytes_query: ecs_size_t,
    pub bytes_cache: ecs_size_t,
    pub bytes_group_by: ecs_size_t,
    pub bytes_order_by: ecs_size_t,
    pub bytes_plan: ecs_size_t,
    pub bytes_terms: ecs_size_t,
    pub bytes_misc: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_memory_t {
    pub count: int32_t,
    pub empty_count: int32_t,
    pub column_count: int32_t,
    pub bytes_table: ecs_size_t,
    pub bytes_type: ecs_size_t,
    pub bytes_entities: ecs_size_t,
    pub bytes_overrides: ecs_size_t,
    pub bytes_column_map: ecs_size_t,
    pub bytes_component_map: ecs_size_t,
    pub bytes_dirty_state: ecs_size_t,
    pub bytes_edges: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_histogram_t {
    pub entity_counts: [int32_t; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_misc_memory_t {
    pub bytes_world: ecs_size_t,
    pub bytes_observers: ecs_size_t,
    pub bytes_systems: ecs_size_t,
    pub bytes_pipelines: ecs_size_t,
    pub bytes_table_lookup: ecs_size_t,
    pub bytes_component_record_lookup: ecs_size_t,
    pub bytes_locked_components: ecs_size_t,
    pub bytes_type_info: ecs_size_t,
    pub bytes_commands: ecs_size_t,
    pub bytes_component_ids: ecs_size_t,
    pub bytes_reflection: ecs_size_t,
    pub bytes_tree_spawner: ecs_size_t,
    pub bytes_prefab_child_indices: ecs_size_t,
    pub bytes_stats: ecs_size_t,
    pub bytes_rest: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_allocator_memory_t {
    pub bytes_component_record: ecs_size_t,
    pub bytes_pair_record: ecs_size_t,
    pub bytes_sparse_chunk: ecs_size_t,
    pub bytes_allocator: ecs_size_t,
    pub bytes_stack_allocator: ecs_size_t,
    pub bytes_cmd_entry_chunk: ecs_size_t,
    pub bytes_query_impl: ecs_size_t,
    pub bytes_query_cache: ecs_size_t,
    pub bytes_misc: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsWorldMemory {
    pub entities: ecs_entities_memory_t,
    pub components: ecs_component_memory_t,
    pub component_index: ecs_component_index_memory_t,
    pub queries: ecs_query_memory_t,
    pub tables: ecs_table_memory_t,
    pub table_histogram: ecs_table_histogram_t,
    pub misc: ecs_misc_memory_t,
    pub allocators: ecs_allocator_memory_t,
    pub collection_time: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsDocDescription {
    pub value: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_entity_index_page_t {
    pub records: [ecs_record_t; 1024],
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
pub struct ecs_query_cache_table_t {
    pub group: *mut ecs_query_cache_group_t,
    pub index: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_graph_incoming_t {
    pub from: *mut ecs_table_t,
    pub id: ecs_id_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_t {
    pub kind: ecs_cmd_kind_t,
    pub next_for_entity: int32_t,
    pub id: ecs_id_t,
    pub entry: *mut ecs_cmd_entry_t,
    pub entity: ecs_entity_t,
    pub is: C2RustUnnamed_15,
    pub system: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub _1: ecs_cmd_1_t,
    pub _n: ecs_cmd_n_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_n_t {
    pub entities: *mut ecs_entity_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_1_t {
    pub value: *mut ::core::ffi::c_void,
    pub size: ecs_size_t,
    pub clone_value: bool,
    pub force_delete: bool,
}
pub type ecs_cmd_kind_t = ::core::ffi::c_uint;
pub const EcsCmdSkip: ecs_cmd_kind_t = 19;
pub const EcsCmdEvent: ecs_cmd_kind_t = 18;
pub const EcsCmdDisable: ecs_cmd_kind_t = 17;
pub const EcsCmdEnable: ecs_cmd_kind_t = 16;
pub const EcsCmdOnDeleteAction: ecs_cmd_kind_t = 15;
pub const EcsCmdClear: ecs_cmd_kind_t = 14;
pub const EcsCmdDelete: ecs_cmd_kind_t = 13;
pub const EcsCmdPath: ecs_cmd_kind_t = 12;
pub const EcsCmdAddModified: ecs_cmd_kind_t = 11;
pub const EcsCmdModifiedNoHook: ecs_cmd_kind_t = 10;
pub const EcsCmdModified: ecs_cmd_kind_t = 9;
pub const EcsCmdEnsureDontFragment: ecs_cmd_kind_t = 8;
pub const EcsCmdEnsure: ecs_cmd_kind_t = 7;
pub const EcsCmdEmplace: ecs_cmd_kind_t = 6;
pub const EcsCmdSetDontFragment: ecs_cmd_kind_t = 5;
pub const EcsCmdSet: ecs_cmd_kind_t = 4;
pub const EcsCmdRemove: ecs_cmd_kind_t = 3;
pub const EcsCmdAdd: ecs_cmd_kind_t = 2;
pub const EcsCmdBulkNew: ecs_cmd_kind_t = 1;
pub const EcsCmdClone: ecs_cmd_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_entry_t {
    pub content: *mut ::core::ffi::c_char,
    pub content_length: int32_t,
    pub code: ::core::ffi::c_int,
    pub time: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_key_t {
    pub array: *const ::core::ffi::c_char,
    pub count: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_connection_impl_t {
    pub pub_0: ecs_http_connection_t,
    pub sock: ecs_http_socket_t,
    pub request: ecs_http_request_impl_t,
    pub dequeue_timeout: ::core::ffi::c_double,
    pub dequeue_retries: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_impl_t {
    pub pub_0: ecs_http_request_t,
    pub res: *mut ::core::ffi::c_char,
    pub req_len: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub members: *mut ecs_hashmap_t,
    pub constants: *mut ecs_map_t,
    pub opaque: ecs_meta_serialize_t,
}
pub type ecs_meta_serialize_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_serializer_t {
    pub value: Option<
        unsafe extern "C" fn(
            *const ecs_serializer_t,
            ecs_entity_t,
            *const ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub member: Option<
        unsafe extern "C" fn(
            *const ecs_serializer_t,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub world: *const ecs_world_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_meta_op_t {
    pub kind: ecs_meta_op_kind_t,
    pub underlying_kind: ecs_meta_op_kind_t,
    pub offset: ecs_size_t,
    pub name: *const ::core::ffi::c_char,
    pub elem_size: ecs_size_t,
    pub op_count: int16_t,
    pub member_index: int16_t,
    pub type_0: ecs_entity_t,
    pub type_info: *const ecs_type_info_t,
    pub is: C2RustUnnamed_16,
}
pub type ecs_meta_op_kind_t = ::core::ffi::c_uint;
pub const EcsMetaTypeOpKindLast: ecs_meta_op_kind_t = 32;
pub const EcsOpId: ecs_meta_op_kind_t = 32;
pub const EcsOpEntity: ecs_meta_op_kind_t = 31;
pub const EcsOpString: ecs_meta_op_kind_t = 30;
pub const EcsOpIPtr: ecs_meta_op_kind_t = 29;
pub const EcsOpUPtr: ecs_meta_op_kind_t = 28;
pub const EcsOpF64: ecs_meta_op_kind_t = 27;
pub const EcsOpF32: ecs_meta_op_kind_t = 26;
pub const EcsOpI64: ecs_meta_op_kind_t = 25;
pub const EcsOpI32: ecs_meta_op_kind_t = 24;
pub const EcsOpI16: ecs_meta_op_kind_t = 23;
pub const EcsOpI8: ecs_meta_op_kind_t = 22;
pub const EcsOpU64: ecs_meta_op_kind_t = 21;
pub const EcsOpU32: ecs_meta_op_kind_t = 20;
pub const EcsOpU16: ecs_meta_op_kind_t = 19;
pub const EcsOpU8: ecs_meta_op_kind_t = 18;
pub const EcsOpByte: ecs_meta_op_kind_t = 17;
pub const EcsOpChar: ecs_meta_op_kind_t = 16;
pub const EcsOpBool: ecs_meta_op_kind_t = 15;
pub const EcsOpPrimitive: ecs_meta_op_kind_t = 14;
pub const EcsOpBitmask: ecs_meta_op_kind_t = 13;
pub const EcsOpEnum: ecs_meta_op_kind_t = 12;
pub const EcsOpOpaqueValue: ecs_meta_op_kind_t = 11;
pub const EcsOpScope: ecs_meta_op_kind_t = 10;
pub const EcsOpForward: ecs_meta_op_kind_t = 9;
pub const EcsOpOpaqueVector: ecs_meta_op_kind_t = 8;
pub const EcsOpOpaqueArray: ecs_meta_op_kind_t = 7;
pub const EcsOpOpaqueStruct: ecs_meta_op_kind_t = 6;
pub const EcsOpPop: ecs_meta_op_kind_t = 5;
pub const EcsOpPushValue: ecs_meta_op_kind_t = 4;
pub const EcsOpPushMap: ecs_meta_op_kind_t = 3;
pub const EcsOpPushVector: ecs_meta_op_kind_t = 2;
pub const EcsOpPushArray: ecs_meta_op_kind_t = 1;
pub const EcsOpPushStruct: ecs_meta_op_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsTypeSerializer {
    pub kind: ecs_type_kind_t,
    pub ops: ecs_vec_t,
}
pub type ecs_type_kind_t = ::core::ffi::c_uint;
pub const EcsTypeKindLast: ecs_type_kind_t = 8;
pub const EcsValueType: ecs_type_kind_t = 8;
pub const EcsMapType: ecs_type_kind_t = 7;
pub const EcsOpaqueType: ecs_type_kind_t = 6;
pub const EcsVectorType: ecs_type_kind_t = 5;
pub const EcsArrayType: ecs_type_kind_t = 4;
pub const EcsStructType: ecs_type_kind_t = 3;
pub const EcsEnumType: ecs_type_kind_t = 2;
pub const EcsBitmaskType: ecs_type_kind_t = 1;
pub const EcsPrimitiveType: ecs_type_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_enum_constant_t {
    pub name: *const ::core::ffi::c_char,
    pub value: int64_t,
    pub value_unsigned: uint64_t,
    pub constant: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsConstants {
    pub constants: *mut ecs_map_t,
    pub ordered_constants: ecs_vec_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_member_value_range_t {
    pub min: ::core::ffi::c_double,
    pub max: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsStruct {
    pub members: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPipeline {
    pub state: *mut ecs_pipeline_state_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_observer_impl_t {
    pub pub_0: ecs_observer_t,
    pub last_event_id: *mut int32_t,
    pub last_event_id_storage: int32_t,
    pub last_event_field: ecs_flags32_t,
    pub flags: ecs_flags32_t,
    pub term_index: int8_t,
    pub register_id: ecs_id_t,
    pub id: uint64_t,
    pub children: ecs_vec_t,
    pub not_query: *mut ecs_query_t,
    pub dtor: flecs_poly_dtor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_action_elem_t {
    pub action: ecs_fini_action_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_marked_id_t {
    pub cr: *mut ecs_component_record_t,
    pub id: ecs_id_t,
    pub action: ecs_entity_t,
    pub delete_id: bool,
}
pub type ecs_meta_serialize_member_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_meta_serialize_element_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
        size_t,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsOpaque {
    pub as_type: ecs_entity_t,
    pub serialize: ecs_meta_serialize_t,
    pub serialize_member: ecs_meta_serialize_member_t,
    pub serialize_element: ecs_meta_serialize_element_t,
    pub assign_bool: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> ()>,
    pub assign_char: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, ::core::ffi::c_char) -> (),
    >,
    pub assign_int: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, int64_t) -> (),
    >,
    pub assign_uint: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, uint64_t) -> (),
    >,
    pub assign_float: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, ::core::ffi::c_double) -> (),
    >,
    pub assign_string: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char) -> (),
    >,
    pub assign_entity: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut ecs_world_t,
            ecs_entity_t,
        ) -> (),
    >,
    pub assign_id: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ecs_world_t, ecs_id_t) -> (),
    >,
    pub assign_null: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub clear: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub ensure_element: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub ensure_member: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub count: Option<unsafe extern "C" fn(*const ::core::ffi::c_void) -> size_t>,
    pub resize: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> ()>,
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
pub struct ecs_opaque_desc_t {
    pub entity: ecs_entity_t,
    pub type_0: EcsOpaque,
}
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const FLECS_HI_ID_RECORD_ID: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const FLECS_SPARSE_PAGE_BITS: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const FLECS_TERM_COUNT_MAX: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const FLECS_TREE_SPAWNER_DEPTH_CACHE_SIZE: ::core::ffi::c_int = 6
    as ::core::ffi::c_int;
pub const EcsIdExclusive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsObserverIsMulti: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_uint;
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FLECS_SPARSE_PAGE_SIZE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << FLECS_SPARSE_PAGE_BITS;
pub const FLECS_STACK_PAGE_OFFSET: ecs_size_t = (::core::mem::size_of::<
    ecs_stack_page_t,
>() as ecs_size_t as size_t)
    .wrapping_sub(1 as size_t)
    .wrapping_div(16 as ::core::ffi::c_int as size_t)
    .wrapping_add(1 as size_t)
    .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t;
pub const FLECS_STACK_PAGE_SIZE: ecs_size_t = 1024 as ecs_size_t
    - FLECS_STACK_PAGE_OFFSET;
pub const ECS_TABLE_MEMORY_HISTOGRAM_BUCKET_COUNT: ::core::ffi::c_int = 14
    as ::core::ffi::c_int;
pub const ECS_TABLE_MEMORY_HISTOGRAM_MAX_COUNT: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << ECS_TABLE_MEMORY_HISTOGRAM_BUCKET_COUNT;
#[inline]
unsafe extern "C" fn flecs_flatmap_mask(mut shift: uint32_t) -> uint32_t {
    return (UINT64_MAX >> shift) as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub static mut FLECS_IDecs_entities_memory_tID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDecs_component_index_memory_tID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDecs_query_memory_tID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDecs_component_memory_tID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDecs_table_memory_tID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDecs_misc_memory_tID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDecs_table_histogram_tID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDecs_allocator_memory_tID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsWorldMemoryID_: ecs_entity_t = 0;
unsafe extern "C" fn flecs_ballocator_memory_get(
    mut allocator: *const ecs_block_allocator_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = 0 as ecs_size_t;
    let mut chunk: *mut ecs_block_allocator_chunk_header_t = (*allocator).head;
    while !chunk.is_null() {
        result += (*allocator).chunk_size;
        chunk = (*chunk).next as *mut ecs_block_allocator_chunk_header_t;
    }
    return result;
}
unsafe extern "C" fn flecs_map_memory_get(
    mut map: *const ecs_map_t,
    mut element_size: ecs_size_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = 0 as ecs_size_t;
    if !map.is_null() && (*map).bucket_count > 0 as int32_t {
        result
            += (*map).bucket_count * ::core::mem::size_of::<ecs_bucket_t>() as int32_t;
        result = (result as ::core::ffi::c_int
            + ((if !map.is_null() {
                (*map).count() as ecs_size_t
            } else {
                0 as ecs_size_t
            }) * ::core::mem::size_of::<ecs_bucket_entry_t>() as ecs_size_t)
                as ::core::ffi::c_int) as ecs_size_t;
        result = (result as ::core::ffi::c_int
            + ((if !map.is_null() {
                (*map).count() as ecs_size_t
            } else {
                0 as ecs_size_t
            }) * element_size) as ::core::ffi::c_int) as ecs_size_t;
    }
    return result;
}
unsafe extern "C" fn flecs_hashmap_memory_get(
    mut name_index: *const ecs_hashmap_t,
) -> ecs_size_t {
    let mut map: *const ecs_map_t = &raw const (*name_index).impl_0;
    let mut result: ecs_size_t = flecs_map_memory_get(map, 0 as ecs_size_t);
    let mut it: ecs_map_iter_t = ecs_map_iter(map);
    while ecs_map_next(&raw mut it) {
        let mut bucket: *mut ecs_hm_bucket_t = *it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_hm_bucket_t;
        while !bucket.is_null() {
            result += (*name_index).bucket_size;
            bucket = (*bucket).next as *mut ecs_hm_bucket_t;
        }
    }
    return result;
}
unsafe extern "C" fn flecs_sparse_memory_get(
    mut sparse: *const ecs_sparse_t,
    mut element_size: ecs_size_t,
) -> ecs_size_t {
    if sparse.is_null() {
        return 0 as ecs_size_t;
    }
    let mut result: ecs_size_t = 0 as ecs_size_t;
    result
        += ecs_vec_size(&raw const (*sparse).dense)
            * ::core::mem::size_of::<uint64_t>() as int32_t;
    result
        += ecs_vec_size(&raw const (*sparse).pages)
            * ::core::mem::size_of::<ecs_sparse_page_t>() as int32_t;
    let mut i: int32_t = 0;
    let mut pages_count: int32_t = ecs_vec_count(&raw const (*sparse).pages);
    let mut pages: *mut ecs_sparse_page_t = ecs_vec_first(&raw const (*sparse).pages)
        as *mut ecs_sparse_page_t;
    let mut page_count: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < pages_count {
        let mut page: *mut ecs_sparse_page_t = pages.offset(i as isize)
            as *mut ecs_sparse_page_t;
        if !(*page).sparse.is_null() {
            page_count += 1;
        }
        i += 1;
    }
    result = (result as ::core::ffi::c_int
        + (page_count * ::core::mem::size_of::<int32_t>() as int32_t
            * FLECS_SPARSE_PAGE_SIZE as int32_t) as ::core::ffi::c_int) as ecs_size_t;
    result = (result as ::core::ffi::c_int
        + (page_count * element_size as int32_t * FLECS_SPARSE_PAGE_SIZE as int32_t)
            as ::core::ffi::c_int) as ecs_size_t;
    return result;
}
unsafe extern "C" fn flecs_allocator_memory_get(
    mut allocator: *const ecs_allocator_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = 0 as ecs_size_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count(&raw const (*allocator).sizes);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut ba: *mut ecs_block_allocator_t = flecs_sparse_get_dense(
            &raw const (*allocator).sizes,
            ::core::mem::size_of::<ecs_block_allocator_t>() as ecs_size_t,
            i,
        ) as *mut ecs_block_allocator_t;
        result += flecs_ballocator_memory_get(ba);
        i += 1;
    }
    result += flecs_ballocator_memory_get(&raw const (*allocator).chunks);
    result
        += flecs_sparse_memory_get(
            &raw const (*allocator).sizes,
            ::core::mem::size_of::<ecs_block_allocator_t>() as ecs_size_t,
        );
    return result;
}
unsafe extern "C" fn flecs_stack_memory_get(
    mut stack: *const ecs_stack_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = 0 as ecs_size_t;
    let mut page: *mut ecs_stack_page_t = (*stack).first;
    while !page.is_null() {
        result = (result as ::core::ffi::c_int
            + (FLECS_STACK_PAGE_OFFSET + FLECS_STACK_PAGE_SIZE) as ::core::ffi::c_int)
            as ecs_size_t;
        page = (*page).next as *mut ecs_stack_page_t;
    }
    return result;
}
unsafe extern "C" fn flecs_identifier_memory_get(
    mut world: *const ecs_world_t,
    mut tag: ecs_entity_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = 0 as ecs_size_t;
    let mut it: ecs_iter_t = ecs_each_id(
        world,
        ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(tag as uint32_t as ecs_id_t),
    );
    while ecs_each_next(&raw mut it) {
        let mut ptr: *mut EcsIdentifier = ecs_field_w_size(
            &raw mut it,
            ::core::mem::size_of::<EcsIdentifier>() as size_t,
            0 as int8_t,
        ) as *mut EcsIdentifier;
        let mut i: int32_t = 0;
        let mut count: int32_t = it.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            if !(*ptr.offset(i as isize)).value.is_null() {
                result = (result as ::core::ffi::c_int
                    + (strlen((*ptr.offset(i as isize)).value) as ecs_size_t
                        + 1 as ecs_size_t) as ::core::ffi::c_int) as ecs_size_t;
            }
            i += 1;
        }
    }
    return result;
}
unsafe extern "C" fn flecs_doc_string_memory_get(
    mut world: *const ecs_world_t,
    mut tag: ecs_entity_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = 0 as ecs_size_t;
    let mut it: ecs_iter_t = ecs_each_id(
        world,
        ECS_PAIR
            | (FLECS_IDEcsDocDescriptionID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(tag as uint32_t as ecs_id_t),
    );
    while ecs_each_next(&raw mut it) {
        let mut ptr: *mut EcsDocDescription = ecs_field_w_size(
            &raw mut it,
            ::core::mem::size_of::<EcsDocDescription>() as size_t,
            0 as int8_t,
        ) as *mut EcsDocDescription;
        let mut i: int32_t = 0;
        let mut count: int32_t = it.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            if !(*ptr.offset(i as isize)).value.is_null() {
                result = (result as ::core::ffi::c_int
                    + (strlen((*ptr.offset(i as isize)).value) as ecs_size_t
                        + 1 as ecs_size_t) as ::core::ffi::c_int) as ecs_size_t;
            }
            i += 1;
        }
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_entity_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_entities_memory_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            184 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                184 as ::core::ffi::c_uint,
                b"ecs_entities_memory_t ecs_entity_memory_get(const ecs_world_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut index: *const ecs_entity_index_t = &raw const (*world).store.entity_index;
    let mut result: ecs_entities_memory_t = ecs_entities_memory_t {
        alive_count: 0 as int32_t,
        not_alive_count: 0,
        bytes_entity_index: 0,
        bytes_names: 0,
        bytes_doc_strings: 0,
    };
    result.alive_count = (*index).alive_count - 1 as int32_t;
    result.not_alive_count = ecs_vec_count(&raw const (*index).dense)
        - (*index).alive_count;
    result.bytes_entity_index = (ecs_vec_size(&raw const (*index).dense)
        * ::core::mem::size_of::<uint64_t>() as int32_t) as ecs_size_t;
    result.bytes_entity_index
        += ecs_vec_size(&raw const (*index).pages)
            * ::core::mem::size_of::<*mut ecs_entity_index_page_t>() as int32_t;
    let mut pages: *mut *mut ecs_entity_index_page_t = ecs_vec_first(
        &raw const (*index).pages,
    ) as *mut *mut ecs_entity_index_page_t;
    let mut i: int32_t = 0;
    let mut page_count: int32_t = 0 as int32_t;
    let mut pages_count: int32_t = ecs_vec_count(&raw const (*index).pages);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < pages_count {
        if !(*pages.offset(i as isize)).is_null() {
            page_count += 1;
        }
        i += 1;
    }
    result.bytes_entity_index
        += page_count * ::core::mem::size_of::<ecs_entity_index_page_t>() as int32_t;
    result.bytes_entity_index
        += ecs_vec_size(&raw const (*index).ranges)
            * ::core::mem::size_of::<*mut ecs_entity_range_t>() as int32_t;
    let mut ranges: *mut *mut ecs_entity_range_t = ecs_vec_first(
        &raw const (*index).ranges,
    ) as *mut *mut ecs_entity_range_t;
    let mut range_count: int32_t = ecs_vec_count(&raw const (*index).ranges);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < range_count {
        result.bytes_entity_index
            += ::core::mem::size_of::<ecs_entity_range_t>() as ecs_size_t;
        result.bytes_entity_index
            += ecs_vec_size(&raw mut (**ranges.offset(i as isize)).recycled)
                * ::core::mem::size_of::<uint64_t>() as int32_t;
        i += 1;
    }
    result.bytes_names += flecs_identifier_memory_get(world, EcsName);
    result.bytes_names += flecs_identifier_memory_get(world, EcsSymbol);
    result.bytes_names += flecs_identifier_memory_get(world, EcsAlias);
    result.bytes_names += flecs_hashmap_memory_get(&raw const (*world).aliases);
    result.bytes_names += flecs_hashmap_memory_get(&raw const (*world).symbols);
    result.bytes_doc_strings += flecs_doc_string_memory_get(world, EcsName);
    result.bytes_doc_strings += flecs_doc_string_memory_get(world, EcsDocBrief);
    result.bytes_doc_strings += flecs_doc_string_memory_get(world, EcsDocDetail);
    result.bytes_doc_strings += flecs_doc_string_memory_get(world, EcsDocUuid);
    result.bytes_doc_strings += flecs_doc_string_memory_get(world, EcsDocLink);
    result.bytes_doc_strings += flecs_doc_string_memory_get(world, EcsDocColor);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_component_record_memory_get(
    mut cr: *const ecs_component_record_t,
    mut result: *mut ecs_component_index_memory_t,
) {
    (*result).count += 1;
    (*result).bytes_component_record
        += ::core::mem::size_of::<ecs_component_record_t>() as ecs_size_t;
    let mut cache: *const ecs_table_cache_t = &raw const (*cr).cache;
    (*result).bytes_table_cache
        += flecs_map_memory_get(&raw const (*cache).index, 0 as ecs_size_t);
    (*result).bytes_table_cache
        += ecs_vec_size(&raw const (*cache).records)
            * ::core::mem::size_of::<ecs_table_cache_elem_t>() as int32_t;
    if !(*cr).str_0.is_null() {
        (*result).bytes_component_record = ((*result).bytes_component_record
            as ::core::ffi::c_int
            + (strlen((*cr).str_0) as ecs_size_t + 1 as ecs_size_t)
                as ::core::ffi::c_int) as ecs_size_t;
    }
    (*result).bytes_component_record
        += (*cr).dont_fragment_with.count
            * ::core::mem::size_of::<ecs_id_t>() as int32_t;
    if !(*cr).sparse.is_null() {
        (*result).bytes_component_record
            += ::core::mem::size_of::<ecs_sparse_t>() as ecs_size_t;
    }
    if !(*cr).pair.is_null() {
        let mut pair: *mut ecs_pair_record_t = (*cr).pair;
        (*result).bytes_component_record
            += ::core::mem::size_of::<ecs_pair_record_t>() as ecs_size_t;
        if !(*pair).name_index.is_null() {
            (*result).bytes_name_index
                += ::core::mem::size_of::<ecs_hashmap_t>() as ecs_size_t;
            (*result).bytes_name_index += flecs_hashmap_memory_get((*pair).name_index);
        }
        (*result).bytes_ordered_children
            += ecs_vec_size(&raw mut (*pair).ordered_children)
                * ::core::mem::size_of::<ecs_entity_t>() as int32_t;
        let mut reachable: *const ecs_reachable_cache_t = &raw mut (*pair).reachable;
        (*result).bytes_reachable_cache
            += ecs_vec_size(&raw const (*reachable).ids)
                * ::core::mem::size_of::<ecs_reachable_elem_t>() as int32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_component_index_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_component_index_memory_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            291 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                291 as ::core::ffi::c_uint,
                b"ecs_component_index_memory_t ecs_component_index_memory_get(const ecs_world_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_component_index_memory_t = ecs_component_index_memory_t {
        count: 0 as int32_t,
        bytes_component_record: 0,
        bytes_table_cache: 0,
        bytes_name_index: 0,
        bytes_ordered_children: 0,
        bytes_reachable_cache: 0,
    };
    let mut _i: int32_t = 0 as int32_t;
    while _i < FLECS_HI_ID_RECORD_ID as int32_t {
        let mut cr: *mut ecs_component_record_t = *(*world)
            .id_index_lo
            .offset(_i as isize);
        if !cr.is_null() {
            ecs_component_record_memory_get(cr, &raw mut result);
        }
        _i += 1;
    }
    let mut _it: ecs_map_iter_t = ecs_map_iter(&raw const (*world).id_index_hi);
    while ecs_map_next(&raw mut _it) {
        let mut cr_0: *mut ecs_component_record_t = *_it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_component_record_t;
        ecs_component_record_memory_get(cr_0, &raw mut result);
    }
    return result;
}
unsafe extern "C" fn flecs_query_cache_match_memory_get(
    mut cache: *const ecs_query_cache_t,
    mut match_0: *const ecs_query_cache_match_t,
) -> ecs_size_t {
    let mut query: *const ecs_query_t = (*cache).query;
    let mut field_count: int32_t = (*query).field_count as int32_t;
    let mut result: ecs_size_t = 0 as ecs_size_t;
    if !(*match_0).base.columns.is_null() && !flecs_query_cache_borrows_columns(cache) {
        result += field_count * ::core::mem::size_of::<int16_t>() as int32_t;
    }
    if flecs_query_cache_is_trivial(cache) {
        return result;
    }
    if !(*match_0)._trs.is_null() {
        result
            += field_count
                * ::core::mem::size_of::<*mut ecs_table_record_t>() as int32_t;
    }
    if !(*match_0)._ids.is_null() && (*match_0)._ids != (*query).ids {
        result += field_count * ::core::mem::size_of::<ecs_id_t>() as int32_t;
    }
    if !(*match_0)._sources.is_null() && (*match_0)._sources != (*cache).sources {
        result += field_count * ::core::mem::size_of::<ecs_id_t>() as int32_t;
    }
    if !(*match_0)._monitor.is_null() {
        result = (result as ::core::ffi::c_int
            + ((1 as int32_t + field_count)
                * ::core::mem::size_of::<int32_t>() as int32_t) as ::core::ffi::c_int)
            as ecs_size_t;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_memory_get(
    mut query: *const ecs_query_t,
    mut result: *mut ecs_query_memory_t,
) {
    let mut impl_0: *const ecs_query_impl_t = query as uintptr_t
        as *mut ecs_query_impl_t;
    let mut term_count: int32_t = (*query).term_count as int32_t;
    let mut field_count: int32_t = (*query).field_count as int32_t;
    (*result).count += 1;
    (*result).bytes_query += ::core::mem::size_of::<ecs_query_impl_t>() as ecs_size_t;
    (*result).bytes_terms
        += term_count * ::core::mem::size_of::<ecs_term_t>() as int32_t;
    (*result).bytes_terms
        += term_count * ::core::mem::size_of::<ecs_size_t>() as int32_t;
    (*result).bytes_terms += term_count * ::core::mem::size_of::<ecs_id_t>() as int32_t;
    if !(*impl_0).cr_cache.is_null() {
        (*result).bytes_misc
            += field_count
                * ::core::mem::size_of::<*mut ecs_component_record_t>() as int32_t;
    }
    if !(*impl_0).ops.is_null() {
        (*result).bytes_plan
            += (*impl_0).op_count * ::core::mem::size_of::<ecs_query_op_t>() as int32_t;
    }
    if !(*impl_0).vars.is_null() && (*impl_0).vars != &raw mut flecs_this_array {
        (*result).bytes_misc
            += (*impl_0).var_size
                * (::core::mem::size_of::<ecs_query_var_t>() as int32_t
                    + ::core::mem::size_of::<*mut ::core::ffi::c_char>() as int32_t);
    }
    if flecs_name_index_is_init(&raw const (*impl_0).tvar_index) {
        (*result).bytes_misc
            += flecs_hashmap_memory_get(&raw const (*impl_0).tvar_index);
    }
    if flecs_name_index_is_init(&raw const (*impl_0).evar_index) {
        (*result).bytes_misc
            += flecs_hashmap_memory_get(&raw const (*impl_0).evar_index);
    }
    if !(*impl_0).src_vars.is_null() {
        (*result).bytes_misc
            += field_count * ::core::mem::size_of::<ecs_var_id_t>() as int32_t;
    }
    if !(*impl_0).tokens.is_null() {
        (*result).bytes_misc += (*impl_0).tokens_len;
    }
    if !(*impl_0).monitor.is_null() {
        (*result).bytes_misc
            += field_count * ::core::mem::size_of::<int32_t>() as int32_t;
    }
    if !(*impl_0).cache.is_null() {
        let mut cache: *mut ecs_query_cache_t = (*impl_0).cache
            as *mut ecs_query_cache_t;
        (*result).cached_count += 1;
        (*result).bytes_cache
            += ::core::mem::size_of::<ecs_query_cache_t>() as ecs_size_t;
        (*result).bytes_cache
            += flecs_map_memory_get(
                &raw mut (*cache).tables,
                ::core::mem::size_of::<ecs_query_cache_table_t>() as ecs_size_t,
            );
        (*result).bytes_group_by
            += flecs_map_memory_get(&raw mut (*cache).groups, 0 as ecs_size_t);
        let mut git: ecs_map_iter_t = ecs_map_iter(&raw mut (*cache).groups);
        while ecs_map_next(&raw mut git) {
            if *git.res.offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void
                != &raw mut (*cache).default_group as *mut ::core::ffi::c_void
            {
                (*result).bytes_group_by
                    += ::core::mem::size_of::<ecs_query_cache_group_t>() as ecs_size_t;
            }
        }
        let mut cache_elem_size: ecs_size_t = flecs_query_cache_elem_size(cache);
        let mut cur: *mut ecs_query_cache_group_t = (*cache).first_group;
        while !cur.is_null() {
            (*result).bytes_cache
                += ecs_vec_size(&raw mut (*cur).tables) * cache_elem_size as int32_t;
            let mut j: int32_t = 0;
            let mut group_table_count: int32_t = ecs_vec_count(&raw mut (*cur).tables);
            j = 0 as ::core::ffi::c_int as int32_t;
            while j < group_table_count {
                let mut match_0: *mut ecs_query_cache_match_t = ecs_vec_get(
                    &raw mut (*cur).tables,
                    cache_elem_size,
                    j,
                ) as *mut ecs_query_cache_match_t;
                (*result).bytes_cache
                    += flecs_query_cache_match_memory_get(cache, match_0);
                if !flecs_query_cache_is_trivial(cache) {
                    let mut wildcard_matches: *mut ecs_vec_t = (*match_0)
                        .wildcard_matches;
                    if !wildcard_matches.is_null() {
                        (*result).bytes_cache
                            += ::core::mem::size_of::<ecs_vec_t>() as ecs_size_t;
                        (*result).bytes_cache
                            += ecs_vec_size(wildcard_matches)
                                * ::core::mem::size_of::<ecs_query_cache_match_t>()
                                    as int32_t;
                        let mut elems: *mut ecs_query_cache_match_t = ecs_vec_first(
                            wildcard_matches,
                        ) as *mut ecs_query_cache_match_t;
                        let mut w: int32_t = 0;
                        let mut wildcard_count: int32_t = ecs_vec_count(
                            wildcard_matches,
                        );
                        w = 0 as ::core::ffi::c_int as int32_t;
                        while w < wildcard_count {
                            (*result).bytes_cache
                                += flecs_query_cache_match_memory_get(
                                    cache,
                                    elems.offset(w as isize) as *mut ecs_query_cache_match_t,
                                );
                            w += 1;
                        }
                    }
                }
                j += 1;
            }
            cur = (*cur).next;
        }
        (*result).bytes_order_by
            += ecs_vec_size(&raw mut (*cache).table_slices)
                * ::core::mem::size_of::<ecs_table_range_t>() as int32_t;
        if !(*cache).sources.is_null() {
            (*result).bytes_cache = ((*result).bytes_cache as ::core::ffi::c_int
                + ((*(*cache).query).field_count as ecs_size_t
                    * ::core::mem::size_of::<ecs_id_t>() as ecs_size_t)
                    as ::core::ffi::c_int) as ecs_size_t;
        }
        if !(*cache).field_map.is_null() {
            (*result).bytes_cache = ((*result).bytes_cache as ::core::ffi::c_int
                + (FLECS_TERM_COUNT_MAX as ecs_size_t
                    * ::core::mem::size_of::<int8_t>() as ecs_size_t)
                    as ::core::ffi::c_int) as ecs_size_t;
        }
        (*result).bytes_cache
            += flecs_ballocator_memory_get(&raw mut (*cache).allocators.pointers);
        (*result).bytes_cache
            += flecs_ballocator_memory_get(&raw mut (*cache).allocators.ids);
        (*result).bytes_cache
            += flecs_ballocator_memory_get(&raw mut (*cache).allocators.monitors);
        (*result).bytes_cache
            += flecs_ballocator_memory_get(&raw mut (*cache).allocators.columns);
        ecs_query_memory_get((*cache).query, result);
        (*result).count -= 1;
    }
}
unsafe extern "C" fn flecs_query_total_memory_get(
    mut query: *const ecs_query_t,
) -> ecs_size_t {
    let mut memory: ecs_query_memory_t = ecs_query_memory_t {
        count: 0 as int32_t,
        cached_count: 0,
        bytes_query: 0,
        bytes_cache: 0,
        bytes_group_by: 0,
        bytes_order_by: 0,
        bytes_plan: 0,
        bytes_terms: 0,
        bytes_misc: 0,
    };
    ecs_query_memory_get(query, &raw mut memory);
    let mut result: ecs_size_t = 0 as ecs_size_t;
    result += memory.bytes_query;
    result += memory.bytes_cache;
    result += memory.bytes_group_by;
    result += memory.bytes_order_by;
    result += memory.bytes_plan;
    result += memory.bytes_terms;
    result += memory.bytes_misc;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_queries_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_query_memory_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            496 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                496 as ::core::ffi::c_uint,
                b"ecs_query_memory_t ecs_queries_memory_get(const ecs_world_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_query_memory_t = ecs_query_memory_t {
        count: 0 as int32_t,
        cached_count: 0,
        bytes_query: 0,
        bytes_cache: 0,
        bytes_group_by: 0,
        bytes_order_by: 0,
        bytes_plan: 0,
        bytes_terms: 0,
        bytes_misc: 0,
    };
    let mut _it: ecs_iter_t = ecs_each_id(
        world,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsQuery as uint32_t as ecs_id_t),
    );
    while ecs_each_next(&raw mut _it) {
        let mut queries: *mut EcsPoly = ecs_field_w_size(
            &raw mut _it,
            ::core::mem::size_of::<EcsPoly>() as size_t,
            0 as int8_t,
        ) as *mut EcsPoly;
        let mut _i: int32_t = 0 as int32_t;
        while _i < _it.count {
            let mut query: *mut ecs_query_t = (*queries.offset(_i as isize)).poly
                as *mut ecs_query_t;
            if !query.is_null() {
                if query.is_null() {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        502 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if !query.is_null() {} else {
                        __assert_fail(
                            b"query != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            502 as ::core::ffi::c_uint,
                            b"ecs_query_memory_t ecs_queries_memory_get(const ecs_world_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut hdr: *const ecs_header_t = query as *const ecs_header_t;
                let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins)
                    .type_name;
                if !((*hdr).type_0 == 0x65637375 as int32_t) {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"hdr->type == ecs_query_t_magic\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        502 as int32_t,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        type_name,
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_1: {
                    if (*hdr).type_0 == 0x65637375 as int32_t {} else {
                        __assert_fail(
                            b"hdr->type == (0x65637375)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            502 as ::core::ffi::c_uint,
                            b"ecs_query_memory_t ecs_queries_memory_get(const ecs_world_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if !((*query).entity != 0 as ecs_entity_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"query->entity != 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        502 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_2: {
                    if (*query).entity != 0 as ecs_entity_t {} else {
                        __assert_fail(
                            b"query->entity != 0\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            502 as ::core::ffi::c_uint,
                            b"ecs_query_memory_t ecs_queries_memory_get(const ecs_world_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                ecs_query_memory_get(query, &raw mut result);
            }
            _i += 1;
        }
    }
    return result;
}
unsafe extern "C" fn flecs_table_memory_table_get(
    mut world: *const ecs_world_t,
    mut index: int32_t,
) -> *const ecs_table_t {
    let mut tables: *const ecs_sparse_t = &raw const (*world).store.tables;
    if *flecs_sparse_ids(tables).offset(index as isize) == 0 {
        return &raw const (*world).store.root;
    }
    return flecs_sparse_get_dense(
        tables,
        ::core::mem::size_of::<ecs_table_t>() as ecs_size_t,
        index,
    ) as *mut ecs_table_t;
}
unsafe extern "C" fn flecs_component_memory_get_sparse(
    mut cr: *const ecs_component_record_t,
    mut result: *mut ecs_component_memory_t,
) {
    let mut sparse: *mut ecs_sparse_t = (*cr).sparse as *mut ecs_sparse_t;
    if sparse.is_null() {
        return;
    }
    (*result).bytes_sparse_components += flecs_sparse_memory_get(sparse, (*sparse).size);
    if !(*cr).type_info.is_null() {
        (*result).instances += flecs_sparse_count(sparse);
    }
    if ecs_id_is_wildcard((*cr).id) as ::core::ffi::c_int != 0
        && (*cr).flags & EcsIdExclusive as ecs_flags32_t == 0
    {
        let mut i: int32_t = 0;
        let mut count: int32_t = flecs_sparse_count(sparse);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut type_0: *mut ecs_type_t = flecs_sparse_get_dense(
                sparse,
                ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
                i,
            ) as *mut ecs_type_t;
            (*result).bytes_sparse_components
                += (*type_0).count * ::core::mem::size_of::<ecs_id_t>() as int32_t;
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_component_memory_get(
    mut table: *const ecs_table_t,
    mut result: *mut ecs_component_memory_t,
) {
    let mut count: int32_t = ecs_table_count(table);
    let mut size: int32_t = ecs_table_size(table);
    let mut columns: *mut ecs_column_t = (*table).data.columns;
    let mut col: int32_t = 0;
    col = 0 as ::core::ffi::c_int as int32_t;
    while col < (*table).column_count as int32_t {
        let mut column: *mut ecs_column_t = columns.offset(col as isize)
            as *mut ecs_column_t;
        let mut component_size: ecs_size_t = (*(*column).ti).size;
        let mut used: ecs_size_t = count as ecs_size_t * component_size;
        let mut allocated: ecs_size_t = size as ecs_size_t * component_size;
        (*result).bytes_table_components += used;
        (*result).bytes_table_components_unused += allocated - used;
        col += 1;
    }
    (*result).instances = ((*result).instances as ::core::ffi::c_int
        + (count * (*table).column_count as int32_t) as ::core::ffi::c_int) as int32_t;
    if !(*table)._.is_null() && (*(*table)._).bs_count as ::core::ffi::c_int != 0 {
        let mut i: int32_t = 0;
        let mut bs_count: int32_t = (*(*table)._).bs_count as int32_t;
        (*result).bytes_toggle_bitsets
            += bs_count * ::core::mem::size_of::<ecs_bitset_t>() as int32_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < bs_count {
            (*result).bytes_toggle_bitsets = ((*result).bytes_toggle_bitsets
                as ::core::ffi::c_int
                + ((*(*(*table)._).bs_columns.offset(i as isize)).size / 8 as ecs_size_t)
                    as ::core::ffi::c_int) as ecs_size_t;
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_component_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_component_memory_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            581 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                581 as ::core::ffi::c_uint,
                b"ecs_component_memory_t ecs_component_memory_get(const ecs_world_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_component_memory_t = ecs_component_memory_t {
        instances: 0 as int32_t,
        bytes_table_components: 0,
        bytes_table_components_unused: 0,
        bytes_toggle_bitsets: 0,
        bytes_sparse_components: 0,
    };
    let mut i: int32_t = 0;
    let mut table_count: int32_t = flecs_sparse_count(&raw const (*world).store.tables);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < table_count {
        ecs_table_component_memory_get(
            flecs_table_memory_table_get(world, i),
            &raw mut result,
        );
        i += 1;
    }
    let mut _i: int32_t = 0 as int32_t;
    while _i < FLECS_HI_ID_RECORD_ID as int32_t {
        let mut cr: *mut ecs_component_record_t = *(*world)
            .id_index_lo
            .offset(_i as isize);
        if !cr.is_null() {
            flecs_component_memory_get_sparse(cr, &raw mut result);
        }
        _i += 1;
    }
    let mut _it: ecs_map_iter_t = ecs_map_iter(&raw const (*world).id_index_hi);
    while ecs_map_next(&raw mut _it) {
        let mut cr_0: *mut ecs_component_record_t = *_it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_component_record_t;
        flecs_component_memory_get_sparse(cr_0, &raw mut result);
    }
    return result;
}
unsafe extern "C" fn flecs_table_graph_edges_memory_get(
    mut edges: *const ecs_graph_edges_t,
    mut incoming: *const ecs_vec_t,
    mut result: *mut ecs_table_memory_t,
) {
    if !incoming.is_null() {
        (*result).bytes_edges
            += ecs_vec_size(incoming)
                * ::core::mem::size_of::<ecs_graph_incoming_t>() as int32_t;
    }
    if (*edges).data.is_null() {
        return;
    }
    let mut i: int32_t = 0;
    let mut size: int32_t = if !(*edges).data.is_null() {
        flecs_flatmap_mask((*edges).shift).wrapping_add(1 as uint32_t) as int32_t
    } else {
        0 as int32_t
    };
    (*result).bytes_edges
        += size * ::core::mem::size_of::<ecs_graph_edge_t>() as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < size {
        let mut diff: *const ecs_table_diff_t = (*(*edges).data.offset(i as isize)).diff;
        if !diff.is_null() {
            (*result).bytes_edges
                += ::core::mem::size_of::<ecs_table_diff_t>() as ecs_size_t;
            (*result).bytes_edges
                += ((*diff).added.count + (*diff).removed.count)
                    * ::core::mem::size_of::<ecs_id_t>() as int32_t;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_memory_get(
    mut table: *const ecs_table_t,
    mut result: *mut ecs_table_memory_t,
) {
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            634 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                634 as ::core::ffi::c_uint,
                b"void ecs_table_memory_get(const ecs_table_t *, ecs_table_memory_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*result).bytes_table += ::core::mem::size_of::<ecs_table_t>() as ecs_size_t;
    let mut entity_count: int32_t = ecs_table_count(table);
    let mut entity_size: int32_t = ecs_table_size(table);
    let mut type_count: int32_t = (*table).type_0.count;
    let mut column_count: int32_t = (*table).column_count as int32_t;
    (*result).column_count += column_count;
    if entity_count == 0 as int32_t {
        (*result).empty_count += 1;
    }
    (*result).bytes_type += type_count * ::core::mem::size_of::<ecs_id_t>() as int32_t;
    (*result).bytes_entities
        += entity_size * ::core::mem::size_of::<ecs_entity_t>() as int32_t;
    if !(*table).data.overrides.is_null() {
        (*result).bytes_overrides += (*(*table).data.overrides).size;
    }
    (*result).bytes_type
        += column_count * ::core::mem::size_of::<ecs_column_t>() as int32_t;
    if !(*table)._.is_null() {
        (*result).bytes_table += ::core::mem::size_of::<ecs_table__t>() as ecs_size_t;
        (*result).bytes_type = ((*result).bytes_type as ::core::ffi::c_int
            + ((*(*table)._).record_count as ecs_size_t
                * ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t)
                as ::core::ffi::c_int) as ecs_size_t;
    }
    if !(*table).column_map.is_null() {
        (*result).bytes_column_map
            += (type_count + column_count)
                * ::core::mem::size_of::<int16_t>() as int32_t;
    }
    if !(*table).component_map.is_null()
        && (*table).component_map
            != &raw const flecs_table_empty_component_map as *const int16_t
                as *mut int16_t
    {
        (*result).bytes_component_map = ((*result).bytes_component_map
            as ::core::ffi::c_int
            + (FLECS_HI_COMPONENT_ID as ecs_size_t
                * ::core::mem::size_of::<int16_t>() as ecs_size_t) as ::core::ffi::c_int)
            as ecs_size_t;
    }
    if !(*table).dirty_state.is_null() {
        (*result).bytes_dirty_state = ((*result).bytes_dirty_state as ::core::ffi::c_int
            + ((column_count + 1 as int32_t)
                * ::core::mem::size_of::<int32_t>() as int32_t) as ::core::ffi::c_int)
            as ecs_size_t;
    }
    flecs_table_graph_edges_memory_get(
        &raw const (*table).node.add,
        if !(*table)._.is_null() {
            (&raw mut (*(*table)._).incoming as *mut ecs_vec_t)
                .offset(0 as ::core::ffi::c_int as isize) as *mut ecs_vec_t
        } else {
            ::core::ptr::null_mut::<ecs_vec_t>()
        },
        result,
    );
    flecs_table_graph_edges_memory_get(
        &raw const (*table).node.remove,
        if !(*table)._.is_null() {
            (&raw mut (*(*table)._).incoming as *mut ecs_vec_t)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ecs_vec_t
        } else {
            ::core::ptr::null_mut::<ecs_vec_t>()
        },
        result,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_tables_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_table_memory_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            691 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                691 as ::core::ffi::c_uint,
                b"ecs_table_memory_t ecs_tables_memory_get(const ecs_world_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_table_memory_t = ecs_table_memory_t {
        count: 0 as int32_t,
        empty_count: 0,
        column_count: 0,
        bytes_table: 0,
        bytes_type: 0,
        bytes_entities: 0,
        bytes_overrides: 0,
        bytes_column_map: 0,
        bytes_component_map: 0,
        bytes_dirty_state: 0,
        bytes_edges: 0,
    };
    let mut tables: *const ecs_sparse_t = &raw const (*world).store.tables;
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count(tables);
    result.count = count;
    result.bytes_table
        += flecs_sparse_memory_get(
            tables,
            ::core::mem::size_of::<ecs_table_t>() as ecs_size_t,
        );
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_table_memory_get(flecs_table_memory_table_get(world, i), &raw mut result);
        result.bytes_table -= ::core::mem::size_of::<ecs_table_t>() as ecs_size_t;
        i += 1;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_histogram_get(
    mut world: *const ecs_world_t,
) -> ecs_table_histogram_t {
    let mut result: ecs_table_histogram_t = ecs_table_histogram_t {
        entity_counts: [0 as ::core::ffi::c_int; 14],
    };
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count(&raw const (*world).store.tables);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut table: *const ecs_table_t = flecs_table_memory_table_get(world, i);
        if table.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                720 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !table.is_null() {} else {
                __assert_fail(
                    b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    720 as ::core::ffi::c_uint,
                    b"ecs_table_histogram_t ecs_table_histogram_get(const ecs_world_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut entity_count: int32_t = ecs_table_count(table);
        if entity_count == 0 as int32_t {
            result.entity_counts[0 as ::core::ffi::c_int as usize] += 1;
        } else if entity_count == 1 as int32_t {
            result.entity_counts[1 as ::core::ffi::c_int as usize] += 1;
        } else if entity_count <= ECS_TABLE_MEMORY_HISTOGRAM_MAX_COUNT as int32_t {
            let mut bucket_index: int32_t = 2 as int32_t;
            let mut bucket_min: int32_t = 2 as int32_t;
            let mut bucket_max: int32_t = 3 as int32_t;
            while bucket_max < entity_count
                && bucket_index
                    < ECS_TABLE_MEMORY_HISTOGRAM_BUCKET_COUNT as int32_t - 2 as int32_t
            {
                bucket_index += 1;
                bucket_min = bucket_max + 1 as int32_t;
                bucket_max = bucket_min * 2 as int32_t - 1 as int32_t;
            }
            result.entity_counts[bucket_index as usize] += 1;
        } else {
            result
                .entity_counts[(ECS_TABLE_MEMORY_HISTOGRAM_BUCKET_COUNT
                - 1 as ::core::ffi::c_int) as usize] += 1;
        }
        i += 1;
    }
    return result;
}
unsafe extern "C" fn flecs_event_id_record_memory_get(
    mut eir: *const ecs_event_id_record_t,
) -> ecs_size_t {
    if eir.is_null() {
        return 0 as ecs_size_t;
    }
    let mut result: ecs_size_t = ::core::mem::size_of::<ecs_event_id_record_t>()
        as ecs_size_t;
    result += flecs_map_memory_get(&raw const (*eir).self_0, 0 as ecs_size_t);
    result += flecs_map_memory_get(&raw const (*eir).self_up, 0 as ecs_size_t);
    result += flecs_map_memory_get(&raw const (*eir).up, 0 as ecs_size_t);
    return result;
}
unsafe extern "C" fn flecs_event_record_memory_get(
    mut er: *const ecs_event_record_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = flecs_map_memory_get(
        &raw const (*er).event_ids,
        0 as ecs_size_t,
    );
    let mut mit: ecs_map_iter_t = ecs_map_iter(&raw const (*er).event_ids);
    while ecs_map_next(&raw mut mit) {
        result
            += flecs_event_id_record_memory_get(
                *mit.res.offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                    as *mut ::core::ffi::c_void as *const ecs_event_id_record_t,
            );
    }
    result += flecs_event_id_record_memory_get((*er).any);
    result += flecs_event_id_record_memory_get((*er).wildcard);
    result += flecs_event_id_record_memory_get((*er).wildcard_pair);
    return result;
}
unsafe extern "C" fn flecs_observer_memory_get(
    mut o: *const ecs_observer_impl_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = ::core::mem::size_of::<ecs_observer_impl_t>()
        as ecs_size_t;
    result
        += ecs_vec_size(&raw const (*o).children)
            * ::core::mem::size_of::<*mut ::core::ffi::c_void>() as int32_t;
    if (*o).flags & EcsObserverIsMulti as ecs_flags32_t != 0 {
        result += ::core::mem::size_of::<int32_t>() as ecs_size_t;
    }
    if !(*o).pub_0.query.is_null() {
        result += flecs_query_total_memory_get((*o).pub_0.query);
    }
    if !(*o).not_query.is_null() {
        result += flecs_query_total_memory_get((*o).not_query);
    }
    let mut children: *mut *mut ecs_observer_impl_t = ecs_vec_first(
        &raw const (*o).children,
    ) as *mut *mut ecs_observer_impl_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*o).children);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        result += flecs_observer_memory_get(*children.offset(i as isize));
        i += 1;
    }
    return result;
}
unsafe extern "C" fn flecs_observers_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_size_t {
    let mut result: ecs_size_t = ecs_vec_size(
        &raw const (*world).observable.global_observers,
    ) as ecs_size_t * ::core::mem::size_of::<*mut ecs_observer_t>() as ecs_size_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(
        &raw const (*world).observable.global_observers,
    );
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut o: *mut ecs_observer_t = *(ecs_vec_get(
            &raw const (*world).observable.global_observers,
            ::core::mem::size_of::<*mut ecs_observer_t>() as ecs_size_t,
            i,
        ) as *mut *mut ecs_observer_t)
            .offset(0 as ::core::ffi::c_int as isize);
        result += flecs_observer_memory_get(o as uintptr_t as *mut ecs_observer_impl_t);
        i += 1;
    }
    let mut it: ecs_iter_t = ecs_each_id(
        world,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsObserver as uint32_t as ecs_id_t),
    );
    while ecs_each_next(&raw mut it) {
        let mut p: *mut EcsPoly = ecs_field_w_size(
            &raw mut it,
            ::core::mem::size_of::<EcsPoly>() as size_t,
            0 as int8_t,
        ) as *mut EcsPoly;
        count = it.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut o_0: *mut ecs_observer_impl_t = (*p.offset(i as isize)).poly
                as *mut ecs_observer_impl_t;
            if !o_0.is_null() {
                result += flecs_observer_memory_get(o_0);
            }
            i += 1;
        }
    }
    return result;
}
unsafe extern "C" fn flecs_observer_index_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_size_t {
    let mut o: *const ecs_observable_t = &raw const (*world).observable;
    let mut result: ecs_size_t = 0 as ecs_size_t;
    result += flecs_event_record_memory_get(&raw const (*o).on_add);
    result += flecs_event_record_memory_get(&raw const (*o).on_remove);
    result += flecs_event_record_memory_get(&raw const (*o).on_set);
    result += flecs_event_record_memory_get(&raw const (*o).on_wildcard);
    result += flecs_event_record_memory_get(&raw const (*o).on_table_create);
    result += flecs_event_record_memory_get(&raw const (*o).on_table_delete);
    let mut events: *const ecs_sparse_t = &raw const (*o).events;
    result
        += flecs_sparse_memory_get(
            events,
            ::core::mem::size_of::<ecs_event_record_t>() as ecs_size_t,
        );
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count(events);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut er: *mut ecs_event_record_t = flecs_sparse_get_dense(
            events,
            ::core::mem::size_of::<ecs_event_record_t>() as ecs_size_t,
            i,
        ) as *mut ecs_event_record_t;
        result += flecs_event_record_memory_get(er);
        i += 1;
    }
    return result;
}
unsafe extern "C" fn flecs_system_memory_get(
    mut world: *const ecs_world_t,
    mut result: *mut ecs_misc_memory_t,
) {
    let mut it: ecs_iter_t = ecs_each_id(
        world,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsSystem as uint32_t as ecs_id_t),
    );
    while ecs_each_next(&raw mut it) {
        let mut p: *mut EcsPoly = ecs_field_w_size(
            &raw mut it,
            ::core::mem::size_of::<EcsPoly>() as size_t,
            0 as int8_t,
        ) as *mut EcsPoly;
        (*result).bytes_systems
            += it.count * ::core::mem::size_of::<ecs_system_t>() as int32_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = it.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut s: *mut ecs_system_t = (*p.offset(i as isize)).poly
                as *mut ecs_system_t;
            if !s.is_null() {
                if !(*s).name.is_null() {
                    (*result).bytes_systems = ((*result).bytes_systems
                        as ::core::ffi::c_int
                        + (strlen((*s).name) as ecs_size_t + 1 as ecs_size_t)
                            as ::core::ffi::c_int) as ecs_size_t;
                }
            }
            i += 1;
        }
    }
}
unsafe extern "C" fn flecs_pipeline_memory_get(
    mut world: *const ecs_world_t,
    mut result: *mut ecs_misc_memory_t,
) {
    let mut it: ecs_iter_t = ecs_each_id(world, FLECS_IDEcsPipelineID_ as ecs_id_t);
    while ecs_each_next(&raw mut it) {
        let mut p: *mut EcsPipeline = ecs_field_w_size(
            &raw mut it,
            ::core::mem::size_of::<EcsPipeline>() as size_t,
            0 as int8_t,
        ) as *mut EcsPipeline;
        (*result).bytes_pipelines
            += it.count * ::core::mem::size_of::<ecs_pipeline_state_t>() as int32_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = it.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut ps: *mut ecs_pipeline_state_t = (*p.offset(i as isize)).state;
            if !ps.is_null() {
                (*result).bytes_pipelines
                    += ecs_vec_size(&raw mut (*ps).ops)
                        * ::core::mem::size_of::<ecs_pipeline_op_t>() as int32_t;
                (*result).bytes_pipelines
                    += ecs_vec_size(&raw mut (*ps).systems)
                        * ::core::mem::size_of::<ecs_entity_t>() as int32_t;
            }
            i += 1;
        }
    }
}
unsafe extern "C" fn flecs_reflection_memory_get(
    mut world: *const ecs_world_t,
    mut result: *mut ecs_misc_memory_t,
) {
    let mut it: ecs_iter_t = ecs_each_id(world, FLECS_IDEcsStructID_ as ecs_id_t);
    while ecs_each_next(&raw mut it) {
        let mut s: *mut EcsStruct = ecs_field_w_size(
            &raw mut it,
            ::core::mem::size_of::<EcsStruct>() as size_t,
            0 as int8_t,
        ) as *mut EcsStruct;
        let mut i: int32_t = 0;
        let mut count: int32_t = it.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            (*result).bytes_reflection
                += ecs_vec_size(&raw mut (*s.offset(i as isize)).members)
                    * ::core::mem::size_of::<ecs_member_t>() as int32_t;
            let mut m: int32_t = 0;
            let mut mcount: int32_t = ecs_vec_count(
                &raw mut (*s.offset(i as isize)).members,
            );
            let mut members: *mut ecs_member_t = ecs_vec_first(
                &raw mut (*s.offset(i as isize)).members,
            ) as *mut ecs_member_t;
            m = 0 as ::core::ffi::c_int as int32_t;
            while m < mcount {
                let mut member: *mut ecs_member_t = members.offset(m as isize)
                    as *mut ecs_member_t;
                if !(*member).name.is_null() {
                    (*result).bytes_reflection = ((*result).bytes_reflection
                        as ::core::ffi::c_int
                        + (strlen((*member).name) as ecs_size_t + 1 as ecs_size_t)
                            as ::core::ffi::c_int) as ecs_size_t;
                }
                m += 1;
            }
            i += 1;
        }
    }
    let mut it_0: ecs_iter_t = ecs_each_id(world, FLECS_IDEcsConstantsID_ as ecs_id_t);
    while ecs_each_next(&raw mut it_0) {
        let mut c: *mut EcsConstants = ecs_field_w_size(
            &raw mut it_0,
            ::core::mem::size_of::<EcsConstants>() as size_t,
            0 as int8_t,
        ) as *mut EcsConstants;
        let mut i_0: int32_t = 0;
        let mut count_0: int32_t = it_0.count;
        i_0 = 0 as ::core::ffi::c_int as int32_t;
        while i_0 < count_0 {
            if !(*c.offset(i_0 as isize)).constants.is_null() {
                (*result).bytes_reflection
                    += ::core::mem::size_of::<ecs_map_t>() as ecs_size_t;
                (*result).bytes_reflection
                    += flecs_map_memory_get(
                        (*c.offset(i_0 as isize)).constants,
                        ::core::mem::size_of::<ecs_enum_constant_t>() as ecs_size_t,
                    );
                (*result).bytes_reflection
                    += ecs_vec_size(&raw mut (*c.offset(i_0 as isize)).ordered_constants)
                        * ::core::mem::size_of::<ecs_enum_constant_t>() as int32_t;
                let mut mit: ecs_map_iter_t = ecs_map_iter(
                    (*c.offset(i_0 as isize)).constants,
                );
                while ecs_map_next(&raw mut mit) {
                    let mut constant: *mut ecs_enum_constant_t = *mit
                        .res
                        .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                        as *mut ::core::ffi::c_void as *mut ecs_enum_constant_t;
                    if !(*constant).name.is_null() {
                        (*result).bytes_reflection = ((*result).bytes_reflection
                            as ::core::ffi::c_int
                            + (strlen((*constant).name) as ecs_size_t + 1 as ecs_size_t)
                                as ::core::ffi::c_int) as ecs_size_t;
                    }
                }
            }
            i_0 += 1;
        }
    }
    let mut it_1: ecs_iter_t = ecs_each_id(
        world,
        FLECS_IDEcsTypeSerializerID_ as ecs_id_t,
    );
    while ecs_each_next(&raw mut it_1) {
        let mut s_0: *mut EcsTypeSerializer = ecs_field_w_size(
            &raw mut it_1,
            ::core::mem::size_of::<EcsTypeSerializer>() as size_t,
            0 as int8_t,
        ) as *mut EcsTypeSerializer;
        let mut i_1: int32_t = 0;
        let mut count_1: int32_t = it_1.count;
        i_1 = 0 as ::core::ffi::c_int as int32_t;
        while i_1 < count_1 {
            let mut o: int32_t = 0;
            let mut ocount: int32_t = ecs_vec_count(
                &raw mut (*s_0.offset(i_1 as isize)).ops,
            );
            let mut ops: *mut ecs_meta_op_t = ecs_vec_first(
                &raw mut (*s_0.offset(i_1 as isize)).ops,
            ) as *mut ecs_meta_op_t;
            (*result).bytes_reflection
                += ecs_vec_size(&raw mut (*s_0.offset(i_1 as isize)).ops)
                    * ::core::mem::size_of::<ecs_meta_op_t>() as int32_t;
            o = 0 as ::core::ffi::c_int as int32_t;
            while o < ocount {
                let mut op: *mut ecs_meta_op_t = ops.offset(o as isize)
                    as *mut ecs_meta_op_t;
                if !(*op).name.is_null() {
                    (*result).bytes_reflection = ((*result).bytes_reflection
                        as ::core::ffi::c_int
                        + (strlen((*op).name) as ecs_size_t + 1 as ecs_size_t)
                            as ::core::ffi::c_int) as ecs_size_t;
                }
                if (*op).kind as ::core::ffi::c_uint
                    == EcsOpPushStruct as ::core::ffi::c_int as ::core::ffi::c_uint
                    && !(*op).is.members.is_null()
                {
                    (*result).bytes_reflection
                        += ::core::mem::size_of::<ecs_hashmap_t>() as ecs_size_t;
                    (*result).bytes_reflection
                        += flecs_hashmap_memory_get((*op).is.members);
                }
                o += 1;
            }
            i_1 += 1;
        }
    }
}
unsafe extern "C" fn flecs_stats_memory_get(
    mut world: *const ecs_world_t,
    mut result: *mut ecs_misc_memory_t,
) {
    let mut periods: [ecs_entity_t; 5] = [
        EcsPeriod1s,
        EcsPeriod1m,
        EcsPeriod1h,
        EcsPeriod1d,
        EcsPeriod1w,
    ];
    let mut p: int32_t = 0;
    let mut period_count: int32_t = 5 as int32_t;
    (*result).bytes_stats
        += (::core::mem::size_of::<ecs_world_stats_t>() as ecs_size_t
            * ecs_count_id(
                world,
                ECS_PAIR
                    | (FLECS_IDEcsWorldStatsID_ << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            ) as ecs_size_t) as int32_t;
    p = 0 as ::core::ffi::c_int as int32_t;
    while p < period_count {
        let mut it: ecs_iter_t = ecs_each_id(
            world,
            ECS_PAIR
                | (FLECS_IDEcsSystemStatsID_ << 32 as ::core::ffi::c_int)
                    .wrapping_add(periods[p as usize] as uint32_t as ecs_id_t),
        );
        while ecs_each_next(&raw mut it) {
            let mut ss: *mut EcsSystemStats = ecs_field_w_size(
                &raw mut it,
                ::core::mem::size_of::<EcsSystemStats>() as size_t,
                0 as int8_t,
            ) as *mut EcsSystemStats;
            let mut i: int32_t = 0;
            let mut count: int32_t = it.count;
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                (*result).bytes_stats
                    += flecs_map_memory_get(
                        &raw mut (*ss.offset(i as isize)).stats,
                        ::core::mem::size_of::<ecs_system_stats_t>() as ecs_size_t,
                    );
                i += 1;
            }
        }
        p += 1;
    }
    p = 0 as ::core::ffi::c_int as int32_t;
    while p < period_count {
        let mut it_0: ecs_iter_t = ecs_each_id(
            world,
            ECS_PAIR
                | (FLECS_IDEcsPipelineStatsID_ << 32 as ::core::ffi::c_int)
                    .wrapping_add(periods[p as usize] as uint32_t as ecs_id_t),
        );
        while ecs_each_next(&raw mut it_0) {
            let mut ps: *mut EcsPipelineStats = ecs_field_w_size(
                &raw mut it_0,
                ::core::mem::size_of::<EcsPipelineStats>() as size_t,
                0 as int8_t,
            ) as *mut EcsPipelineStats;
            let mut i_0: int32_t = 0;
            let mut count_0: int32_t = it_0.count;
            i_0 = 0 as ::core::ffi::c_int as int32_t;
            while i_0 < count_0 {
                (*result).bytes_stats
                    += flecs_map_memory_get(
                        &raw mut (*ps.offset(i_0 as isize)).stats,
                        ::core::mem::size_of::<ecs_pipeline_stats_t>() as ecs_size_t,
                    );
                let mut pit: ecs_map_iter_t = ecs_map_iter(
                    &raw mut (*ps.offset(i_0 as isize)).stats,
                );
                while ecs_map_next(&raw mut pit) {
                    let mut stats: *mut ecs_pipeline_stats_t = *pit
                        .res
                        .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                        as *mut ::core::ffi::c_void as *mut ecs_pipeline_stats_t;
                    (*result).bytes_stats
                        += ecs_vec_size(&raw mut (*stats).systems)
                            * ::core::mem::size_of::<ecs_entity_t>() as int32_t;
                    (*result).bytes_stats
                        += ecs_vec_size(&raw mut (*stats).sync_points)
                            * ::core::mem::size_of::<ecs_sync_stats_t>() as int32_t;
                }
                i_0 += 1;
            }
        }
        p += 1;
    }
}
unsafe extern "C" fn flecs_http_memory_get(
    mut srv: *mut ecs_http_server_t,
    mut result: *mut ecs_misc_memory_t,
) {
    (*result).bytes_rest += ::core::mem::size_of::<ecs_http_server_t>() as ecs_size_t;
    (*result).bytes_rest
        += flecs_sparse_memory_get(
            &raw mut (*srv).connections,
            ::core::mem::size_of::<ecs_http_connection_impl_t>() as ecs_size_t,
        );
    (*result).bytes_rest += flecs_hashmap_memory_get(&raw mut (*srv).request_cache);
    let mut it: flecs_hashmap_iter_t = flecs_hashmap_iter(&raw mut (*srv).request_cache);
    let mut key: *mut ecs_http_request_key_t = ::core::ptr::null_mut::<
        ecs_http_request_key_t,
    >();
    let mut entry: *mut ecs_http_request_entry_t = ::core::ptr::null_mut::<
        ecs_http_request_entry_t,
    >();
    loop {
        entry = flecs_hashmap_next_(
            &raw mut it,
            ::core::mem::size_of::<ecs_http_request_key_t>() as ecs_size_t,
            &raw mut key as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<ecs_http_request_entry_t>() as ecs_size_t,
        ) as *mut ecs_http_request_entry_t;
        if entry.is_null() {
            break;
        }
        (*result).bytes_rest += (*key).count;
        if !(*entry).content.is_null() {
            (*result).bytes_rest += strlen((*entry).content) as ecs_size_t;
        }
    };
}
unsafe extern "C" fn flecs_rest_memory_get(
    mut world: *const ecs_world_t,
    mut result: *mut ecs_misc_memory_t,
) {
    let mut it: ecs_iter_t = ecs_each_id(world, FLECS_IDEcsRestID_ as ecs_id_t);
    while ecs_each_next(&raw mut it) {
        let mut r: *mut EcsRest = ecs_field_w_size(
            &raw mut it,
            ::core::mem::size_of::<EcsRest>() as size_t,
            0 as int8_t,
        ) as *mut EcsRest;
        let mut i: int32_t = 0;
        let mut count: int32_t = it.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            if !(*r.offset(i as isize)).impl_0.is_null() {
                (*result).bytes_rest
                    += ::core::mem::size_of::<ecs_rest_ctx_t>() as ecs_size_t;
                flecs_http_memory_get((*(*r.offset(i as isize)).impl_0).srv, result);
            }
            i += 1;
        }
    }
}
unsafe extern "C" fn flecs_tree_spawner_memory_get(
    mut world: *const ecs_world_t,
    mut result: *mut ecs_misc_memory_t,
) {
    let mut it: ecs_iter_t = ecs_each_id(world, FLECS_IDEcsTreeSpawnerID_ as ecs_id_t);
    while ecs_each_next(&raw mut it) {
        let mut i: int32_t = 0 as int32_t;
        while i < it.count {
            let mut t: *mut EcsTreeSpawner = ecs_field_at_w_size(
                &raw mut it,
                ::core::mem::size_of::<EcsTreeSpawner>() as size_t,
                0 as int8_t,
                i,
            ) as *mut EcsTreeSpawner;
            let mut depth: int32_t = 0 as int32_t;
            while depth < FLECS_TREE_SPAWNER_DEPTH_CACHE_SIZE as int32_t {
                (*result).bytes_tree_spawner
                    += ecs_vec_size(
                        &raw mut (*(&raw mut (*t).data as *mut ecs_tree_spawner_t)
                            .offset(depth as isize))
                            .children,
                    ) * ::core::mem::size_of::<ecs_tree_spawner_child_t>() as int32_t;
                depth += 1;
            }
            i += 1;
        }
    }
    (*result).bytes_tree_spawner
        += ecs_vec_size(&raw const (*world).allocators.tree_spawner)
            * ::core::mem::size_of::<ecs_entity_t>() as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_misc_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_misc_memory_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1118 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1118 as ::core::ffi::c_uint,
                b"ecs_misc_memory_t ecs_misc_memory_get(const ecs_world_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut result: ecs_misc_memory_t = ecs_misc_memory_t {
        bytes_world: 0 as ecs_size_t,
        bytes_observers: 0,
        bytes_systems: 0,
        bytes_pipelines: 0,
        bytes_table_lookup: 0,
        bytes_component_record_lookup: 0,
        bytes_locked_components: 0,
        bytes_type_info: 0,
        bytes_commands: 0,
        bytes_component_ids: 0,
        bytes_reflection: 0,
        bytes_tree_spawner: 0,
        bytes_prefab_child_indices: 0,
        bytes_stats: 0,
        bytes_rest: 0,
    };
    let mut stage_count: int32_t = (*world).stage_count;
    let mut stages: *mut *mut ecs_stage_t = (*world).stages;
    result.bytes_world = ::core::mem::size_of::<ecs_world_t>() as ecs_size_t
        + ::core::mem::size_of::<ecs_stage_t>() as ecs_size_t * stage_count as ecs_size_t
        + ::core::mem::size_of::<*mut ecs_stage_t>() as ecs_size_t
            * stage_count as ecs_size_t;
    result.bytes_world
        += ecs_vec_size(&raw const (*world).fini_actions)
            * ::core::mem::size_of::<ecs_action_elem_t>() as int32_t;
    let mut i: int32_t = 0 as int32_t;
    while i < stage_count {
        result.bytes_world
            += ecs_vec_size(&raw mut (**stages.offset(i as isize)).post_frame_actions)
                * ::core::mem::size_of::<ecs_action_elem_t>() as int32_t;
        i += 1;
    }
    result.bytes_observers = flecs_observers_memory_get(world);
    result.bytes_observers += flecs_observer_index_memory_get(world);
    flecs_system_memory_get(world, &raw mut result);
    flecs_pipeline_memory_get(world, &raw mut result);
    flecs_reflection_memory_get(world, &raw mut result);
    flecs_stats_memory_get(world, &raw mut result);
    flecs_rest_memory_get(world, &raw mut result);
    flecs_tree_spawner_memory_get(world, &raw mut result);
    result.bytes_prefab_child_indices = flecs_map_memory_get(
        &raw const (*world).prefab_child_indices,
        0 as ecs_size_t,
    );
    result.bytes_component_ids
        += ecs_vec_size(&raw const (*world).component_ids)
            * ::core::mem::size_of::<ecs_entity_t>() as int32_t;
    result.bytes_table_lookup
        += flecs_hashmap_memory_get(&raw const (*world).store.table_map);
    result.bytes_component_record_lookup = (result.bytes_component_record_lookup
        as ::core::ffi::c_int
        + (FLECS_HI_ID_RECORD_ID as ecs_size_t
            * ::core::mem::size_of::<*mut ecs_component_record_t>() as ecs_size_t)
            as ::core::ffi::c_int) as ecs_size_t;
    result.bytes_component_record_lookup
        += flecs_map_memory_get(&raw const (*world).id_index_hi, 0 as ecs_size_t);
    result.bytes_type_info
        += flecs_map_memory_get(
            &raw const (*world).type_info,
            ::core::mem::size_of::<ecs_type_info_t>() as ecs_size_t,
        );
    let mut i_0: int32_t = 0 as int32_t;
    while i_0 < stage_count {
        let mut stage: *mut ecs_stage_t = *stages.offset(i_0 as isize);
        let mut cmd: *mut ecs_commands_t = &raw mut (*stage).cmd_root;
        while !cmd.is_null() {
            if cmd != &raw mut (*stage).cmd_root {
                result.bytes_commands
                    += ::core::mem::size_of::<ecs_commands_t>() as ecs_size_t;
            }
            result.bytes_commands
                += ecs_vec_size(&raw mut (*cmd).queue)
                    * ::core::mem::size_of::<ecs_cmd_t>() as int32_t;
            let mut entries: *mut ecs_sparse_t = &raw mut (*cmd).entries;
            result.bytes_commands
                += flecs_sparse_memory_get(
                    entries,
                    ::core::mem::size_of::<ecs_cmd_entry_t>() as ecs_size_t,
                );
            result.bytes_commands += flecs_stack_memory_get(&raw mut (*cmd).stack);
            cmd = (*cmd).next as *mut ecs_commands_t;
        }
        i_0 += 1;
    }
    result.bytes_locked_components
        += flecs_map_memory_get(&raw const (*world).locked_components, 0 as ecs_size_t);
    result.bytes_locked_components
        += flecs_map_memory_get(&raw const (*world).locked_entities, 0 as ecs_size_t);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_allocator_memory_get(
    mut world: *const ecs_world_t,
) -> ecs_allocator_memory_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1208 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1208 as ::core::ffi::c_uint,
                b"ecs_allocator_memory_t ecs_allocator_memory_get(const ecs_world_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_allocator_memory_t = ecs_allocator_memory_t {
        bytes_component_record: 0 as ecs_size_t,
        bytes_pair_record: 0,
        bytes_sparse_chunk: 0,
        bytes_allocator: 0,
        bytes_stack_allocator: 0,
        bytes_cmd_entry_chunk: 0,
        bytes_query_impl: 0,
        bytes_query_cache: 0,
        bytes_misc: 0,
    };
    result.bytes_component_record = flecs_ballocator_memory_get(
        &raw const (*world).allocators.component_record,
    );
    result.bytes_pair_record = flecs_ballocator_memory_get(
        &raw const (*world).allocators.pair_record,
    );
    result.bytes_sparse_chunk = flecs_ballocator_memory_get(
        &raw const (*world).allocators.sparse_chunk,
    );
    result.bytes_allocator = flecs_allocator_memory_get(&raw const (*world).allocator);
    result.bytes_misc
        += ecs_vec_size(&raw const (*world).store.records)
            * ::core::mem::size_of::<ecs_table_record_t>() as int32_t;
    result.bytes_misc
        += ecs_vec_size(&raw const (*world).store.marked_ids)
            * ::core::mem::size_of::<ecs_marked_id_t>() as int32_t;
    result.bytes_misc
        += ecs_vec_size(&raw const (*world).store.deleted_components)
            * ::core::mem::size_of::<ecs_entity_t>() as int32_t;
    let mut i: int32_t = 0;
    let mut stage_count: int32_t = (*world).stage_count;
    let mut stages: *mut *mut ecs_stage_t = (*world).stages;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < stage_count {
        let mut stage: *mut ecs_stage_t = *stages.offset(i as isize);
        result.bytes_allocator
            += flecs_allocator_memory_get(&raw mut (*stage).allocator);
        result.bytes_cmd_entry_chunk
            += flecs_ballocator_memory_get(&raw mut (*stage).allocators.cmd_entry_chunk);
        result.bytes_query_impl
            += flecs_ballocator_memory_get(&raw mut (*stage).allocators.query_impl);
        result.bytes_query_cache
            += flecs_ballocator_memory_get(&raw mut (*stage).allocators.query_cache);
        result.bytes_misc
            += ecs_vec_size(&raw mut (*stage).variables)
                * ::core::mem::size_of::<ecs_query_var_t>() as int32_t;
        result.bytes_misc
            += ecs_vec_size(&raw mut (*stage).operations)
                * ::core::mem::size_of::<ecs_query_op_t>() as int32_t;
        result.bytes_stack_allocator
            += flecs_stack_memory_get(&raw mut (*stage).allocators.iter_stack);
        i += 1;
    }
    return result;
}
unsafe extern "C" fn flecs_world_memory_serialize(
    mut s: *const ecs_serializer_t,
    mut ptr: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut world: *const ecs_world_t = (*s).world;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1260 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1260 as ::core::ffi::c_uint,
                b"int flecs_world_memory_serialize(const ecs_serializer_t *, const void *)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1260 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1260 as ::core::ffi::c_uint,
                b"int flecs_world_memory_serialize(const ecs_serializer_t *, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut value: EcsWorldMemory = EcsWorldMemory {
        entities: ecs_entities_memory_t {
            alive_count: 0,
            not_alive_count: 0,
            bytes_entity_index: 0,
            bytes_names: 0,
            bytes_doc_strings: 0,
        },
        components: ecs_component_memory_t {
            instances: 0,
            bytes_table_components: 0,
            bytes_table_components_unused: 0,
            bytes_toggle_bitsets: 0,
            bytes_sparse_components: 0,
        },
        component_index: ecs_component_index_memory_t {
            count: 0,
            bytes_component_record: 0,
            bytes_table_cache: 0,
            bytes_name_index: 0,
            bytes_ordered_children: 0,
            bytes_reachable_cache: 0,
        },
        queries: ecs_query_memory_t {
            count: 0,
            cached_count: 0,
            bytes_query: 0,
            bytes_cache: 0,
            bytes_group_by: 0,
            bytes_order_by: 0,
            bytes_plan: 0,
            bytes_terms: 0,
            bytes_misc: 0,
        },
        tables: ecs_table_memory_t {
            count: 0,
            empty_count: 0,
            column_count: 0,
            bytes_table: 0,
            bytes_type: 0,
            bytes_entities: 0,
            bytes_overrides: 0,
            bytes_column_map: 0,
            bytes_component_map: 0,
            bytes_dirty_state: 0,
            bytes_edges: 0,
        },
        table_histogram: ecs_table_histogram_t {
            entity_counts: [0; 14],
        },
        misc: ecs_misc_memory_t {
            bytes_world: 0,
            bytes_observers: 0,
            bytes_systems: 0,
            bytes_pipelines: 0,
            bytes_table_lookup: 0,
            bytes_component_record_lookup: 0,
            bytes_locked_components: 0,
            bytes_type_info: 0,
            bytes_commands: 0,
            bytes_component_ids: 0,
            bytes_reflection: 0,
            bytes_tree_spawner: 0,
            bytes_prefab_child_indices: 0,
            bytes_stats: 0,
            bytes_rest: 0,
        },
        allocators: ecs_allocator_memory_t {
            bytes_component_record: 0,
            bytes_pair_record: 0,
            bytes_sparse_chunk: 0,
            bytes_allocator: 0,
            bytes_stack_allocator: 0,
            bytes_cmd_entry_chunk: 0,
            bytes_query_impl: 0,
            bytes_query_cache: 0,
            bytes_misc: 0,
        },
        collection_time: 0.,
    };
    memset(
        &raw mut value as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<EcsWorldMemory>() as ecs_size_t as size_t,
    );
    let mut t: ecs_time_t = ecs_time_t {
        sec: 0 as uint32_t,
        nanosec: 0,
    };
    ecs_time_measure(&raw mut t);
    value.entities = ecs_entity_memory_get(world);
    value.components = ecs_component_memory_get(world);
    value.component_index = ecs_component_index_memory_get(world);
    value.queries = ecs_queries_memory_get(world);
    value.tables = ecs_tables_memory_get(world);
    value.table_histogram = ecs_table_histogram_get(world);
    value.misc = ecs_misc_memory_get(world);
    value.allocators = ecs_allocator_memory_get(world);
    value.collection_time = ecs_time_measure(&raw mut t);
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"entities\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_entities_memory_tID_,
        &raw mut value.entities as *const ::core::ffi::c_void,
    );
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"components\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_component_memory_tID_,
        &raw mut value.components as *const ::core::ffi::c_void,
    );
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"component_index\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_component_index_memory_tID_,
        &raw mut value.component_index as *const ::core::ffi::c_void,
    );
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"queries\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_query_memory_tID_,
        &raw mut value.queries as *const ::core::ffi::c_void,
    );
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"tables\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_table_memory_tID_,
        &raw mut value.tables as *const ::core::ffi::c_void,
    );
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"table_histogram\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_table_histogram_tID_,
        &raw mut value.table_histogram as *const ::core::ffi::c_void,
    );
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"misc\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_misc_memory_tID_,
        &raw mut value.misc as *const ::core::ffi::c_void,
    );
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"allocators\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_allocator_memory_tID_,
        &raw mut value.allocators as *const ::core::ffi::c_void,
    );
    (*s)
        .member
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        b"collection_time\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*s)
        .value
        .expect(
            "non-null function pointer",
        )(
        s as *const ecs_serializer_t,
        FLECS_IDecs_f64_tID_,
        &raw mut value.collection_time as *const ::core::ffi::c_void,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stats_memory_register_reflection(
    mut world: *mut ecs_world_t,
) {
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
    edesc.id = FLECS_IDEcsWorldMemoryID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsWorldMemory\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsWorldMemory\0" as *const u8 as *const ::core::ffi::c_char;
    desc.entity = ecs_entity_init(world, &raw mut edesc);
    desc.type_0.size = ::core::mem::size_of::<EcsWorldMemory>() as ecs_size_t;
    desc.type_0.alignment = ::core::mem::align_of::<EcsWorldMemory>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsWorldMemoryID_ = ecs_component_init(world, &raw mut desc);
    if !(FLECS_IDEcsWorldMemoryID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsWorldMemory) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1306 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsWorldMemory\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if FLECS_IDEcsWorldMemoryID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsWorldMemoryID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1306 as ::core::ffi::c_uint,
                b"void flecs_stats_memory_register_reflection(ecs_world_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut unit: ecs_entity_t = 0 as ecs_entity_t;
    unit = EcsBytes;
    let mut fresh0: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"entity_index_memory_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh1: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh0),
        members: [
            ecs_member_t {
                name: b"alive_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"not_alive_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"bytes_entity_index\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_names\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_doc_strings\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
    FLECS_IDecs_entities_memory_tID_ = ecs_struct_init(world, &raw mut fresh1);
    let mut fresh2: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"component_memory_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh3: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh2),
        members: [
            ecs_member_t {
                name: b"instances\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"bytes_table_components\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_table_components_unused\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_toggle_bitsets\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_sparse_components\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
    FLECS_IDecs_component_memory_tID_ = ecs_struct_init(world, &raw mut fresh3);
    let mut fresh4: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"component_index_memory_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh5: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh4),
        members: [
            ecs_member_t {
                name: b"count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"bytes_component_record\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_table_cache\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_name_index\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_ordered_children\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_reachable_cache\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
    FLECS_IDecs_component_index_memory_tID_ = ecs_struct_init(world, &raw mut fresh5);
    let mut fresh6: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"query_memory_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh7: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh6),
        members: [
            ecs_member_t {
                name: b"count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"cached_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"bytes_query\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_cache\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_group_by\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_order_by\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_plan\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_terms\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_misc\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
    FLECS_IDecs_query_memory_tID_ = ecs_struct_init(world, &raw mut fresh7);
    let mut fresh8: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"table_memory_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh9: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh8),
        members: [
            ecs_member_t {
                name: b"count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"empty_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"column_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"bytes_table\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_type\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_entities\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_overrides\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_column_map\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_component_map\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_dirty_state\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_edges\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
    FLECS_IDecs_table_memory_tID_ = ecs_struct_init(world, &raw mut fresh9);
    let mut fresh10: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"table_histogram_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh11: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh10),
        members: [
            ecs_member_t {
                name: b"entity_counts\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 14 as int32_t,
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
    FLECS_IDecs_table_histogram_tID_ = ecs_struct_init(world, &raw mut fresh11);
    let mut fresh12: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"misc_memory_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh13: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh12),
        members: [
            ecs_member_t {
                name: b"bytes_world\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_observers\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_systems\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_pipelines\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_table_lookup\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_component_record_lookup\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_locked_components\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_type_info\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_commands\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_component_ids\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_reflection\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_tree_spawner\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_prefab_child_indices\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_stats\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_rest\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
    FLECS_IDecs_misc_memory_tID_ = ecs_struct_init(world, &raw mut fresh13);
    let mut fresh14: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"allocator_memory_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh15: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh14),
        members: [
            ecs_member_t {
                name: b"bytes_component_record\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_pair_record\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_sparse_chunk\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_allocator\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_stack_allocator\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_cmd_entry_chunk\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_query_impl\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_query_cache\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
                name: b"bytes_misc\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
                count: 0,
                offset: 0,
                unit: unit,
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
    FLECS_IDecs_allocator_memory_tID_ = ecs_struct_init(world, &raw mut fresh15);
    let mut fresh16: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: 0,
        members: [
            ecs_member_t {
                name: b"entities\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entities_memory_tID_,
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
                name: b"components\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_component_memory_tID_,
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
                name: b"component_index\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_component_index_memory_tID_,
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
                name: b"queries\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_query_memory_tID_,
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
                name: b"tables\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_table_memory_tID_,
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
                name: b"table_histogram\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_table_histogram_tID_,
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
                name: b"misc\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_misc_memory_tID_,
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
                name: b"allocators\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_allocator_memory_tID_,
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
                name: b"collection_time\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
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
    let mut world_memory_struct: ecs_entity_t = ecs_struct_init(world, &raw mut fresh16);
    let mut fresh17: ecs_opaque_desc_t = ecs_opaque_desc_t {
        entity: FLECS_IDEcsWorldMemoryID_,
        type_0: EcsOpaque {
            as_type: world_memory_struct,
            serialize: Some(
                flecs_world_memory_serialize
                    as unsafe extern "C" fn(
                        *const ecs_serializer_t,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            serialize_member: None,
            serialize_element: None,
            assign_bool: None,
            assign_char: None,
            assign_int: None,
            assign_uint: None,
            assign_float: None,
            assign_string: None,
            assign_entity: None,
            assign_id: None,
            assign_null: None,
            clear: None,
            ensure_element: None,
            ensure_member: None,
            count: None,
            resize: None,
        },
    };
    ecs_opaque_init(world, &raw mut fresh17);
}
unsafe extern "C" fn flecs_get_memory_total(
    mut world: *const ecs_world_t,
    mut ptr: *const ::core::ffi::c_void,
    mut type_0: ecs_entity_t,
) -> ecs_size_t {
    if type_0 == 0 {
        ecs_log_(
            -(2 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1457 as int32_t,
            b"import flecs.stats module before calling ecs_memory_get\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as ecs_size_t;
    }
    let mut result: ecs_size_t = 0 as ecs_size_t;
    let mut s: *const EcsTypeSerializer = ecs_get_id(
        world,
        type_0,
        FLECS_IDEcsTypeSerializerID_ as ecs_id_t,
    ) as *const EcsTypeSerializer;
    let mut ops: *mut ecs_meta_op_t = ecs_vec_first(&raw const (*s).ops)
        as *mut ecs_meta_op_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*s).ops);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut op: *mut ecs_meta_op_t = ops.offset(i as isize) as *mut ecs_meta_op_t;
        if !(*op).name.is_null() {
            if strncmp(
                (*op).name,
                b"bytes_\0" as *const u8 as *const ::core::ffi::c_char,
                6 as ::core::ffi::c_int as size_t,
            ) == 0
            {
                result
                    += *((ptr as uintptr_t).wrapping_add((*op).offset as uintptr_t)
                        as *mut ::core::ffi::c_void as *mut ecs_size_t);
            }
        }
        i += 1;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_memory_get(mut world: *const ecs_world_t) -> ecs_size_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1487 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1487 as ::core::ffi::c_uint,
                b"ecs_size_t ecs_memory_get(const ecs_world_t *)\0" as *const u8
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
            b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1487 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/stats/memory.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1487 as ::core::ffi::c_uint,
                b"ecs_size_t ecs_memory_get(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entities: ecs_entities_memory_t = ecs_entities_memory_t {
        alive_count: 0 as int32_t,
        not_alive_count: 0,
        bytes_entity_index: 0,
        bytes_names: 0,
        bytes_doc_strings: 0,
    };
    let mut component: ecs_component_memory_t = ecs_component_memory_t {
        instances: 0 as int32_t,
        bytes_table_components: 0,
        bytes_table_components_unused: 0,
        bytes_toggle_bitsets: 0,
        bytes_sparse_components: 0,
    };
    let mut component_index: ecs_component_index_memory_t = ecs_component_index_memory_t {
        count: 0 as int32_t,
        bytes_component_record: 0,
        bytes_table_cache: 0,
        bytes_name_index: 0,
        bytes_ordered_children: 0,
        bytes_reachable_cache: 0,
    };
    let mut query: ecs_query_memory_t = ecs_query_memory_t {
        count: 0 as int32_t,
        cached_count: 0,
        bytes_query: 0,
        bytes_cache: 0,
        bytes_group_by: 0,
        bytes_order_by: 0,
        bytes_plan: 0,
        bytes_terms: 0,
        bytes_misc: 0,
    };
    let mut table: ecs_table_memory_t = ecs_table_memory_t {
        count: 0 as int32_t,
        empty_count: 0,
        column_count: 0,
        bytes_table: 0,
        bytes_type: 0,
        bytes_entities: 0,
        bytes_overrides: 0,
        bytes_column_map: 0,
        bytes_component_map: 0,
        bytes_dirty_state: 0,
        bytes_edges: 0,
    };
    let mut misc: ecs_misc_memory_t = ecs_misc_memory_t {
        bytes_world: 0 as ecs_size_t,
        bytes_observers: 0,
        bytes_systems: 0,
        bytes_pipelines: 0,
        bytes_table_lookup: 0,
        bytes_component_record_lookup: 0,
        bytes_locked_components: 0,
        bytes_type_info: 0,
        bytes_commands: 0,
        bytes_component_ids: 0,
        bytes_reflection: 0,
        bytes_tree_spawner: 0,
        bytes_prefab_child_indices: 0,
        bytes_stats: 0,
        bytes_rest: 0,
    };
    let mut allocator: ecs_allocator_memory_t = ecs_allocator_memory_t {
        bytes_component_record: 0 as ecs_size_t,
        bytes_pair_record: 0,
        bytes_sparse_chunk: 0,
        bytes_allocator: 0,
        bytes_stack_allocator: 0,
        bytes_cmd_entry_chunk: 0,
        bytes_query_impl: 0,
        bytes_query_cache: 0,
        bytes_misc: 0,
    };
    entities = ecs_entity_memory_get(world);
    component = ecs_component_memory_get(world);
    component_index = ecs_component_index_memory_get(world);
    query = ecs_queries_memory_get(world);
    table = ecs_tables_memory_get(world);
    misc = ecs_misc_memory_get(world);
    allocator = ecs_allocator_memory_get(world);
    let mut result: ecs_size_t = 0 as ecs_size_t;
    result
        += flecs_get_memory_total(
            world,
            &raw mut entities as *const ::core::ffi::c_void,
            FLECS_IDecs_entities_memory_tID_,
        );
    result
        += flecs_get_memory_total(
            world,
            &raw mut component as *const ::core::ffi::c_void,
            FLECS_IDecs_component_memory_tID_,
        );
    result
        += flecs_get_memory_total(
            world,
            &raw mut component_index as *const ::core::ffi::c_void,
            FLECS_IDecs_component_index_memory_tID_,
        );
    result
        += flecs_get_memory_total(
            world,
            &raw mut query as *const ::core::ffi::c_void,
            FLECS_IDecs_query_memory_tID_,
        );
    result
        += flecs_get_memory_total(
            world,
            &raw mut table as *const ::core::ffi::c_void,
            FLECS_IDecs_table_memory_tID_,
        );
    result
        += flecs_get_memory_total(
            world,
            &raw mut misc as *const ::core::ffi::c_void,
            FLECS_IDecs_misc_memory_tID_,
        );
    result
        += flecs_get_memory_total(
            world,
            &raw mut allocator as *const ::core::ffi::c_void,
            FLECS_IDecs_allocator_memory_tID_,
        );
    return result;
}

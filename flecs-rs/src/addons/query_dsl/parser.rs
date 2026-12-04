use ::c2rust_bitfields;
extern "C" {
    pub type ecs_script_runtime_t;
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type ecs_script_scope_t;
    pub type ecs_script_impl_t;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strtoul(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulong;
    static mut ecs_os_api: ecs_os_api_t;
    static ECS_AUTO_OVERRIDE: ecs_id_t;
    static ECS_TOGGLE: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    static EcsThis: ecs_entity_t;
    static EcsPredEq: ecs_entity_t;
    static EcsPredMatch: ecs_entity_t;
    static EcsScopeOpen: ecs_entity_t;
    static EcsScopeClose: ecs_entity_t;
    fn ecs_get_name(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_lookup(
        world: *const ecs_world_t,
        path: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_term_ref_is_set(ref_0: *const ecs_term_ref_t) -> bool;
    fn ecs_term_is_initialized(term: *const ecs_term_t) -> bool;
    fn ecs_query_find_var(
        query: *const ecs_query_t,
        name: *const ::core::ffi::c_char,
    ) -> int32_t;
    fn ecs_iter_set_var(it: *mut ecs_iter_t, var_id: int32_t, entity: ecs_entity_t);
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
    fn ecs_parser_error_(
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        column: int64_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_term_finalize(
        world: *const ecs_world_t,
        term: *mut ecs_term_t,
        ctx: *mut ecs_query_validator_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_token_kind_str(kind: ecs_token_kind_t) -> *const ::core::ffi::c_char;
    fn flecs_token(
        parser: *mut ecs_parser_t,
        ptr: *const ::core::ffi::c_char,
        out: *mut ecs_token_t,
        is_lookahead: bool,
    ) -> *const ::core::ffi::c_char;
    fn flecs_token_restore(
        parser: *mut ecs_parser_t,
        token_cur: *const ::core::ffi::c_char,
    );
    fn flecs_scan_whitespace(
        parser: *mut ecs_parser_t,
        pos: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn flecs_parser_errpos(
        parser: *const ecs_parser_t,
        pos: *const ::core::ffi::c_char,
    ) -> int64_t;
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
pub struct ecs_query_desc_t {
    pub _canary: int32_t,
    pub terms: [ecs_term_t; 32],
    pub expr: *const ::core::ffi::c_char,
    pub cache_kind: ecs_query_cache_kind_t,
    pub flags: ecs_flags32_t,
    pub order_by_callback: ecs_order_by_action_t,
    pub order_by_table_callback: ecs_sort_table_action_t,
    pub order_by: ecs_entity_t,
    pub group_by: ecs_id_t,
    pub group_by_callback: ecs_group_by_action_t,
    pub on_group_create: ecs_group_create_action_t,
    pub on_group_delete: ecs_group_delete_action_t,
    pub group_by_ctx: *mut ::core::ffi::c_void,
    pub group_by_ctx_free: ecs_ctx_free_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub binding_ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub binding_ctx_free: ecs_ctx_free_t,
    pub entity: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_parser_t {
    pub name: *const ::core::ffi::c_char,
    pub code: *const ::core::ffi::c_char,
    pub pos: *const ::core::ffi::c_char,
    pub fixed_pos: *const ::core::ffi::c_char,
    pub stmt_pos: *const ::core::ffi::c_char,
    pub token_ends: [*const ::core::ffi::c_char; 8],
    pub token_ends_i: int32_t,
    pub expr_pos: *const ::core::ffi::c_char,
    pub expr_end: *const ::core::ffi::c_char,
    pub token_cur: *mut ::core::ffi::c_char,
    pub token_end: *mut ::core::ffi::c_char,
    pub token_keep: *mut ::core::ffi::c_char,
    pub significant_newline: bool,
    pub merge_variable_members: bool,
    pub async_scope: bool,
    pub scope_depth: int16_t,
    pub expr_depth: int16_t,
    pub elem_depth: int16_t,
    pub world: *mut ecs_world_t,
    pub script: *mut ecs_script_impl_t,
    pub scope: *mut ecs_script_scope_t,
    pub term: *mut ecs_term_t,
    pub extra_oper: ecs_oper_kind_t,
    pub extra_args: *mut ecs_term_ref_t,
}
pub type ecs_token_kind_t = ::core::ffi::c_uint;
pub const EcsTokLast: ecs_token_kind_t = 166;
pub const EcsTokKeywordScript: ecs_token_kind_t = 165;
pub const EcsTokKeywordWhile: ecs_token_kind_t = 164;
pub const EcsTokKeywordAsync: ecs_token_kind_t = 163;
pub const EcsTokKeywordContinue: ecs_token_kind_t = 162;
pub const EcsTokKeywordCatch: ecs_token_kind_t = 161;
pub const EcsTokKeywordTry: ecs_token_kind_t = 160;
pub const EcsTokKeywordAwait: ecs_token_kind_t = 159;
pub const EcsTokKeywordFn: ecs_token_kind_t = 158;
pub const EcsTokKeywordInclude: ecs_token_kind_t = 157;
pub const EcsTokKeywordModule: ecs_token_kind_t = 156;
pub const EcsTokKeywordTemplate: ecs_token_kind_t = 155;
pub const EcsTokKeywordIn: ecs_token_kind_t = 154;
pub const EcsTokKeywordFor: ecs_token_kind_t = 153;
pub const EcsTokKeywordElse: ecs_token_kind_t = 152;
pub const EcsTokKeywordIf: ecs_token_kind_t = 151;
pub const EcsTokKeywordExport: ecs_token_kind_t = 150;
pub const EcsTokKeywordNew: ecs_token_kind_t = 149;
pub const EcsTokKeywordMatch: ecs_token_kind_t = 148;
pub const EcsTokKeywordConst: ecs_token_kind_t = 147;
pub const EcsTokKeywordMut: ecs_token_kind_t = 146;
pub const EcsTokKeywordProp: ecs_token_kind_t = 145;
pub const EcsTokKeywordUsing: ecs_token_kind_t = 144;
pub const EcsTokKeywordWith: ecs_token_kind_t = 143;
pub const EcsTokNumber: ecs_token_kind_t = 142;
pub const EcsTokString: ecs_token_kind_t = 141;
pub const EcsTokIdentifier: ecs_token_kind_t = 140;
pub const EcsTokArrow: ecs_token_kind_t = 139;
pub const EcsTokHasBracketOpen: ecs_token_kind_t = 138;
pub const EcsTokShiftRight: ecs_token_kind_t = 137;
pub const EcsTokShiftLeft: ecs_token_kind_t = 136;
pub const EcsTokRange: ecs_token_kind_t = 135;
pub const EcsTokMatch: ecs_token_kind_t = 134;
pub const EcsTokOr: ecs_token_kind_t = 133;
pub const EcsTokAnd: ecs_token_kind_t = 132;
pub const EcsTokLtEq: ecs_token_kind_t = 131;
pub const EcsTokGtEq: ecs_token_kind_t = 130;
pub const EcsTokNeq: ecs_token_kind_t = 129;
pub const EcsTokEq: ecs_token_kind_t = 128;
pub const EcsTokLt: ecs_token_kind_t = 60;
pub const EcsTokGt: ecs_token_kind_t = 62;
pub const EcsTokChar: ecs_token_kind_t = 39;
pub const EcsTokNewline: ecs_token_kind_t = 10;
pub const EcsTokAnnotation: ecs_token_kind_t = 64;
pub const EcsTokOptional: ecs_token_kind_t = 63;
pub const EcsTokNot: ecs_token_kind_t = 33;
pub const EcsTokBitwiseAnd: ecs_token_kind_t = 38;
pub const EcsTokBitwiseOr: ecs_token_kind_t = 124;
pub const EcsTokMod: ecs_token_kind_t = 37;
pub const EcsTokDiv: ecs_token_kind_t = 47;
pub const EcsTokMul: ecs_token_kind_t = 42;
pub const EcsTokSub: ecs_token_kind_t = 45;
pub const EcsTokAdd: ecs_token_kind_t = 43;
pub const EcsTokAssign: ecs_token_kind_t = 61;
pub const EcsTokColon: ecs_token_kind_t = 58;
pub const EcsTokSemiColon: ecs_token_kind_t = 59;
pub const EcsTokComma: ecs_token_kind_t = 44;
pub const EcsTokMember: ecs_token_kind_t = 46;
pub const EcsTokBracketClose: ecs_token_kind_t = 93;
pub const EcsTokBracketOpen: ecs_token_kind_t = 91;
pub const EcsTokParenClose: ecs_token_kind_t = 41;
pub const EcsTokParenOpen: ecs_token_kind_t = 40;
pub const EcsTokScopeClose: ecs_token_kind_t = 125;
pub const EcsTokScopeOpen: ecs_token_kind_t = 123;
pub const EcsTokUnknown: ecs_token_kind_t = 1;
pub const EcsTokEnd: ecs_token_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_token_t {
    pub value: *const ::core::ffi::c_char,
    pub kind: ecs_token_kind_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_tokenizer_t {
    pub count: int32_t,
    pub stack: [ecs_token_t; 32],
    pub tokens: *mut ecs_token_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_validator_ctx_t {
    pub world: *const ecs_world_t,
    pub desc: *const ecs_query_desc_t,
    pub query: *mut ecs_query_t,
    pub term: *mut ecs_term_t,
    pub term_index: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_term_parser_t {
    pub parser: *mut ecs_parser_t,
    pub pos: *const ::core::ffi::c_char,
    pub token: ecs_token_t,
}
pub const FLECS_TERM_COUNT_MAX: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const FLECS_TERM_ARG_COUNT_MAX: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_int16_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_term_next(mut p: *mut flecs_term_parser_t) -> bool {
    (*p).pos = flecs_token((*p).parser, (*p).pos, &raw mut (*p).token, false_0 != 0);
    if !(*p).pos.is_null()
        && (*p).token.kind as ::core::ffi::c_uint
            >= EcsTokKeywordWith as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*p).token.kind = EcsTokIdentifier;
    }
    return !(*p).pos.is_null();
}
unsafe extern "C" fn flecs_term_identifier(mut p: *mut flecs_term_parser_t) -> bool {
    return (*p).token.kind as ::core::ffi::c_uint
        == EcsTokIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*p).token.kind as ::core::ffi::c_uint
            == EcsTokNumber as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*p).token.kind as ::core::ffi::c_uint
            == EcsTokMul as ::core::ffi::c_int as ::core::ffi::c_uint;
}
unsafe extern "C" fn flecs_term_error(
    mut p: *mut flecs_term_parser_t,
    mut message: *const ::core::ffi::c_char,
) -> bool {
    let mut parser: *mut ecs_parser_t = (*p).parser;
    ecs_parser_error_(
        (*parser).name,
        (*parser).code,
        flecs_parser_errpos(
            parser,
            if !(*p).pos.is_null() {
                (*p).pos.offset(-(1 as ::core::ffi::c_int as isize))
            } else {
                (*parser).pos
            },
        ),
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        message,
    );
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_parse_trav_flags(
    mut tok: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    if strcmp(tok, b"self\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return EcsSelf as ecs_entity_t;
    }
    if strcmp(tok, b"up\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return EcsUp as ecs_entity_t;
    }
    if strcmp(tok, b"cascade\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return EcsCascade as ecs_entity_t;
    }
    if strcmp(tok, b"desc\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return EcsDesc as ecs_entity_t;
    }
    return 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_term_trav(
    mut p: *mut flecs_term_parser_t,
    mut ref_0: *mut ecs_term_ref_t,
) -> bool {
    loop {
        if (*p).token.kind as ::core::ffi::c_uint
            != EcsTokIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return flecs_term_error(
                p,
                b"expected traversal flag\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        (*ref_0).id |= flecs_query_parse_trav_flags((*p).token.value);
        if !flecs_term_next(p) {
            return false_0 != 0;
        }
        if (*p).token.kind as ::core::ffi::c_uint == '|' as i32 as ::core::ffi::c_uint {
            if !flecs_term_next(p) {
                return false_0 != 0;
            }
        } else {
            if (*p).token.kind as ::core::ffi::c_uint
                == EcsTokIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*(*(*p).parser).term).trav = ecs_lookup(
                    (*(*p).parser).world,
                    (*p).token.value,
                );
                if (*(*(*p).parser).term).trav == 0 {
                    return flecs_term_error(
                        p,
                        b"unresolved traversal relationship\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                if !flecs_term_next(p) {
                    return false_0 != 0;
                }
            }
            return true_0 != 0;
        }
    };
}
unsafe extern "C" fn flecs_term_ref(
    mut p: *mut flecs_term_parser_t,
    mut ref_0: *mut ecs_term_ref_t,
) -> bool {
    if (*p).token.kind as ::core::ffi::c_uint
        == EcsTokIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
        && flecs_query_parse_trav_flags((*p).token.value) != 0
    {
        return flecs_term_trav(p, ref_0);
    }
    if (*p).token.kind as ::core::ffi::c_uint == '@' as i32 as ::core::ffi::c_uint {
        (*(*(*p).parser).term).id = ECS_VALUE_PAIR;
        if !flecs_term_next(p) {
            return false_0 != 0;
        }
        if (*p).token.kind as ::core::ffi::c_uint
            == EcsTokMul as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*ref_0).id = EcsWildcard;
        } else if (*p).token.kind as ::core::ffi::c_uint
            == EcsTokNumber as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*ref_0).id = strtoul(
                (*p).token.value,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ecs_entity_t;
        } else if (*p).token.kind as ::core::ffi::c_uint
            == EcsTokIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*ref_0).name = (*p).token.value;
        } else {
            return flecs_term_error(
                p,
                b"expected value pair target\0" as *const u8
                    as *const ::core::ffi::c_char,
            )
        }
        return flecs_term_next(p);
    }
    if !flecs_term_identifier(p) {
        return flecs_term_error(
            p,
            b"expected term argument\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*ref_0).name = (*p).token.value;
    if !flecs_term_next(p) {
        return false_0 != 0;
    }
    if (*p).token.kind as ::core::ffi::c_uint == '|' as i32 as ::core::ffi::c_uint {
        if !flecs_term_next(p) || !flecs_term_trav(p, ref_0) {
            return false_0 != 0;
        }
        if (*p).token.kind as ::core::ffi::c_uint
            == EcsTokIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*(*(*p).parser).term).trav = ecs_lookup(
                (*(*p).parser).world,
                (*p).token.value,
            );
            if (*(*(*p).parser).term).trav == 0 {
                return flecs_term_error(
                    p,
                    b"unresolved traversal relationship\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return flecs_term_next(p);
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_term_args(
    mut p: *mut flecs_term_parser_t,
    mut arg: int32_t,
) -> bool {
    let mut parser: *mut ecs_parser_t = (*p).parser;
    loop {
        let mut ref_0: *mut ecs_term_ref_t = ::core::ptr::null_mut::<ecs_term_ref_t>();
        if arg == 0 {
            ref_0 = &raw mut (*(*parser).term).src;
        } else if arg == 1 as int32_t {
            ref_0 = &raw mut (*(*parser).term).second;
        } else {
            if arg > FLECS_TERM_ARG_COUNT_MAX as int32_t
                || (*parser).extra_args.is_null()
            {
                return flecs_term_error(
                    p,
                    b"too many arguments in term\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            ref_0 = (*parser).extra_args.offset((arg - 2 as int32_t) as isize)
                as *mut ecs_term_ref_t;
        }
        if !flecs_term_ref(p, ref_0) {
            return false_0 != 0;
        }
        if (*p).token.kind as ::core::ffi::c_uint == ')' as i32 as ::core::ffi::c_uint {
            return flecs_term_next(p);
        }
        if (*p).token.kind as ::core::ffi::c_uint != ',' as i32 as ::core::ffi::c_uint
            && (*p).token.kind as ::core::ffi::c_uint
                != EcsTokOr as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return flecs_term_error(
                p,
                b"expected argument separator or ')'\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        let mut oper: ecs_oper_kind_t = (if (*p).token.kind as ::core::ffi::c_uint
            == ',' as i32 as ::core::ffi::c_uint
        {
            EcsAnd as ::core::ffi::c_int
        } else {
            EcsOr as ::core::ffi::c_int
        }) as ecs_oper_kind_t;
        if arg > 1 as int32_t
            && (*parser).extra_oper as ::core::ffi::c_uint != oper as ::core::ffi::c_uint
        {
            return flecs_term_error(
                p,
                b"cannot mix operators in extra term arguments\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        (*parser).extra_oper = oper;
        arg += 1;
        if !flecs_term_next(p) {
            return false_0 != 0;
        }
    };
}
unsafe extern "C" fn flecs_term_pair(mut p: *mut flecs_term_parser_t) -> bool {
    if !flecs_term_next(p) || !flecs_term_identifier(p) {
        return flecs_term_error(
            p,
            b"expected pair relationship\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*(*(*p).parser).term).first.name = (*p).token.value;
    if !flecs_term_next(p) {
        return false_0 != 0;
    }
    if (*p).token.kind as ::core::ffi::c_uint == '|' as i32 as ::core::ffi::c_uint {
        if !flecs_term_next(p)
            || !flecs_term_trav(p, &raw mut (*(*(*p).parser).term).first)
        {
            return false_0 != 0;
        }
    }
    if (*p).token.kind as ::core::ffi::c_uint != ',' as i32 as ::core::ffi::c_uint {
        return flecs_term_error(
            p,
            b"expected ',' in pair\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return flecs_term_next(p) as ::core::ffi::c_int != 0
        && flecs_term_args(p, 1 as int32_t) as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn flecs_query_term_parse(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut p: flecs_term_parser_t = flecs_term_parser_t {
        parser: parser,
        pos: pos,
        token: ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        },
    };
    let mut term: *mut ecs_term_t = (*parser).term;
    let mut inout: bool = false_0 != 0;
    let mut unary: bool = false_0 != 0;
    let mut neq: bool = false_0 != 0;
    if !flecs_term_next(&raw mut p) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if p.token.kind as ::core::ffi::c_uint == '[' as i32 as ::core::ffi::c_uint {
        inout = true_0 != 0;
        if !flecs_term_next(&raw mut p)
            || p.token.kind as ::core::ffi::c_uint
                != EcsTokIdentifier as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            current_block = 1025629088356443075;
        } else {
            static mut names: [*const ::core::ffi::c_char; 6] = [
                b"default\0" as *const u8 as *const ::core::ffi::c_char,
                b"none\0" as *const u8 as *const ::core::ffi::c_char,
                b"filter\0" as *const u8 as *const ::core::ffi::c_char,
                b"inout\0" as *const u8 as *const ::core::ffi::c_char,
                b"in\0" as *const u8 as *const ::core::ffi::c_char,
                b"out\0" as *const u8 as *const ::core::ffi::c_char,
            ];
            static mut kinds: [ecs_inout_kind_t; 6] = [
                EcsInOutDefault,
                EcsInOutNone,
                EcsInOutFilter,
                EcsInOut,
                EcsIn,
                EcsOut,
            ];
            let mut i: int32_t = 0 as int32_t;
            while i < 6 as int32_t {
                if strcmp(p.token.value, names[i as usize]) == 0 {
                    (*term).inout = flecs_ito_(
                        ::core::mem::size_of::<int16_t>() as size_t,
                        flecs_signed_int16_t__ != 0,
                        (kinds[i as usize] as ::core::ffi::c_uint)
                            < 0 as ::core::ffi::c_uint,
                        kinds[i as usize] as uint64_t,
                        b"illegal conversion from value (kinds[i]) to type int16_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as int16_t;
                    break;
                } else {
                    i += 1;
                }
            }
            if !flecs_term_next(&raw mut p)
                || p.token.kind as ::core::ffi::c_uint
                    != ']' as i32 as ::core::ffi::c_uint || !flecs_term_next(&raw mut p)
            {
                current_block = 1025629088356443075;
            } else {
                current_block = 5399440093318478209;
            }
        }
    } else {
        current_block = 5399440093318478209;
    }
    match current_block {
        5399440093318478209 => {
            if p.token.kind as ::core::ffi::c_uint == '!' as i32 as ::core::ffi::c_uint
                || p.token.kind as ::core::ffi::c_uint
                    == '?' as i32 as ::core::ffi::c_uint
            {
                (*term).oper = (if p.token.kind as ::core::ffi::c_uint
                    == '!' as i32 as ::core::ffi::c_uint
                {
                    EcsNot as ::core::ffi::c_int
                } else {
                    EcsOptional as ::core::ffi::c_int
                }) as int16_t;
                unary = true_0 != 0;
                if !flecs_term_next(&raw mut p) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
            }
            if p.token.kind as ::core::ffi::c_uint == '{' as i32 as ::core::ffi::c_uint
                && (!inout || unary as ::core::ffi::c_int != 0)
            {
                (*term).first.id = EcsScopeOpen;
                (*term).src.id = EcsIsEntity as ecs_entity_t;
                (*term).inout = EcsInOutNone as ::core::ffi::c_int as int16_t;
                return p.pos;
            }
            if !inout && !unary {
                if p.token.kind as ::core::ffi::c_uint
                    == EcsTokEnd as ::core::ffi::c_int as ::core::ffi::c_uint
                    || p.token.kind as ::core::ffi::c_uint
                        == EcsTokNewline as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    return p.pos;
                }
                if p.token.kind as ::core::ffi::c_uint
                    == '}' as i32 as ::core::ffi::c_uint
                {
                    (*term).first.id = EcsScopeClose;
                    (*term).src.id = EcsIsEntity as ecs_entity_t;
                    (*term).inout = EcsInOutNone as ::core::ffi::c_int as int16_t;
                    let mut end: *const ::core::ffi::c_char = p.pos;
                    if !flecs_term_next(&raw mut p) {
                        return ::core::ptr::null::<::core::ffi::c_char>();
                    }
                    return if p.token.kind as ::core::ffi::c_uint
                        == ',' as i32 as ::core::ffi::c_uint
                    {
                        p.pos
                    } else {
                        end
                    };
                }
            }
            if flecs_term_identifier(&raw mut p) as ::core::ffi::c_int != 0 && !unary {
                let mut oper: int16_t = 0 as int16_t;
                let mut flag: ecs_id_t = 0 as ecs_id_t;
                let mut name: *const ::core::ffi::c_char = p.token.value;
                if strcmp(name, b"and\0" as *const u8 as *const ::core::ffi::c_char) == 0
                {
                    oper = EcsAndFrom as ::core::ffi::c_int as int16_t;
                } else if strcmp(
                    name,
                    b"or\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0
                {
                    oper = EcsOrFrom as ::core::ffi::c_int as int16_t;
                } else if strcmp(
                    name,
                    b"not\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0
                {
                    oper = EcsNotFrom as ::core::ffi::c_int as int16_t;
                } else if strcmp(
                    name,
                    b"auto_override\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0
                {
                    flag = ECS_AUTO_OVERRIDE;
                } else if strcmp(
                    name,
                    b"toggle\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0
                {
                    flag = ECS_TOGGLE;
                }
                if oper as ::core::ffi::c_int != 0 || flag != 0 {
                    if !flecs_term_next(&raw mut p)
                        || p.token.kind as ::core::ffi::c_uint
                            != '|' as i32 as ::core::ffi::c_uint
                        || !flecs_term_next(&raw mut p)
                    {
                        current_block = 1025629088356443075;
                    } else if flecs_term_identifier(&raw mut p) {
                        if oper != 0 {
                            (*term).oper = oper;
                        }
                        if flag != 0 {
                            (*term).id = flag;
                        }
                        current_block = 3689906465960840878;
                    } else if p.token.kind as ::core::ffi::c_uint
                        != '(' as i32 as ::core::ffi::c_uint
                    {
                        current_block = 1025629088356443075;
                    } else {
                        current_block = 3689906465960840878;
                    }
                } else {
                    current_block = 3689906465960840878;
                }
            } else {
                current_block = 3689906465960840878;
            }
            match current_block {
                1025629088356443075 => {}
                _ => {
                    if p.token.kind as ::core::ffi::c_uint
                        == '(' as i32 as ::core::ffi::c_uint
                    {
                        if !flecs_term_pair(&raw mut p) {
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        current_block = 5207889489643863322;
                    } else if flecs_term_identifier(&raw mut p) {
                        (*term).first.name = p.token.value;
                        if !flecs_term_next(&raw mut p) {
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        if p.token.kind as ::core::ffi::c_uint
                            == EcsTokEq as ::core::ffi::c_int as ::core::ffi::c_uint
                            || p.token.kind as ::core::ffi::c_uint
                                == EcsTokNeq as ::core::ffi::c_int as ::core::ffi::c_uint
                            || p.token.kind as ::core::ffi::c_uint
                                == EcsTokMatch as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            if (*term).oper as ::core::ffi::c_int
                                != EcsAnd as ::core::ffi::c_int
                            {
                                flecs_term_error(
                                    &raw mut p,
                                    b"cannot mix operator with equality expression\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                return ::core::ptr::null::<::core::ffi::c_char>();
                            }
                            neq = p.token.kind as ::core::ffi::c_uint
                                == EcsTokNeq as ::core::ffi::c_int as ::core::ffi::c_uint;
                            let mut pred: ecs_entity_t = if p.token.kind
                                as ::core::ffi::c_uint
                                == EcsTokMatch as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                EcsPredMatch
                            } else {
                                EcsPredEq
                            };
                            (*term).src = (*term).first;
                            (*term).first = ecs_term_ref_t {
                                id: pred,
                                name: ::core::ptr::null::<::core::ffi::c_char>(),
                            };
                            if !flecs_term_next(&raw mut p) {
                                return ::core::ptr::null::<::core::ffi::c_char>();
                            }
                            if !flecs_term_identifier(&raw mut p)
                                && p.token.kind as ::core::ffi::c_uint
                                    != EcsTokString as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                current_block = 1025629088356443075;
                            } else {
                                (*term).second.name = p.token.value;
                                if p.token.kind as ::core::ffi::c_uint
                                    == EcsTokString as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    (*term).second.id = EcsIsName as ecs_entity_t;
                                    if pred == EcsPredMatch
                                        && *(*term)
                                            .second
                                            .name
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int == '!' as i32
                                    {
                                        (*term).second.name = (*term).second.name.offset(1);
                                        (*term).oper = EcsNot as ::core::ffi::c_int as int16_t;
                                    }
                                }
                                if !flecs_term_next(&raw mut p) {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                current_block = 5207889489643863322;
                            }
                        } else {
                            let mut trav: bool = p.token.kind as ::core::ffi::c_uint
                                == '|' as i32 as ::core::ffi::c_uint;
                            if trav as ::core::ffi::c_int != 0
                                && (!flecs_term_next(&raw mut p)
                                    || !flecs_term_trav(&raw mut p, &raw mut (*term).first))
                            {
                                return ::core::ptr::null::<::core::ffi::c_char>();
                            }
                            if p.token.kind as ::core::ffi::c_uint
                                == '(' as i32 as ::core::ffi::c_uint
                            {
                                if !flecs_term_next(&raw mut p) {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                if !trav
                                    && p.token.kind as ::core::ffi::c_uint
                                        == ')' as i32 as ::core::ffi::c_uint
                                {
                                    (*term).src.id = EcsIsEntity as ecs_entity_t;
                                    if !flecs_term_next(&raw mut p) {
                                        return ::core::ptr::null::<::core::ffi::c_char>();
                                    }
                                } else if !flecs_term_args(&raw mut p, 0 as int32_t) {
                                    return ::core::ptr::null::<::core::ffi::c_char>()
                                }
                            }
                            current_block = 5207889489643863322;
                        }
                    } else {
                        current_block = 1025629088356443075;
                    }
                    match current_block {
                        1025629088356443075 => {}
                        _ => {
                            match p.token.kind as ::core::ffi::c_uint {
                                125 => {
                                    current_block = 2942035503547554018;
                                    match current_block {
                                        12373616217255671355 => {
                                            if (*term).oper as ::core::ffi::c_int
                                                != EcsAnd as ::core::ffi::c_int
                                                || neq as ::core::ffi::c_int != 0
                                            {
                                                flecs_term_error(
                                                    &raw mut p,
                                                    b"cannot mix operators in || expression\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                return ::core::ptr::null::<::core::ffi::c_char>();
                                            }
                                            (*term).oper = EcsOr as ::core::ffi::c_int as int16_t;
                                        }
                                        2942035503547554018 => {
                                            p.pos = p.pos.offset(-1);
                                        }
                                        _ => {}
                                    }
                                    if neq {
                                        (*term).oper = EcsNot as ::core::ffi::c_int as int16_t;
                                    }
                                    return p.pos;
                                }
                                133 => {
                                    current_block = 12373616217255671355;
                                    match current_block {
                                        12373616217255671355 => {
                                            if (*term).oper as ::core::ffi::c_int
                                                != EcsAnd as ::core::ffi::c_int
                                                || neq as ::core::ffi::c_int != 0
                                            {
                                                flecs_term_error(
                                                    &raw mut p,
                                                    b"cannot mix operators in || expression\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                return ::core::ptr::null::<::core::ffi::c_char>();
                                            }
                                            (*term).oper = EcsOr as ::core::ffi::c_int as int16_t;
                                        }
                                        2942035503547554018 => {
                                            p.pos = p.pos.offset(-1);
                                        }
                                        _ => {}
                                    }
                                    if neq {
                                        (*term).oper = EcsNot as ::core::ffi::c_int as int16_t;
                                    }
                                    return p.pos;
                                }
                                44 | 10 | 0 => {
                                    current_block = 7301440000599063274;
                                    match current_block {
                                        12373616217255671355 => {
                                            if (*term).oper as ::core::ffi::c_int
                                                != EcsAnd as ::core::ffi::c_int
                                                || neq as ::core::ffi::c_int != 0
                                            {
                                                flecs_term_error(
                                                    &raw mut p,
                                                    b"cannot mix operators in || expression\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                return ::core::ptr::null::<::core::ffi::c_char>();
                                            }
                                            (*term).oper = EcsOr as ::core::ffi::c_int as int16_t;
                                        }
                                        2942035503547554018 => {
                                            p.pos = p.pos.offset(-1);
                                        }
                                        _ => {}
                                    }
                                    if neq {
                                        (*term).oper = EcsNot as ::core::ffi::c_int as int16_t;
                                    }
                                    return p.pos;
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    flecs_term_error(
        &raw mut p,
        b"unexpected token in term\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_terms_parse(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut code: *const ::core::ffi::c_char,
    mut token_buffer: *mut ::core::ffi::c_char,
    mut terms: *mut ecs_term_t,
    mut term_count_out: *mut int32_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    if strcmp(code, b"0\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        *term_count_out = 0 as ::core::ffi::c_int as int32_t;
        return 0 as ::core::ffi::c_int;
    }
    let mut parser: ecs_parser_t = ecs_parser_t {
        name: name,
        code: code,
        pos: code,
        fixed_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        stmt_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        token_ends: [::core::ptr::null::<::core::ffi::c_char>(); 8],
        token_ends_i: 0,
        expr_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        expr_end: ::core::ptr::null::<::core::ffi::c_char>(),
        token_cur: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_keep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        significant_newline: false,
        merge_variable_members: true_0 != 0,
        async_scope: false,
        scope_depth: 0,
        expr_depth: 0,
        elem_depth: 0,
        world: world,
        script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        extra_oper: EcsAnd,
        extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
    };
    parser.token_cur = token_buffer;
    let mut term_count: int32_t = 0 as int32_t;
    let mut ptr: *const ::core::ffi::c_char = code;
    let mut extra_args: [ecs_term_ref_t; 16] = [ecs_term_ref_t {
        id: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 16];
    parser.extra_args = &raw mut extra_args as *mut ecs_term_ref_t;
    parser.extra_oper = EcsAnd;
    's_34: loop {
        if term_count == FLECS_TERM_COUNT_MAX as int32_t {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                341 as int32_t,
                b"max number of terms (%d) reached, increase FLECS_TERM_COUNT_MAX to support more\0"
                    as *const u8 as *const ::core::ffi::c_char,
                32 as ::core::ffi::c_int,
            );
            current_block = 16092157806700109659;
            break;
        } else {
            let mut term: *mut ecs_term_t = terms.offset(term_count as isize)
                as *mut ecs_term_t;
            parser.term = term;
            memset(
                term as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<ecs_term_t>() as ecs_size_t as size_t,
            );
            memset(
                &raw mut extra_args as *mut ecs_term_ref_t as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                (::core::mem::size_of::<ecs_term_ref_t>() as ecs_size_t as size_t)
                    .wrapping_mul(16 as ::core::ffi::c_int as size_t),
            );
            parser.extra_oper = EcsAnd;
            ptr = flecs_query_term_parse(&raw mut parser, ptr);
            if ptr.is_null() {
                current_block = 16092157806700109659;
                break;
            }
            if !ecs_term_is_initialized(term) {
                current_block = 5494826135382683477;
                break;
            }
            term_count += 1;
            let mut arg: int32_t = 0 as int32_t;
            loop {
                let fresh6 = arg;
                arg = arg + 1;
                if !ecs_term_ref_is_set(
                    (&raw mut extra_args as *mut ecs_term_ref_t).offset(fresh6 as isize)
                        as *mut ecs_term_ref_t,
                ) {
                    break;
                }
                if !(arg <= 16 as int32_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"arg <= FLECS_TERM_ARG_COUNT_MAX\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        372 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if arg <= 16 as int32_t {} else {
                        __assert_fail(
                            b"arg <= 16\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            372 as ::core::ffi::c_uint,
                            b"int flecs_terms_parse(ecs_world_t *, const char *, const char *, char *, ecs_term_t *, int32_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if term_count == FLECS_TERM_COUNT_MAX as int32_t {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        377 as int32_t,
                        b"max number of terms (%d) reached, increase FLECS_TERM_COUNT_MAX to support more\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        32 as ::core::ffi::c_int,
                    );
                    current_block = 16092157806700109659;
                    break 's_34;
                } else {
                    let fresh7 = term_count;
                    term_count = term_count + 1;
                    term = terms.offset(fresh7 as isize) as *mut ecs_term_t;
                    *term = *term.offset(-(1 as ::core::ffi::c_int) as isize);
                    if parser.extra_oper as ::core::ffi::c_uint
                        == EcsAnd as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        (*term).src = (*term.offset(-(1 as ::core::ffi::c_int) as isize))
                            .second;
                        (*term).second = extra_args[(arg - 1 as int32_t) as usize];
                    } else if parser.extra_oper as ::core::ffi::c_uint
                        == EcsOr as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        (*term).src = (*term.offset(-(1 as ::core::ffi::c_int) as isize))
                            .src;
                        (*term).second = extra_args[(arg - 1 as int32_t) as usize];
                        (*term.offset(-(1 as ::core::ffi::c_int) as isize)).oper = EcsOr
                            as ::core::ffi::c_int as int16_t;
                    }
                }
            }
            if !(*ptr.offset(0 as ::core::ffi::c_int as isize) != 0) {
                current_block = 5494826135382683477;
                break;
            }
        }
    }
    match current_block {
        16092157806700109659 => return -(1 as ::core::ffi::c_int),
        _ => {
            *term_count_out += term_count;
            return 0 as ::core::ffi::c_int;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_term_parse(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut expr: *const ::core::ffi::c_char,
    mut token_buffer: *mut ::core::ffi::c_char,
    mut term: *mut ecs_term_t,
) -> *const ::core::ffi::c_char {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            411 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                411 as ::core::ffi::c_uint,
                b"const char *flecs_term_parse(ecs_world_t *, const char *, const char *, char *, ecs_term_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if expr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"expr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            412 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !expr.is_null() {} else {
            __assert_fail(
                b"expr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                412 as ::core::ffi::c_uint,
                b"const char *flecs_term_parse(ecs_world_t *, const char *, const char *, char *, ecs_term_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if term.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"term != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            413 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !term.is_null() {} else {
            __assert_fail(
                b"term != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                413 as ::core::ffi::c_uint,
                b"const char *flecs_term_parse(ecs_world_t *, const char *, const char *, char *, ecs_term_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut parser: ecs_parser_t = ecs_parser_t {
        name: name,
        code: expr,
        pos: ::core::ptr::null::<::core::ffi::c_char>(),
        fixed_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        stmt_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        token_ends: [::core::ptr::null::<::core::ffi::c_char>(); 8],
        token_ends_i: 0,
        expr_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        expr_end: ::core::ptr::null::<::core::ffi::c_char>(),
        token_cur: token_buffer,
        token_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_keep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        significant_newline: false,
        merge_variable_members: false,
        async_scope: false,
        scope_depth: 0,
        expr_depth: 0,
        elem_depth: 0,
        world: world,
        script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        extra_oper: EcsAnd,
        extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
    };
    parser.term = term;
    return flecs_query_term_parse(&raw mut parser, expr);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_id_parse(
    mut world: *const ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut expr: *const ::core::ffi::c_char,
    mut id: *mut ecs_id_t,
) -> *const ::core::ffi::c_char {
    let mut result: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut ctx: ecs_query_validator_ctx_t = ecs_query_validator_ctx_t {
        world: ::core::ptr::null::<ecs_world_t>(),
        desc: ::core::ptr::null::<ecs_query_desc_t>(),
        query: ::core::ptr::null_mut::<ecs_query_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        term_index: 0,
    };
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            433 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                433 as ::core::ffi::c_uint,
                b"const char *flecs_id_parse(const ecs_world_t *, const char *, const char *, ecs_id_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if expr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"expr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            434 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !expr.is_null() {} else {
            __assert_fail(
                b"expr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                434 as ::core::ffi::c_uint,
                b"const char *flecs_id_parse(const ecs_world_t *, const char *, const char *, ecs_id_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if id.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"id != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            435 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !id.is_null() {} else {
            __assert_fail(
                b"id != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                435 as ::core::ffi::c_uint,
                b"const char *flecs_id_parse(const ecs_world_t *, const char *, const char *, ecs_id_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut token_buffer_size: ecs_size_t = strlen(expr) as ecs_size_t * 2 as ecs_size_t
        + 1 as ecs_size_t;
    let mut token_buffer: *mut ::core::ffi::c_char = ecs_os_api
        .malloc_
        .expect("non-null function pointer")(token_buffer_size)
        as *mut ::core::ffi::c_char;
    let mut ret: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut parser: ecs_parser_t = ecs_parser_t {
        name: name,
        code: expr,
        pos: ::core::ptr::null::<::core::ffi::c_char>(),
        fixed_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        stmt_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        token_ends: [::core::ptr::null::<::core::ffi::c_char>(); 8],
        token_ends_i: 0,
        expr_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        expr_end: ::core::ptr::null::<::core::ffi::c_char>(),
        token_cur: token_buffer,
        token_end: token_buffer.offset(token_buffer_size as isize)
            as *mut ::core::ffi::c_char,
        token_keep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        significant_newline: false,
        merge_variable_members: false,
        async_scope: false,
        scope_depth: 0,
        expr_depth: 0,
        elem_depth: 0,
        world: world as uintptr_t as *mut ecs_world_t,
        script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        extra_oper: EcsAnd,
        extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
    };
    let mut term: ecs_term_t = ecs_term_t {
        id: 0 as ecs_id_t,
        src: ecs_term_ref_t {
            id: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        first: ecs_term_ref_t {
            id: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        second: ecs_term_ref_t {
            id: 0,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        trav: 0,
        inout: 0,
        oper: 0,
        field_index: 0,
        flags_: 0,
    };
    parser.term = &raw mut term;
    expr = flecs_scan_whitespace(&raw mut parser, expr);
    if strcmp(expr, b"#0\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        *id = 0 as ecs_id_t;
        ret = expr.offset(1 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_char;
    } else {
        result = flecs_query_term_parse(&raw mut parser, expr);
        if !result.is_null() {
            ctx = ecs_query_validator_ctx_t {
                world: ::core::ptr::null::<ecs_world_t>(),
                desc: ::core::ptr::null::<ecs_query_desc_t>(),
                query: ::core::ptr::null_mut::<ecs_query_t>(),
                term: ::core::ptr::null_mut::<ecs_term_t>(),
                term_index: 0,
            };
            ctx.world = world;
            ctx.term = &raw mut term;
            if !(flecs_term_finalize(world, &raw mut term, &raw mut ctx) != 0) {
                if term.oper as ::core::ffi::c_int != EcsAnd as ::core::ffi::c_int {
                    ecs_parser_error_(
                        name,
                        expr,
                        result.offset_from(expr) as int64_t,
                        b"invalid operator for add expression\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                } else if term.src.id as ::core::ffi::c_ulonglong & !EcsTraverseFlags
                    != EcsThis as ::core::ffi::c_ulonglong | EcsIsVariable
                {
                    ecs_parser_error_(
                        name,
                        expr,
                        result.offset_from(expr) as int64_t,
                        b"invalid source for add expression (must be $this)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                } else {
                    *id = term.id;
                    ret = result;
                }
            }
        }
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(token_buffer as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn flecs_query_arg_parse(
    mut parser: *mut ecs_parser_t,
    mut q: *mut ecs_query_t,
    mut it: *mut ecs_iter_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    if !((*tokenizer).count < 32 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            513 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*tokenizer).count < 32 as int32_t {} else {
            __assert_fail(
                b"tokenizer->count < (32)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                513 as ::core::ffi::c_uint,
                b"const char *flecs_query_arg_parse(ecs_parser_t *, ecs_query_t *, ecs_iter_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let fresh3 = (*tokenizer).count;
    (*tokenizer).count = (*tokenizer).count + 1;
    let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
        .offset(fresh3 as isize) as *mut ecs_token_t;
    pos = flecs_token(parser, pos, t, false_0 != 0);
    if !pos.is_null() {
        match (*t).kind as ::core::ffi::c_uint {
            140 => {
                if !((*tokenizer).count < 32 as int32_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        513 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if (*tokenizer).count < 32 as int32_t {} else {
                        __assert_fail(
                            b"tokenizer->count < (32)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            513 as ::core::ffi::c_uint,
                            b"const char *flecs_query_arg_parse(ecs_parser_t *, ecs_query_t *, ecs_iter_t *, const char *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let fresh4 = (*tokenizer).count;
                (*tokenizer).count = (*tokenizer).count + 1;
                let mut t_0: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                    as *mut ecs_token_t)
                    .offset(fresh4 as isize) as *mut ecs_token_t;
                pos = flecs_token(parser, pos, t_0, 0 as ::core::ffi::c_int != 0);
                if !pos.is_null() {
                    match (*t_0).kind as ::core::ffi::c_uint {
                        58 => {
                            if !((*tokenizer).count < 32 as int32_t) {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    513 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_1: {
                                if (*tokenizer).count < 32 as int32_t {} else {
                                    __assert_fail(
                                        b"tokenizer->count < (32)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        513 as ::core::ffi::c_uint,
                                        b"const char *flecs_query_arg_parse(ecs_parser_t *, ecs_query_t *, ecs_iter_t *, const char *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            let fresh5 = (*tokenizer).count;
                            (*tokenizer).count = (*tokenizer).count + 1;
                            let mut t_1: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                as *mut ecs_token_t)
                                .offset(fresh5 as isize) as *mut ecs_token_t;
                            pos = flecs_token(
                                parser,
                                pos,
                                t_1,
                                0 as ::core::ffi::c_int != 0,
                            );
                            if !pos.is_null() {
                                match (*t_1).kind as ::core::ffi::c_uint {
                                    140 => {
                                        let mut var: ::core::ffi::c_int = ecs_query_find_var(
                                            q,
                                            (*(*tokenizer)
                                                .tokens
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .value,
                                        ) as ::core::ffi::c_int;
                                        if var == -(1 as ::core::ffi::c_int) {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"unknown variable '%s'\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (*(*tokenizer)
                                                    .tokens
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .value,
                                            );
                                        } else {
                                            let mut val: ecs_entity_t = ecs_lookup(
                                                (*q).stage,
                                                (*(*tokenizer)
                                                    .tokens
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                    .value,
                                            );
                                            if val == 0 {
                                                ecs_parser_error_(
                                                    (*parser).name,
                                                    (*parser).code,
                                                    flecs_parser_errpos(
                                                        parser,
                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                    ),
                                                    b"unresolved entity '%s'\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (*(*tokenizer)
                                                        .tokens
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                        .value,
                                                );
                                            } else {
                                                ecs_iter_set_var(it, var as int32_t, val);
                                                return pos;
                                            }
                                        }
                                    }
                                    _ => {
                                        if !(*t_1).value.is_null() {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"unexpected %s'%s'\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                flecs_token_kind_str((*t_1).kind),
                                                (*t_1).value,
                                            );
                                        } else {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"unexpected %s\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                flecs_token_kind_str((*t_1).kind),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            if !(*t_0).value.is_null() {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected %s'%s'\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    flecs_token_kind_str((*t_0).kind),
                                    (*t_0).value,
                                );
                            } else {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    flecs_token_kind_str((*t_0).kind),
                                );
                            }
                        }
                    }
                }
            }
            _ => {
                if !(*t).value.is_null() {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s'%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                        (*t).value,
                    );
                } else {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                    );
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_query_args_parse(
    mut parser: *mut ecs_parser_t,
    mut q: *mut ecs_query_t,
    mut it: *mut ecs_iter_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut token_stack_count: int32_t = 0;
    let mut current_block: u64;
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut has_paren: bool = false_0 != 0;
    let mut lookahead: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut lookahead_pos: *const ::core::ffi::c_char = pos;
    let mut lookahead_count: int32_t = (*tokenizer).count;
    let mut lookahead_token: ecs_token_t = ecs_token_t {
        value: ::core::ptr::null::<::core::ffi::c_char>(),
        kind: EcsTokEnd,
    };
    let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
    lookahead = flecs_token(parser, pos, &raw mut lookahead_token, true_0 != 0);
    if !lookahead.is_null() {
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                539 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tokenizer).count < 32 as int32_t {} else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    539 as ::core::ffi::c_uint,
                    b"const char *flecs_query_args_parse(ecs_parser_t *, ecs_query_t *, ecs_iter_t *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh0 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        (*tokenizer).stack[fresh0 as usize] = lookahead_token;
        match lookahead_token.kind as ::core::ffi::c_uint {
            0 => {
                pos = lookahead;
                (*parser).token_keep = (*parser).token_cur;
                return pos;
            }
            40 => {
                pos = lookahead;
                (*parser).token_keep = (*parser).token_cur;
                has_paren = 1 as ::core::ffi::c_int != 0;
                let mut lookahead_0: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut lookahead_pos_0: *const ::core::ffi::c_char = pos;
                let mut lookahead_count_0: int32_t = (*tokenizer).count;
                let mut lookahead_token_0: ecs_token_t = ecs_token_t {
                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                    kind: EcsTokEnd,
                };
                let mut old_lh_token_cur_0: *const ::core::ffi::c_char = (*parser)
                    .token_cur;
                lookahead_0 = flecs_token(
                    parser,
                    pos,
                    &raw mut lookahead_token_0,
                    1 as ::core::ffi::c_int != 0,
                );
                if !lookahead_0.is_null() {
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            537 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_0: {
                        if (*tokenizer).count < 32 as int32_t {} else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                537 as ::core::ffi::c_uint,
                                b"const char *flecs_query_args_parse(ecs_parser_t *, ecs_query_t *, ecs_iter_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh1 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    (*tokenizer).stack[fresh1 as usize] = lookahead_token_0;
                    match lookahead_token_0.kind as ::core::ffi::c_uint {
                        41 => {
                            pos = lookahead_0;
                            (*parser).token_keep = (*parser).token_cur;
                            return pos;
                        }
                        _ => {}
                    }
                    if pos <= lookahead_pos_0 {
                        (*tokenizer).count = lookahead_count_0;
                    }
                    flecs_token_restore(parser, old_lh_token_cur_0);
                    current_block = 17500079516916021833;
                } else {
                    current_block = 18141663064447083240;
                }
            }
            _ => {
                current_block = 17500079516916021833;
            }
        }
        match current_block {
            18141663064447083240 => {}
            _ => {
                if pos <= lookahead_pos {
                    (*tokenizer).count = lookahead_count;
                }
                flecs_token_restore(parser, old_lh_token_cur);
                token_stack_count = (*tokenizer).count;
                loop {
                    (*tokenizer).count = token_stack_count;
                    pos = flecs_query_arg_parse(parser, q, it, pos);
                    if pos.is_null() {
                        break;
                    }
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            557 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_1: {
                        if (*tokenizer).count < 32 as int32_t {} else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                557 as ::core::ffi::c_uint,
                                b"const char *flecs_query_args_parse(ecs_parser_t *, ecs_query_t *, ecs_iter_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh2 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                        as *mut ecs_token_t)
                        .offset(fresh2 as isize) as *mut ecs_token_t;
                    pos = flecs_token(parser, pos, t, 0 as ::core::ffi::c_int != 0);
                    if pos.is_null() {
                        break;
                    }
                    match (*t).kind as ::core::ffi::c_uint {
                        44 => {}
                        0 => return pos,
                        41 => {
                            if !has_paren {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected ')' without opening '(')\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                break;
                            } else {
                                return pos
                            }
                        }
                        _ => {
                            if !(*t).value.is_null() {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected %s'%s'\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    flecs_token_kind_str((*t).kind),
                                    (*t).value,
                                );
                                break;
                            } else {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    flecs_token_kind_str((*t).kind),
                                );
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_args_parse(
    mut q: *mut ecs_query_t,
    mut it: *mut ecs_iter_t,
    mut expr: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            568 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                568 as ::core::ffi::c_uint,
                b"const char *ecs_query_args_parse(ecs_query_t *, ecs_iter_t *, const char *)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            568 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                568 as ::core::ffi::c_uint,
                b"const char *ecs_query_args_parse(ecs_query_t *, ecs_iter_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            569 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                569 as ::core::ffi::c_uint,
                b"const char *ecs_query_args_parse(ecs_query_t *, ecs_iter_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if expr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"expr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            570 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !expr.is_null() {} else {
            __assert_fail(
                b"expr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/query_dsl/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                570 as ::core::ffi::c_uint,
                b"const char *ecs_query_args_parse(ecs_query_t *, ecs_iter_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut q_name: *const ::core::ffi::c_char = if (*q).entity != 0 {
        ecs_get_name((*q).stage, (*q).entity)
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
    if strlen(expr) as ecs_size_t > 512 as ecs_size_t {
        ecs_parser_error_(
            q_name,
            expr,
            0 as int64_t,
            b"query argument expression too long\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut token_buffer: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut parser: ecs_parser_t = ecs_parser_t {
        name: q_name,
        code: expr,
        pos: ::core::ptr::null::<::core::ffi::c_char>(),
        fixed_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        stmt_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        token_ends: [::core::ptr::null::<::core::ffi::c_char>(); 8],
        token_ends_i: 0,
        expr_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        expr_end: ::core::ptr::null::<::core::ffi::c_char>(),
        token_cur: &raw mut token_buffer as *mut ::core::ffi::c_char,
        token_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_keep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        significant_newline: false,
        merge_variable_members: false,
        async_scope: false,
        scope_depth: 0,
        expr_depth: 0,
        elem_depth: 0,
        world: (*q).world,
        script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        extra_oper: EcsAnd,
        extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
    };
    return flecs_query_args_parse(&raw mut parser, q, it, expr);
}

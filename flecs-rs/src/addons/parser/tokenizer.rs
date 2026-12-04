use ::c2rust_bitfields;
extern "C" {
    pub type ecs_script_runtime_t;
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type ecs_script_impl_t;
    pub type ecs_script_scope_t;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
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
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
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
pub type ecs_oper_kind_t = ::core::ffi::c_uint;
pub const EcsNotFrom: ecs_oper_kind_t = 6;
pub const EcsOrFrom: ecs_oper_kind_t = 5;
pub const EcsAndFrom: ecs_oper_kind_t = 4;
pub const EcsOptional: ecs_oper_kind_t = 3;
pub const EcsNot: ecs_oper_kind_t = 2;
pub const EcsOr: ecs_oper_kind_t = 1;
pub const EcsAnd: ecs_oper_kind_t = 0;
pub type C2RustUnnamed_6 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_6 = 8;
pub const _ISpunct: C2RustUnnamed_6 = 4;
pub const _IScntrl: C2RustUnnamed_6 = 2;
pub const _ISblank: C2RustUnnamed_6 = 1;
pub const _ISgraph: C2RustUnnamed_6 = 32768;
pub const _ISprint: C2RustUnnamed_6 = 16384;
pub const _ISspace: C2RustUnnamed_6 = 8192;
pub const _ISxdigit: C2RustUnnamed_6 = 4096;
pub const _ISdigit: C2RustUnnamed_6 = 2048;
pub const _ISalpha: C2RustUnnamed_6 = 1024;
pub const _ISlower: C2RustUnnamed_6 = 512;
pub const _ISupper: C2RustUnnamed_6 = 256;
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
pub struct C2RustUnnamed_7 {
    pub spelling: *const ::core::ffi::c_char,
    pub description: *const ::core::ffi::c_char,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_ecs_size_t__: ::core::ffi::c_int = true_0;
#[no_mangle]
pub unsafe extern "C" fn flecs_parser_errpos(
    mut parser: *const ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> int64_t {
    if !(*parser).fixed_pos.is_null() {
        return (*parser).fixed_pos.offset_from((*parser).code) as int64_t;
    }
    return pos.offset_from((*parser).code) as int64_t;
}
unsafe extern "C" fn flecs_is_comment(mut pos: *const ::core::ffi::c_char) -> bool {
    return *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32
        && (*pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
            || *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '*' as i32);
}
static mut flecs_tokens: [C2RustUnnamed_7; 166] = [
    C2RustUnnamed_7 {
        spelling: b"end of script\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"end of script\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"unknown token\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"unknown token \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: b"newline\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"newline\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: b"!\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: b"%\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"&\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"char\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"char \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"(\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b")\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"*\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"+\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b",\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"-\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b".\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"/\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: b":\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b";\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"<\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"=\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b">\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"?\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"@\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: b"[\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: b"]\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: b"{\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"|\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"}\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: ::core::ptr::null::<::core::ffi::c_char>(),
        description: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    C2RustUnnamed_7 {
        spelling: b"==\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"!=\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b">=\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"<=\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"&&\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"||\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"~=\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"..\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"<<\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b">>\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"?[\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"->\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"identifier\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"identifier \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"string\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"string \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"number\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"number \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"with\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"using\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"prop\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"mut\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"const\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"match\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"new\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"export\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"if\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"else\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"for\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"in\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"template\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"module\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"include\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"fn\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"await\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"try\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"catch\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"continue\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"async\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"while\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_7 {
        spelling: b"script\0" as *const u8 as *const ::core::ffi::c_char,
        description: b"keyword \0" as *const u8 as *const ::core::ffi::c_char,
    },
];
static mut flecs_token_pairs: [[ecs_token_kind_t; 2]; 128] = [
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokNeq, EcsTokEnd],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokAnd, EcsTokEnd],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokArrow, EcsTokEnd],
    [EcsTokRange, EcsTokEnd],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokLtEq, EcsTokShiftLeft],
    [EcsTokEq, EcsTokEnd],
    [EcsTokGtEq, EcsTokShiftRight],
    [EcsTokHasBracketOpen, EcsTokEnd],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokEnd; 2],
    [EcsTokOr, EcsTokEnd],
    [EcsTokEnd; 2],
    [EcsTokMatch, EcsTokEnd],
    [EcsTokEnd; 2],
];
unsafe extern "C" fn flecs_tokenizer_write(
    mut parser: *mut ecs_parser_t,
    mut dst: *mut ::core::ffi::c_char,
    mut ch: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if dst.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"dst != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            119 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !dst.is_null() {} else {
            __assert_fail(
                b"dst != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                119 as ::core::ffi::c_uint,
                b"char *flecs_tokenizer_write(ecs_parser_t *, char *, char)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*parser).token_end.is_null() || dst < (*parser).token_end) {
        ecs_assert_log_(
            1 as int32_t,
            b"!parser->token_end || dst < parser->token_end\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            122 as int32_t,
            b"out of parser token storage\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*parser).token_end.is_null() || dst < (*parser).token_end {} else {
            __assert_fail(
                b"!parser->token_end || dst < parser->token_end\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                122 as ::core::ffi::c_uint,
                b"char *flecs_tokenizer_write(ecs_parser_t *, char *, char)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *dst.offset(0 as ::core::ffi::c_int as isize) = ch;
    return dst.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_token_kind_str(
    mut kind: ecs_token_kind_t,
) -> *const ::core::ffi::c_char {
    if (kind as ::core::ffi::c_uint)
        < EcsTokLast as ::core::ffi::c_int as ::core::ffi::c_uint
        && !flecs_tokens[kind as usize].description.is_null()
    {
        return flecs_tokens[kind as usize].description;
    }
    return b"<corrupt>\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_token_str(
    mut kind: ecs_token_kind_t,
) -> *const ::core::ffi::c_char {
    if (kind as ::core::ffi::c_uint)
        < EcsTokLast as ::core::ffi::c_int as ::core::ffi::c_uint
        && !flecs_tokens[kind as usize].spelling.is_null()
    {
        return flecs_tokens[kind as usize].spelling;
    }
    return b"<corrupt>\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_scan_whitespace(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if pos.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pos != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            152 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !pos.is_null() {} else {
            __assert_fail(
                b"pos != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                152 as ::core::ffi::c_uint,
                b"const char *flecs_scan_whitespace(ecs_parser_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    while *(*__ctype_b_loc())
        .offset(
            *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
        && (*pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\n' as i32 || !(*parser).significant_newline)
    {
        pos = pos.offset(1);
    }
    return pos;
}
unsafe extern "C" fn flecs_scan_line_comment(
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if !(*pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32
        && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"pos[0] == '/' && pos[1] == '/'\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            166 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
            && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32
        {} else {
            __assert_fail(
                b"pos[0] == '/' && pos[1] == '/'\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                166 as ::core::ffi::c_uint,
                b"const char *flecs_scan_line_comment(const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    pos = pos.offset(2 as ::core::ffi::c_int as isize);
    while *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
        && *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\n' as i32
    {
        pos = pos.offset(1);
    }
    return pos;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_scan_whitespace_and_comment(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut newline: *mut bool,
) -> *const ::core::ffi::c_char {
    loop {
        let mut start: *const ::core::ffi::c_char = pos;
        pos = flecs_scan_whitespace(parser, pos);
        if !newline.is_null()
            && !memchr(
                    start as *const ::core::ffi::c_void,
                    '\n' as i32,
                    flecs_ito_(
                        ::core::mem::size_of::<size_t>() as size_t,
                        flecs_signed_size_t__ != 0,
                        (pos.offset_from(start) as ::core::ffi::c_long)
                            < 0 as ::core::ffi::c_long,
                        pos.offset_from(start) as ::core::ffi::c_long as uint64_t,
                        b"illegal conversion from value (pos - start) to type size_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as size_t,
                )
                .is_null()
        {
            *newline = true_0 != 0;
        }
        if !flecs_is_comment(pos) {
            return pos;
        }
        if *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
        {
            pos = flecs_scan_line_comment(pos);
        } else {
            let mut end: *const ::core::ffi::c_char = strstr(
                pos.offset(2 as ::core::ffi::c_int as isize),
                b"*/\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if end.is_null() {
                ecs_parser_error_(
                    (*parser).name,
                    (*parser).code,
                    flecs_parser_errpos(parser, pos),
                    b"missing */ for multiline comment\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            pos = end.offset(2 as ::core::ffi::c_int as isize);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_parser_skip_newlines(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut significant_newline: bool = (*parser).significant_newline;
    (*parser).significant_newline = false_0 != 0;
    pos = flecs_scan_whitespace_and_comment(
        parser,
        pos,
        ::core::ptr::null_mut::<bool>(),
    );
    (*parser).significant_newline = significant_newline;
    return pos;
}
unsafe extern "C" fn flecs_script_is_identifier(mut c: ::core::ffi::c_char) -> bool {
    return *(*__ctype_b_loc())
        .offset(c as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0 || c as ::core::ffi::c_int == '_' as i32
        || c as ::core::ffi::c_int == '$' as i32
        || c as ::core::ffi::c_int == '#' as i32;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_tokenizer_identifier(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut out: *mut ecs_token_t,
) -> *const ::core::ffi::c_char {
    let mut is_var: bool = *pos.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int == '$' as i32;
    let mut outpos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut start: *const ::core::ffi::c_char = pos;
    if !parser.is_null() {
        outpos = (*parser).token_cur;
        if (*parser).merge_variable_members {
            is_var = false_0 != 0;
        }
    }
    if !out.is_null() {
        (*out).kind = EcsTokIdentifier;
        (*out).value = outpos;
    }
    let mut name: *const ::core::ffi::c_char = if !parser.is_null() {
        (*parser).name
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
    let mut code: *const ::core::ffi::c_char = if !parser.is_null() {
        (*parser).code
    } else {
        pos
    };
    if !flecs_script_is_identifier(*pos.offset(0 as ::core::ffi::c_int as isize)) {
        ecs_parser_error_(
            name,
            code,
            pos.offset_from(code) as int64_t,
            b"invalid start of identifier '%c'\0" as *const u8
                as *const ::core::ffi::c_char,
            *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    loop {
        let mut c: ::core::ffi::c_char = *pos.offset(0 as ::core::ffi::c_int as isize);
        if c as ::core::ffi::c_int == '.' as i32
            && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '.' as i32
        {
            break;
        }
        let mut is_ident: bool = flecs_script_is_identifier(c) as ::core::ffi::c_int != 0
            || *(*__ctype_b_loc())
                .offset(c as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0;
        if !is_var {
            is_ident = is_ident as ::core::ffi::c_int != 0
                || c as ::core::ffi::c_int == '.' as i32;
        }
        if !is_ident && c as ::core::ffi::c_int == '\\' as i32
            && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '.' as i32
        {
            is_ident = true_0 != 0;
        }
        if !is_ident && c as ::core::ffi::c_int == '*' as i32 {
            if pos != start
                && *pos.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                    == '.' as i32
            {
                is_ident = true_0 != 0;
            }
        }
        if !is_ident {
            if c as ::core::ffi::c_int == '\\' as i32 {
                pos = pos.offset(1);
                if *pos.offset(0 as ::core::ffi::c_int as isize) == 0 {
                    break;
                }
            } else if c as ::core::ffi::c_int == '<' as i32 {
                let mut indent: int32_t = 0 as int32_t;
                loop {
                    c = *pos;
                    if c as ::core::ffi::c_int == '<' as i32 {
                        indent += 1;
                    } else if c as ::core::ffi::c_int == '>' as i32 {
                        indent -= 1;
                    } else if c == 0 {
                        ecs_parser_error_(
                            name,
                            code,
                            pos.offset_from(code) as int64_t,
                            b"< without > in identifier\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return ::core::ptr::null::<::core::ffi::c_char>();
                    }
                    if !outpos.is_null() {
                        outpos = flecs_tokenizer_write(parser, outpos, c);
                    }
                    pos = pos.offset(1);
                    if indent == 0 {
                        break;
                    }
                }
                break;
            } else {
                if !(c as ::core::ffi::c_int == '>' as i32) {
                    break;
                }
                ecs_parser_error_(
                    name,
                    code,
                    pos.offset_from(code) as int64_t,
                    b"> without < in identifier\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
        }
        if !outpos.is_null() {
            outpos = flecs_tokenizer_write(parser, outpos, *pos);
        }
        pos = pos.offset(1);
    }
    if !outpos.is_null() {
        (*parser).token_cur = flecs_tokenizer_write(
            parser,
            outpos,
            '\0' as i32 as ::core::ffi::c_char,
        );
    }
    return pos;
}
unsafe extern "C" fn flecs_tokenizer_copy(
    mut parser: *mut ecs_parser_t,
    mut start: *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut length: ecs_size_t = flecs_ito_(
        ::core::mem::size_of::<ecs_size_t>() as size_t,
        flecs_signed_ecs_size_t__ != 0,
        (end.offset_from(start) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        end.offset_from(start) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (end - start) to type ecs_size_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as ecs_size_t;
    if !((*parser).token_end.is_null()
        || (*parser).token_cur.offset(length as isize) < (*parser).token_end)
    {
        ecs_assert_log_(
            1 as int32_t,
            b"!parser->token_end || parser->token_cur + length < parser->token_end\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            343 as int32_t,
            b"out of parser token storage\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*parser).token_end.is_null()
            || (*parser).token_cur.offset(length as isize) < (*parser).token_end
        {} else {
            __assert_fail(
                b"!parser->token_end || parser->token_cur + length < parser->token_end\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                343 as ::core::ffi::c_uint,
                b"char *flecs_tokenizer_copy(ecs_parser_t *, const char *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: *mut ::core::ffi::c_char = (*parser).token_cur;
    memcpy(
        result as *mut ::core::ffi::c_void,
        start as *const ::core::ffi::c_void,
        length as size_t,
    );
    *result.offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
    (*parser).token_cur = (*parser)
        .token_cur
        .offset((length + 1 as ecs_size_t) as isize);
    return result;
}
unsafe extern "C" fn flecs_script_digits(
    mut pos: *const ::core::ffi::c_char,
    mut base: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    while if base == 16 as ::core::ffi::c_int {
        *(*__ctype_b_loc())
            .offset(*pos as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int
    } else if base == 2 as ::core::ffi::c_int {
        (*pos as ::core::ffi::c_int == '0' as i32
            || *pos as ::core::ffi::c_int == '1' as i32) as ::core::ffi::c_int
    } else {
        *(*__ctype_b_loc())
            .offset(*pos as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int
    } != 0
    {
        pos = pos.offset(1);
    }
    return pos;
}
unsafe extern "C" fn flecs_script_number(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut out: *mut ecs_token_t,
) -> *const ::core::ffi::c_char {
    let mut start: *const ::core::ffi::c_char = pos;
    let mut base: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
    if *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '0' as i32
    {
        if *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'x' as i32
            || *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 'X' as i32
        {
            base = 16 as ::core::ffi::c_int;
        } else if *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'b' as i32
            || *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 'B' as i32
        {
            base = 2 as ::core::ffi::c_int;
        }
        pos = pos
            .offset(
                (if base != 10 as ::core::ffi::c_int {
                    2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as isize,
            );
    }
    let mut digits: *const ::core::ffi::c_char = pos;
    pos = flecs_script_digits(pos, base);
    let mut has_digits: bool = pos != digits;
    if base != 10 as ::core::ffi::c_int && *pos as ::core::ffi::c_int == '.' as i32
        && *(*__ctype_b_loc())
            .offset(
                *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, start),
            b"fractional part not allowed in hexadecimal or binary literal\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if *pos as ::core::ffi::c_int == '.' as i32
        && *(*__ctype_b_loc())
            .offset(
                *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        pos = flecs_script_digits(
            pos.offset(1 as ::core::ffi::c_int as isize),
            10 as ::core::ffi::c_int,
        );
    }
    if base == 10 as ::core::ffi::c_int
        && (*pos as ::core::ffi::c_int == 'e' as i32
            || *pos as ::core::ffi::c_int == 'E' as i32)
    {
        digits = pos.offset(1 as ::core::ffi::c_int as isize);
        digits = digits
            .offset(
                (*digits as ::core::ffi::c_int == '+' as i32
                    || *digits as ::core::ffi::c_int == '-' as i32) as ::core::ffi::c_int
                    as isize,
            );
        if *(*__ctype_b_loc())
            .offset(*digits as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
        {
            pos = flecs_script_digits(digits, 10 as ::core::ffi::c_int);
        }
    }
    if !has_digits && base != 10 as ::core::ffi::c_int
        || flecs_script_is_identifier(*pos) as ::core::ffi::c_int != 0
        || *(*__ctype_b_loc())
            .offset(*pos as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, start),
            b"invalid number literal\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*out).kind = EcsTokNumber;
    (*out).value = flecs_tokenizer_copy(parser, start, pos);
    return pos;
}
unsafe extern "C" fn flecs_script_skip_string(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut delim: ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut ch: ::core::ffi::c_char = 0;
    let mut start: *const ::core::ffi::c_char = pos;
    loop {
        ch = *pos.offset(0 as ::core::ffi::c_int as isize);
        if !(ch as ::core::ffi::c_int != 0
            && *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != delim as ::core::ffi::c_int)
        {
            break;
        }
        if ch as ::core::ffi::c_int == '\\' as i32
            && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
        {
            pos = pos.offset(1);
        }
        pos = pos.offset(1);
    }
    if *pos.offset(0 as ::core::ffi::c_int as isize) == 0 {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, start),
            b"unterminated string\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return pos;
}
unsafe extern "C" fn flecs_script_string(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut out: *mut ecs_token_t,
) -> *const ::core::ffi::c_char {
    let mut end: *const ::core::ffi::c_char = flecs_script_skip_string(
        parser,
        pos.offset(1 as ::core::ffi::c_int as isize),
        *pos.offset(0 as ::core::ffi::c_int as isize),
    );
    if end.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if !(*end.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"end[0] == pos[0]\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0" as *const u8
                as *const ::core::ffi::c_char,
            449 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if *end.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"end[0] == pos[0]\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/parser/tokenizer.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                449 as ::core::ffi::c_uint,
                b"const char *flecs_script_string(ecs_parser_t *, const char *, ecs_token_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut is_char: bool = *pos.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int == '\'' as i32;
    let mut len: int32_t = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (end.offset_from(pos.offset(1 as ::core::ffi::c_int as isize))
            as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        end.offset_from(pos.offset(1 as ::core::ffi::c_int as isize))
            as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (end - (pos + 1)) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
    if is_char as ::core::ffi::c_int != 0 && len == 0 as int32_t {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, pos),
            b"Empty char\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else if is_char as ::core::ffi::c_int != 0 && len > 1 as int32_t
        && !(len == 2 as int32_t
            && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\\' as i32)
    {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, pos),
            b"only one char allowed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*out).kind = (if is_char as ::core::ffi::c_int != 0 {
        EcsTokChar as ::core::ffi::c_int
    } else {
        EcsTokString as ::core::ffi::c_int
    }) as ecs_token_kind_t;
    (*out).value = flecs_tokenizer_copy(
        parser,
        pos.offset(1 as ::core::ffi::c_int as isize),
        end,
    );
    return end.offset(1 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn flecs_tokenizer_set_pos(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) {
    (*parser).pos = if !(*parser).fixed_pos.is_null() {
        (*parser).fixed_pos
    } else {
        pos
    };
    if (*parser).stmt_pos.is_null() {
        (*parser).stmt_pos = (*parser).pos;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_tokenizer_line(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut out: *mut ecs_token_t,
    mut stmt_end: bool,
) -> *const ::core::ffi::c_char {
    pos = flecs_scan_whitespace(parser, pos);
    let mut start: *const ::core::ffi::c_char = pos;
    flecs_tokenizer_set_pos(parser, pos);
    while *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
        && *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\n' as i32
    {
        if stmt_end as ::core::ffi::c_int != 0
            && (*pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == ';' as i32 || flecs_is_comment(pos) as ::core::ffi::c_int != 0)
        {
            break;
        }
        pos = pos.offset(1);
    }
    let mut end: *const ::core::ffi::c_char = pos;
    while end != start
        && *(*__ctype_b_loc())
            .offset(
                *end.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        end = end.offset(-1);
    }
    (*out).kind = EcsTokString;
    (*out).value = flecs_tokenizer_copy(parser, start, end);
    (*parser).token_keep = (*parser).token_cur;
    return pos;
}
unsafe extern "C" fn flecs_token_scan(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut out: *mut ecs_token_t,
    mut is_lookahead: bool,
) -> *const ::core::ffi::c_char {
    if pos.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    pos = flecs_scan_whitespace_and_comment(
        parser,
        pos,
        ::core::ptr::null_mut::<bool>(),
    );
    if pos.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if !is_lookahead {
        flecs_tokenizer_set_pos(parser, pos);
    }
    (*out).kind = EcsTokUnknown;
    (*out).value = ::core::ptr::null::<::core::ffi::c_char>();
    if *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
    {
        (*out).kind = EcsTokEnd;
        return pos;
    } else if *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '\n' as i32
    {
        (*out).kind = EcsTokNewline;
        loop {
            pos = flecs_scan_whitespace_and_comment(
                parser,
                pos.offset(1 as ::core::ffi::c_int as isize),
                ::core::ptr::null_mut::<bool>(),
            );
            if !(!pos.is_null()
                && *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\n' as i32)
            {
                break;
            }
        }
        return pos;
    } else if *(*__ctype_b_loc())
        .offset(
            *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        return flecs_script_number(parser, pos, out)
    }
    let mut ch: ::core::ffi::c_uchar = *pos.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar;
    if (ch as ::core::ffi::c_int) < 128 as ::core::ffi::c_int {
        let mut i: int32_t = 0 as int32_t;
        while i < 2 as int32_t {
            let mut kind: ecs_token_kind_t = flecs_token_pairs[ch as usize][i as usize];
            if kind as ::core::ffi::c_uint != 0
                && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == *flecs_tokens[kind as usize]
                        .spelling
                        .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            {
                (*out).kind = kind;
                (*out).value = flecs_tokens[kind as usize].spelling;
                return pos.offset(2 as ::core::ffi::c_int as isize);
            }
            i += 1;
        }
        if !flecs_tokens[ch as usize].spelling.is_null()
            && *flecs_tokens[ch as usize]
                .spelling
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == ch as ::core::ffi::c_int
        {
            (*out).kind = ch as ecs_token_kind_t;
            (*out).value = flecs_tokens[ch as usize].spelling;
            return pos.offset(1 as ::core::ffi::c_int as isize);
        }
    }
    if *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\'' as i32
        || *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '"' as i32
        || *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '`' as i32
    {
        return flecs_script_string(parser, pos, out)
    } else if flecs_script_is_identifier(*pos.offset(0 as ::core::ffi::c_int as isize)) {
        pos = flecs_tokenizer_identifier(parser, pos, out);
        let mut k: ecs_token_kind_t = EcsTokKeywordWith;
        while !pos.is_null() && !(*out).value.is_null()
            && (k as ::core::ffi::c_uint)
                < EcsTokLast as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if strcmp((*out).value, flecs_tokens[k as usize].spelling) == 0 {
                (*parser).token_cur = (*out).value as uintptr_t
                    as *mut ::core::ffi::c_char;
                (*out).kind = k;
                (*out).value = flecs_tokens[k as usize].spelling;
            }
            k += 1;
        }
        return pos;
    }
    ecs_parser_error_(
        (*parser).name,
        (*parser).code,
        flecs_parser_errpos(parser, pos),
        b"unknown token '%c'\0" as *const u8 as *const ::core::ffi::c_char,
        *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
    );
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_token(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut out: *mut ecs_token_t,
    mut is_lookahead: bool,
) -> *const ::core::ffi::c_char {
    let mut result: *const ::core::ffi::c_char = flecs_token_scan(
        parser,
        pos,
        out,
        is_lookahead,
    );
    if !result.is_null() && !is_lookahead {
        (*parser).token_keep = (*parser).token_cur;
    }
    if !result.is_null()
        && (*out).kind as ::core::ffi::c_uint
            != EcsTokNewline as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*out).kind as ::core::ffi::c_uint
            != EcsTokEnd as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*parser).token_ends[((*parser).token_ends_i & 7 as int32_t) as usize] = result;
        (*parser).token_ends_i += 1;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_token_restore(
    mut parser: *mut ecs_parser_t,
    mut token_cur: *const ::core::ffi::c_char,
) {
    if token_cur > (*parser).token_keep as *const ::core::ffi::c_char {
        (*parser).token_cur = token_cur as uintptr_t as *mut ::core::ffi::c_char;
    } else {
        (*parser).token_cur = (*parser).token_keep;
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_parser_stmt_end(
    mut parser: *const ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < 8 as int32_t {
        let mut cur: *const ::core::ffi::c_char = (*parser).token_ends[i as usize];
        if !cur.is_null() && cur <= pos && (end.is_null() || cur > end) {
            end = cur;
        }
        i += 1;
    }
    if end.is_null() {
        end = pos;
    }
    return end;
}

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
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    static mut ecs_os_api: ecs_os_api_t;
    static EcsWorld: ecs_entity_t;
    static EcsOnSet: ecs_entity_t;
    static EcsPreFrame: ecs_entity_t;
    fn ecs_get_build_info() -> *const ecs_build_info_t;
    fn ecs_get_world_info(world: *const ecs_world_t) -> *const ecs_world_info_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_ensure_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_modified_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    );
    fn ecs_set_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
        ptr: *const ::core::ffi::c_void,
    );
    fn ecs_lookup(
        world: *const ecs_world_t,
        path: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_component_init(
        world: *mut ecs_world_t,
        desc: *const ecs_component_desc_t,
    ) -> ecs_entity_t;
    fn ecs_observer_init(
        world: *mut ecs_world_t,
        desc: *const ecs_observer_desc_t,
    ) -> ecs_entity_t;
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_set_target_fps(world: *mut ecs_world_t, fps: ::core::ffi::c_float);
    fn ecs_set_time_scale(world: *mut ecs_world_t, scale: ::core::ffi::c_float);
    fn ecs_system_init(
        world: *mut ecs_world_t,
        desc: *const ecs_system_desc_t,
    ) -> ecs_entity_t;
    static mut EcsSeconds: ecs_entity_t;
    static mut EcsHertz: ecs_entity_t;
    static FLECS_IDecs_u32_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_i64_tID_: ecs_entity_t;
    static FLECS_IDecs_f64_tID_: ecs_entity_t;
    fn ecs_struct_init(
        world: *mut ecs_world_t,
        desc: *const ecs_struct_desc_t,
    ) -> ecs_entity_t;
    fn flecs_entity_index_count(index: *const ecs_entity_index_t) -> int32_t;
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
pub struct ecs_observer_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub query: ecs_query_desc_t,
    pub events: [ecs_entity_t; 8],
    pub yield_existing: bool,
    pub global_observer: bool,
    pub callback: ecs_iter_action_t,
    pub run: ecs_run_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub run_ctx_free: ecs_ctx_free_t,
    pub last_event_id: *mut int32_t,
    pub term_index_: int8_t,
    pub flags_: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_build_info_t {
    pub compiler: *const ::core::ffi::c_char,
    pub addons: *mut *const ::core::ffi::c_char,
    pub flags: *mut *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub version_major: int16_t,
    pub version_minor: int16_t,
    pub version_patch: int16_t,
    pub debug: bool,
    pub sanitize: bool,
    pub perf_trace: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_system_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub query: ecs_query_desc_t,
    pub phase: ecs_entity_t,
    pub callback: ecs_iter_action_t,
    pub run: ecs_run_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub run_ctx_free: ecs_ctx_free_t,
    pub interval: ::core::ffi::c_float,
    pub rate: int32_t,
    pub tick_source: ecs_entity_t,
    pub multi_threaded: bool,
    pub immediate: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsWorldSummary {
    pub target_fps: ::core::ffi::c_double,
    pub time_scale: ::core::ffi::c_double,
    pub fps: ::core::ffi::c_double,
    pub frame_time_total: ::core::ffi::c_double,
    pub system_time_total: ::core::ffi::c_double,
    pub merge_time_total: ::core::ffi::c_double,
    pub entity_count: int64_t,
    pub table_count: int64_t,
    pub frame_count: int64_t,
    pub command_count: int64_t,
    pub merge_count: int64_t,
    pub systems_ran_total: int64_t,
    pub observers_ran_total: int64_t,
    pub queries_ran_total: int64_t,
    pub tag_count: int32_t,
    pub component_count: int32_t,
    pub pair_count: int32_t,
    pub frame_time_frame: ::core::ffi::c_double,
    pub system_time_frame: ::core::ffi::c_double,
    pub merge_time_frame: ::core::ffi::c_double,
    pub merge_count_frame: int64_t,
    pub systems_ran_frame: int64_t,
    pub observers_ran_frame: int64_t,
    pub queries_ran_frame: int64_t,
    pub command_count_frame: int64_t,
    pub simulation_time: ::core::ffi::c_double,
    pub uptime: uint32_t,
    pub build_info: ecs_build_info_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_member_value_range_t {
    pub min: ::core::ffi::c_double,
    pub max: ::core::ffi::c_double,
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
pub struct ecs_struct_desc_t {
    pub entity: ecs_entity_t,
    pub members: [ecs_member_t; 32],
    pub create_member_entities: bool,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut FLECS_IDEcsWorldSummaryID_: ecs_entity_t = 0;
unsafe extern "C" fn flecs_copy_world_summary(
    mut world: *mut ecs_world_t,
    mut dst: *mut EcsWorldSummary,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/world_summary.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            18 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/world_summary.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                18 as ::core::ffi::c_uint,
                b"void flecs_copy_world_summary(ecs_world_t *, EcsWorldSummary *)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/stats/world_summary.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            18 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/addons/stats/world_summary.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                18 as ::core::ffi::c_uint,
                b"void flecs_copy_world_summary(ecs_world_t *, EcsWorldSummary *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut info: *const ecs_world_info_t = ecs_get_world_info(world);
    (*dst).target_fps = (*info).target_fps as ::core::ffi::c_double;
    (*dst).time_scale = (*info).time_scale as ::core::ffi::c_double;
    (*dst).fps = 1.0f64 / (*info).delta_time_raw as ::core::ffi::c_double;
    (*dst).frame_time_frame = (*info).frame_time_total as ::core::ffi::c_double
        - (*dst).frame_time_total;
    (*dst).system_time_frame = (*info).system_time_total as ::core::ffi::c_double
        - (*dst).system_time_total;
    (*dst).merge_time_frame = (*info).merge_time_total as ::core::ffi::c_double
        - (*dst).merge_time_total;
    (*dst).merge_count_frame = (*info).merge_count_total - (*dst).merge_count;
    (*dst).systems_ran_frame = (*info).systems_ran_total - (*dst).systems_ran_total;
    (*dst).observers_ran_frame = (*info).observers_ran_total
        - (*dst).observers_ran_total;
    (*dst).queries_ran_frame = (*info).queries_ran_total - (*dst).queries_ran_total;
    let mut command_count: int64_t = (*info).cmd.add_count + (*info).cmd.remove_count
        + (*info).cmd.delete_count + (*info).cmd.clear_count + (*info).cmd.set_count
        + (*info).cmd.ensure_count + (*info).cmd.modified_count
        + (*info).cmd.discard_count + (*info).cmd.event_count + (*info).cmd.other_count;
    (*dst).command_count_frame = command_count - (*dst).command_count;
    (*dst).frame_time_total = (*info).frame_time_total as ::core::ffi::c_double;
    (*dst).system_time_total = (*info).system_time_total as ::core::ffi::c_double;
    (*dst).merge_time_total = (*info).merge_time_total as ::core::ffi::c_double;
    (*dst).entity_count = flecs_entity_index_count(&raw mut (*world).store.entity_index)
        as int64_t;
    (*dst).table_count = flecs_sparse_count(&raw mut (*world).store.tables) as int64_t;
    (*dst).frame_count = (*info).frame_count_total;
    (*dst).command_count = command_count;
    (*dst).merge_count = (*info).merge_count_total;
    (*dst).systems_ran_total = (*info).systems_ran_total;
    (*dst).observers_ran_total = (*info).observers_ran_total;
    (*dst).queries_ran_total = (*info).queries_ran_total;
    (*dst).tag_count = (*info).tag_id_count;
    (*dst).component_count = (*info).component_id_count;
    (*dst).pair_count = (*info).pair_id_count;
    (*dst).simulation_time += (*info).delta_time as ::core::ffi::c_double;
    let mut now: ecs_time_t = ecs_time_t { sec: 0, nanosec: 0 };
    ecs_os_api.get_time_.expect("non-null function pointer")(&raw mut now);
    (*dst).uptime = now.sec.wrapping_sub((*info).creation_time);
    (*dst).build_info = *ecs_get_build_info();
}
unsafe extern "C" fn UpdateWorldSummary(mut it: *mut ecs_iter_t) {
    let mut summary: *mut EcsWorldSummary = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsWorldSummary>() as size_t,
        0 as int8_t,
    ) as *mut EcsWorldSummary;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_copy_world_summary(
            (*it).world,
            summary.offset(i as isize) as *mut EcsWorldSummary,
        );
        i += 1;
    }
}
unsafe extern "C" fn OnSetWorldSummary(mut it: *mut ecs_iter_t) {
    let mut summary: *mut EcsWorldSummary = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsWorldSummary>() as size_t,
        0 as int8_t,
    ) as *mut EcsWorldSummary;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_set_target_fps(
            (*it).world,
            (*summary.offset(i as isize)).target_fps as ::core::ffi::c_float,
        );
        ecs_set_time_scale(
            (*it).world,
            (*summary.offset(i as isize)).time_scale as ::core::ffi::c_float,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn FlecsWorldSummaryImport(mut world: *mut ecs_world_t) {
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
    edesc.id = FLECS_IDEcsWorldSummaryID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsWorldSummary\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsWorldSummary\0" as *const u8 as *const ::core::ffi::c_char;
    desc.entity = ecs_entity_init(world, &raw mut edesc);
    desc.type_0.size = ::core::mem::size_of::<EcsWorldSummary>() as ecs_size_t;
    desc.type_0.alignment = ::core::mem::align_of::<EcsWorldSummary>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsWorldSummaryID_ = ecs_component_init(world, &raw mut desc);
    if !(FLECS_IDEcsWorldSummaryID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsWorldSummary) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/stats/world_summary.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            95 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsWorldSummary\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if FLECS_IDEcsWorldSummaryID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsWorldSummaryID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/stats/world_summary.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                95 as ::core::ffi::c_uint,
                b"void FlecsWorldSummaryImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut build_info: ecs_entity_t = ecs_lookup(
        world,
        b"flecs.core.BuildInfo\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut fresh0: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsWorldSummaryID_,
        members: [
            ecs_member_t {
                name: b"target_fps\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsHertz,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"time_scale\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"fps\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsHertz,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"frame_time_total\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsSeconds,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"system_time_total\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsSeconds,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"merge_time_total\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsSeconds,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"entity_count\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"table_count\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"frame_count\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"command_count\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"merge_count\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"systems_ran_total\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"observers_ran_total\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"queries_ran_total\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"tag_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"component_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"pair_count\0" as *const u8 as *const ::core::ffi::c_char,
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
                name: b"frame_time_frame\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsSeconds,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"system_time_frame\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsSeconds,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"merge_time_frame\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsSeconds,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"merge_count_frame\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"systems_ran_frame\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"observers_ran_frame\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"queries_ran_frame\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"command_count_frame\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i64_tID_,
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
                name: b"simulation_time\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_f64_tID_,
                count: 0,
                offset: 0,
                unit: EcsSeconds,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"uptime\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_u32_tID_,
                count: 0,
                offset: 0,
                unit: EcsSeconds,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                warning_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                size: 0,
                member: 0,
            },
            ecs_member_t {
                name: b"build_info\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: build_info,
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
    ecs_struct_init(world, &raw mut fresh0);
    let mut info: *const ecs_world_info_t = ecs_get_world_info(world);
    let mut fresh1: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"UpdateWorldSummary\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh2: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0,
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh1),
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: FLECS_IDEcsWorldSummaryID_ as ecs_id_t,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
            ],
            expr: ::core::ptr::null::<::core::ffi::c_char>(),
            cache_kind: EcsQueryCacheDefault,
            flags: 0,
            order_by_callback: None,
            order_by_table_callback: None,
            order_by: 0,
            group_by: 0,
            group_by_callback: None,
            on_group_create: None,
            on_group_delete: None,
            group_by_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            group_by_ctx_free: None,
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ctx_free: None,
            binding_ctx_free: None,
            entity: 0,
        },
        phase: EcsPreFrame,
        callback: Some(
            UpdateWorldSummary as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ),
        run: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        interval: 0.,
        rate: 0,
        tick_source: 0,
        multi_threaded: false,
        immediate: false,
    };
    ecs_system_init(world, &raw mut fresh2);
    let mut fresh3: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: FLECS_IDEcsWorldSummaryID_ as ecs_id_t,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
                ecs_term_t {
                    id: 0,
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
                },
            ],
            expr: ::core::ptr::null::<::core::ffi::c_char>(),
            cache_kind: EcsQueryCacheDefault,
            flags: 0,
            order_by_callback: None,
            order_by_table_callback: None,
            order_by: 0,
            group_by: 0,
            group_by_callback: None,
            on_group_create: None,
            on_group_delete: None,
            group_by_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            group_by_ctx_free: None,
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ctx_free: None,
            binding_ctx_free: None,
            entity: 0,
        },
        events: [EcsOnSet, 0, 0, 0, 0, 0, 0, 0],
        yield_existing: false,
        global_observer: 1 as ::core::ffi::c_int != 0,
        callback: Some(OnSetWorldSummary as unsafe extern "C" fn(*mut ecs_iter_t) -> ()),
        run: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        last_event_id: ::core::ptr::null_mut::<int32_t>(),
        term_index_: 0,
        flags_: 0,
    };
    ecs_observer_init(world, &raw mut fresh3);
    let mut fresh4: EcsWorldSummary = EcsWorldSummary {
        target_fps: (*info).target_fps as ::core::ffi::c_double,
        time_scale: (*info).time_scale as ::core::ffi::c_double,
        fps: 0.,
        frame_time_total: 0.,
        system_time_total: 0.,
        merge_time_total: 0.,
        entity_count: 0,
        table_count: 0,
        frame_count: 0,
        command_count: 0,
        merge_count: 0,
        systems_ran_total: 0,
        observers_ran_total: 0,
        queries_ran_total: 0,
        tag_count: 0,
        component_count: 0,
        pair_count: 0,
        frame_time_frame: 0.,
        system_time_frame: 0.,
        merge_time_frame: 0.,
        merge_count_frame: 0,
        systems_ran_frame: 0,
        observers_ran_frame: 0,
        queries_ran_frame: 0,
        command_count_frame: 0,
        simulation_time: 0.,
        uptime: 0,
        build_info: ecs_build_info_t {
            compiler: ::core::ptr::null::<::core::ffi::c_char>(),
            addons: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            flags: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            version: ::core::ptr::null::<::core::ffi::c_char>(),
            version_major: 0,
            version_minor: 0,
            version_patch: 0,
            debug: false,
            sanitize: false,
            perf_trace: false,
        },
    };
    ecs_set_id(
        world,
        EcsWorld,
        FLECS_IDEcsWorldSummaryID_ as ecs_id_t,
        ::core::mem::size_of::<EcsWorldSummary>() as size_t,
        &raw mut fresh4 as *const ::core::ffi::c_void,
    );
    let mut summary: *mut EcsWorldSummary = ecs_ensure_id(
        world,
        EcsWorld,
        FLECS_IDEcsWorldSummaryID_ as ecs_id_t,
        ::core::mem::size_of::<EcsWorldSummary>() as size_t,
    ) as *mut EcsWorldSummary;
    flecs_copy_world_summary(world, summary);
    ecs_modified_id(world, EcsWorld, FLECS_IDEcsWorldSummaryID_ as ecs_id_t);
}

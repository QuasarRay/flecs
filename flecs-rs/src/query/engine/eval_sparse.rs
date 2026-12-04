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
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn flecs_sparse_has(sparse: *const ecs_sparse_t, id: uint64_t) -> bool;
    fn flecs_sparse_get(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_ids(sparse: *const ecs_sparse_t) -> *const uint64_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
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
    fn flecs_op_ctx_(ctx: *const ecs_query_run_ctx_t) -> *mut ecs_query_op_ctx_t;
    fn flecs_reset_source_set_flag(it: *mut ecs_iter_t, field_index: int32_t);
    fn flecs_query_get_range(
        op: *const ecs_query_op_t,
        ref_0: *const ecs_query_ref_t,
        ref_kind: ecs_flags16_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_table_range_t;
    fn flecs_query_var_set_range(
        op: *const ecs_query_op_t,
        var_id: ecs_var_id_t,
        table: *mut ecs_table_t,
        offset: int32_t,
        count: int32_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_query_src_set_single(
        op: *const ecs_query_op_t,
        row: int32_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_query_src_set_range(
        op: *const ecs_query_op_t,
        range: *const ecs_table_range_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_query_set_vars_w_var_refs(
        op: *const ecs_query_op_t,
        id: ecs_id_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_get_ref_range(
        ref_0: *const ecs_query_ref_t,
        flag: ecs_flags16_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_table_range_t;
    fn flecs_query_op_get_id(
        op: *const ecs_query_op_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_id_t;
    fn flecs_query_table_filter(
        table: *mut ecs_table_t,
        other: ecs_query_lbl_t,
        filter_mask: ecs_flags32_t,
    ) -> bool;
    fn flecs_query_up_select(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
        trav_kind: ecs_query_up_select_trav_kind_t,
        kind: ecs_query_up_select_kind_t,
    ) -> bool;
    fn flecs_query_up_with(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_ref_flags(flags: ecs_flags16_t, kind: ecs_flags16_t) -> ecs_flags16_t;
    fn flecs_ref_is_written(
        op: *const ecs_query_op_t,
        ref_0: *const ecs_query_ref_t,
        kind: ecs_flags16_t,
        written: uint64_t,
    ) -> bool;
    fn flecs_iter_calloc(
        it: *mut ecs_iter_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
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
pub struct ecs_query_run_ctx_t {
    pub written: *mut uint64_t,
    pub op_index: ecs_query_lbl_t,
    pub vars: *mut ecs_var_t,
    pub op_ctx: *mut ecs_query_op_ctx_t,
    pub query_vars: *const ecs_query_var_t,
    pub it: *mut ecs_iter_t,
    pub world: *mut ecs_world_t,
    pub query: *const ecs_query_impl_t,
    pub qit: *mut ecs_query_iter_t,
}
pub type ecs_query_up_select_kind_t = ::core::ffi::c_uint;
pub const FlecsQueryUpSelectSparse: ecs_query_up_select_kind_t = 1;
pub const FlecsQueryUpSelectDefault: ecs_query_up_select_kind_t = 0;
pub type ecs_query_up_select_trav_kind_t = ::core::ffi::c_uint;
pub const FlecsQueryUpSelectSelfUp: ecs_query_up_select_trav_kind_t = 1;
pub const FlecsQueryUpSelectUp: ecs_query_up_select_trav_kind_t = 0;
pub const EcsIdExclusive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsTermMatchAny: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsTableIsPrefab: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsTableIsDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_uint;
pub const EcsTableNotQueryable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const EcsQueryIsEntity: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const EcsQueryIsVar: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const EcsQuerySrc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EcsQueryFirst: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EcsQuerySecond: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FLECS_QUERY_SPARSE_BATCH_SIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn flecs_query_set_vars(
    mut op: *const ecs_query_op_t,
    mut id: ecs_id_t,
    mut ctx: *const ecs_query_run_ctx_t,
) {
    if (*op).flags as ::core::ffi::c_int
        & (EcsQueryIsVar << EcsQueryFirst | EcsQueryIsVar << EcsQuerySecond) != 0
    {
        flecs_query_set_vars_w_var_refs(op, id, ctx);
    }
}
unsafe extern "C" fn flecs_query_sparse_init_sparse(
    mut op_ctx: *mut ecs_query_sparse_ctx_t,
    mut cr: *mut ecs_component_record_t,
) -> bool {
    if cr.is_null() {
        return false_0 != 0;
    }
    if (*cr).flags & (1 as ecs_flags32_t) << 22 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->flags & EcsIdDontFragment\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            18 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*cr).flags & (1 as ecs_flags32_t) << 22 as ::core::ffi::c_int != 0 {} else {
            __assert_fail(
                b"cr->flags & (1u << 22)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                18 as ::core::ffi::c_uint,
                b"_Bool flecs_query_sparse_init_sparse(ecs_query_sparse_ctx_t *, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*op_ctx).sparse = (*cr).sparse as *mut ecs_sparse_t;
    if (*op_ctx).sparse.is_null() {
        return false_0 != 0;
    }
    let mut count: int32_t = flecs_sparse_count((*op_ctx).sparse);
    if count == 0 {
        return false_0 != 0;
    }
    (*op_ctx).cur = count;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_sparse_init_range(
    mut op: *const ecs_query_op_t,
    mut ctx: *const ecs_query_run_ctx_t,
    mut op_ctx: *mut ecs_query_sparse_ctx_t,
) {
    let mut range: ecs_table_range_t = flecs_get_ref_range(
        &raw const (*op).src,
        flecs_query_ref_flags(
            (*op).flags as ecs_flags16_t,
            EcsQuerySrc as ecs_flags16_t,
        ),
        ctx,
    );
    if range.count == 0 {
        range.count = ecs_table_count(range.table);
    }
    (*op_ctx).range = range;
    (*op_ctx).cur = range.offset - 1 as int32_t;
}
unsafe extern "C" fn flecs_query_sparse_next_entity(
    mut op: *const ecs_query_op_t,
    mut ctx: *const ecs_query_run_ctx_t,
    mut op_ctx: *mut ecs_query_sparse_ctx_t,
    mut not: bool,
    mut ptr_out: *mut *mut ::core::ffi::c_void,
) -> bool {
    let mut e: ecs_entity_t = 0;
    let mut result: bool = false;
    let mut end: int32_t = (*op_ctx).range.count + (*op_ctx).range.offset;
    let mut entities: *const ecs_entity_t = ecs_table_entities((*op_ctx).range.table);
    loop {
        (*op_ctx).cur += 1;
        if (*op_ctx).cur == end {
            flecs_query_src_set_range(op, &raw mut (*op_ctx).range, ctx);
            return false_0 != 0;
        }
        e = *entities.offset((*op_ctx).cur as isize);
        result = false;
        if !ptr_out.is_null() {
            let mut ptr: *mut ::core::ffi::c_void = flecs_sparse_get(
                (*op_ctx).sparse,
                (*(*op_ctx).sparse).size,
                e as uint64_t,
            );
            result = !ptr.is_null();
            *ptr_out = ptr;
        } else {
            result = flecs_sparse_has((*op_ctx).sparse, e as uint64_t);
        }
        if not {
            result = !result;
        }
        if result {
            break;
        }
    }
    if ptr_out.is_null()
        && (*op).flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0
        && (*op).src.var == 0
    {
        let mut start: int32_t = (*op_ctx).cur;
        while ((*op_ctx).cur + 1 as int32_t) < end {
            result = flecs_sparse_has(
                (*op_ctx).sparse,
                *entities.offset(((*op_ctx).cur + 1 as int32_t) as isize) as uint64_t,
            );
            if not {
                result = !result;
            }
            if !result {
                break;
            }
            (*op_ctx).cur += 1;
        }
        if (*op_ctx).cur != start {
            let mut range: ecs_table_range_t = ecs_table_range_t {
                table: (*op_ctx).range.table,
                offset: start,
                count: (*op_ctx).cur - start + 1 as int32_t,
            };
            flecs_query_src_set_range(op, &raw mut range, ctx);
            return true_0 != 0;
        }
    }
    flecs_query_src_set_single(op, (*op_ctx).cur, ctx);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_sparse_select_id(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut table_mask: ecs_flags32_t,
    mut id: ecs_id_t,
) -> bool {
    let mut sparse_ids: *const uint64_t = ::core::ptr::null::<uint64_t>();
    let mut e: ecs_entity_t = 0;
    let mut r: *mut ecs_record_t = ::core::ptr::null_mut::<ecs_record_t>();
    let mut table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
    let mut row: int32_t = 0;
    let mut count: int32_t = 0;
    let mut op_ctx: *mut ecs_query_sparse_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .sparse;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut field_index: int8_t = (*op).field_index;
    if !redo {
        let mut cr: *mut ecs_component_record_t = flecs_components_get((*ctx).world, id);
        if !flecs_query_sparse_init_sparse(op_ctx, cr) {
            return false_0 != 0;
        }
    }
    loop {
        let fresh0 = (*op_ctx).cur;
        (*op_ctx).cur = (*op_ctx).cur - 1;
        if fresh0 == 0 {
            return false_0 != 0;
        }
        if !((*op_ctx).cur >= 0 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"op_ctx->cur >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                144 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*op_ctx).cur >= 0 as int32_t {} else {
                __assert_fail(
                    b"op_ctx->cur >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    144 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_sparse_select_id(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, ecs_flags32_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*op_ctx).cur < flecs_sparse_count((*op_ctx).sparse)) {
            ecs_assert_log_(
                1 as int32_t,
                b"op_ctx->cur < flecs_sparse_count(op_ctx->sparse)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                146 as int32_t,
                b"sparse iterator invalidated while iterating\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*op_ctx).cur < flecs_sparse_count((*op_ctx).sparse) {} else {
                __assert_fail(
                    b"op_ctx->cur < flecs_sparse_count(op_ctx->sparse)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    146 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_sparse_select_id(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, ecs_flags32_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        sparse_ids = flecs_sparse_ids((*op_ctx).sparse);
        e = *sparse_ids.offset((*op_ctx).cur as isize) as ecs_entity_t;
        r = flecs_entities_get((*ctx).world, e);
        table = (*r).table;
        row = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
        count = 1 as int32_t;
        if !flecs_query_table_filter(table, (*op).other, table_mask) {
            break;
        }
    }
    while (*op).src.var == 0 && (*op_ctx).cur > 0 as int32_t {
        let mut r_next: *mut ecs_record_t = flecs_entities_get(
            (*ctx).world,
            *sparse_ids.offset(((*op_ctx).cur - 1 as int32_t) as isize) as ecs_entity_t,
        );
        if (*r_next).table != table {
            break;
        }
        let mut row_next: int32_t = ((*r_next).row & 0x7ffffff as uint32_t) as int32_t;
        if row_next == row - 1 as int32_t {
            row -= 1;
        } else if row_next != row + count {
            break;
        }
        count += 1;
        (*op_ctx).cur -= 1;
    }
    flecs_query_var_set_range(op, (*op).src.var, table, row, count, ctx);
    *(*it).ids.offset(field_index as isize) = id;
    flecs_query_set_vars(op, *(*it).ids.offset(field_index as isize), ctx);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_sparse_with_id(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut not: bool,
    mut cr: *mut ecs_component_record_t,
    mut ptr_out: *mut *mut ::core::ffi::c_void,
) -> bool {
    let mut op_ctx: *mut ecs_query_sparse_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .sparse;
    if !redo {
        if !flecs_query_sparse_init_sparse(op_ctx, cr) {
            (*op_ctx).sparse = ::core::ptr::null_mut::<ecs_sparse_t>();
            (*op_ctx).range.table = ::core::ptr::null_mut::<ecs_table_t>();
            (*op_ctx).range.offset = 0 as ::core::ffi::c_int as int32_t;
            (*op_ctx).range.count = 0 as ::core::ffi::c_int as int32_t;
            return not;
        } else {
            flecs_query_sparse_init_range(op, ctx, op_ctx);
        }
    } else if (*op_ctx).range.table.is_null() {
        return false_0 != 0
    }
    return flecs_query_sparse_next_entity(op, ctx, op_ctx, not, ptr_out);
}
unsafe extern "C" fn flecs_query_sparse_with_exclusive(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut not: bool,
    mut id: ecs_id_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_sparse_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .sparse;
    if !redo {
        if !flecs_query_sparse_init_sparse(op_ctx, (*op_ctx).cr) {
            return false_0 != 0;
        }
    }
    let mut actual_id: ecs_id_t = (*(*op_ctx).cr).id;
    let mut tgt_ptr: *mut ::core::ffi::c_void = NULL;
    if flecs_query_sparse_with_id(op, redo, ctx, not, (*op_ctx).cr, &raw mut tgt_ptr) {
        if !not {
            let mut tgt: ecs_entity_t = *(tgt_ptr as *mut ecs_entity_t);
            let ref mut fresh1 = *(*(*ctx).it).ids.offset((*op).field_index as isize);
            *fresh1 = ECS_PAIR
                | ((((actual_id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_id_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(tgt as uint32_t as ecs_id_t);
            actual_id = *fresh1;
        }
        if not as ::core::ffi::c_int != 0
            || (*op).match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0
        {
            *(*(*ctx).it).ids.offset((*op).field_index as isize) = id;
        }
        flecs_query_set_vars(op, actual_id, ctx);
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_sparse_next_component(
    mut cr: *mut ecs_component_record_t,
    mut id: ecs_id_t,
) -> *mut ecs_component_record_t {
    let mut all: bool = id
        == ECS_PAIR
            | (EcsWildcard << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
    loop {
        if all {
            cr = (*cr).non_fragmenting.next as *mut ecs_component_record_t;
        } else if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard
        {
            cr = (*(*cr).pair).second.next as *mut ecs_component_record_t;
        } else {
            cr = (*(*cr).pair).first.next as *mut ecs_component_record_t;
        }
        if !(!cr.is_null()
            && ((*cr).flags & EcsIdDontFragment as ecs_flags32_t == 0
                || all as ::core::ffi::c_int != 0
                    && (!((*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                        == ECS_PAIR as ::core::ffi::c_ulonglong
                        || (*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                        || ecs_id_is_wildcard((*cr).id) as ::core::ffi::c_int != 0)))
        {
            break;
        }
    }
    return cr;
}
#[inline(always)]
unsafe extern "C" fn flecs_query_sparse_wildcard(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut id: ecs_id_t,
    mut select: bool,
    mut not: bool,
    mut table_mask: ecs_flags32_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_sparse_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .sparse;
    let mut all: bool = id
        == ECS_PAIR
            | (EcsWildcard << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
    if !redo {
        let mut cr: *mut ecs_component_record_t = if all as ::core::ffi::c_int != 0 {
            (*(*ctx).world).cr_non_fragmenting_head
        } else {
            flecs_components_get((*ctx).world, id)
        };
        if !cr.is_null() && all as ::core::ffi::c_int != 0 {
            if !((*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_PAIR as ::core::ffi::c_ulonglong
                || (*cr).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                || ecs_id_is_wildcard((*cr).id) as ::core::ffi::c_int != 0
            {
                cr = flecs_query_sparse_next_component(cr, id);
            }
        } else if !cr.is_null()
            && (select as ::core::ffi::c_int != 0
                || !not && (*cr).flags & EcsIdExclusive as ecs_flags32_t == 0)
        {
            cr = flecs_query_sparse_next_component(cr, id);
        }
        (*op_ctx).cr = cr;
        if cr.is_null() {
            return !all && not as ::core::ffi::c_int != 0;
        }
    }
    if !select && !all && !(*op_ctx).cr.is_null()
        && (*(*op_ctx).cr).flags & EcsIdExclusive as ecs_flags32_t != 0
    {
        return flecs_query_sparse_with_exclusive(op, redo, ctx, not, id);
    }
    while !(*op_ctx).cr.is_null() {
        let mut actual_id: ecs_id_t = (*(*op_ctx).cr).id;
        if !redo && !flecs_query_sparse_init_sparse(op_ctx, (*op_ctx).cr) {
            if !all && not as ::core::ffi::c_int != 0 {
                return true_0 != 0;
            }
            (*op_ctx).cr = flecs_query_sparse_next_component((*op_ctx).cr, id);
        } else {
            let mut result: bool = if select as ::core::ffi::c_int != 0 {
                flecs_query_sparse_select_id(op, true_0 != 0, ctx, table_mask, actual_id)
                    as ::core::ffi::c_int
            } else {
                flecs_query_sparse_with_id(
                    op,
                    redo,
                    ctx,
                    not,
                    (*op_ctx).cr,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                ) as ::core::ffi::c_int
            } != 0;
            if result {
                if !select {
                    *(*(*ctx).it).ids.offset((*op).field_index as isize) = actual_id;
                    flecs_query_set_vars(op, actual_id, ctx);
                }
                if !all
                    && (*op).match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0
                {
                    *(*(*ctx).it).ids.offset((*op).field_index as isize) = id;
                }
                return true_0 != 0;
            }
            (*op_ctx).cr = if !all && not as ::core::ffi::c_int != 0 {
                ::core::ptr::null_mut::<ecs_component_record_t>()
            } else {
                flecs_query_sparse_next_component((*op_ctx).cr, id)
            };
            redo = false_0 != 0;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_sparse_select(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut table_mask: ecs_flags32_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_sparse_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .sparse;
    let mut id: ecs_id_t = if redo as ::core::ffi::c_int != 0 {
        (*op_ctx).id
    } else {
        (*op_ctx).id = flecs_query_op_get_id(op, ctx);
        (*op_ctx).id
    };
    if ecs_id_is_wildcard(id) {
        return flecs_query_sparse_wildcard(
            op,
            redo,
            ctx,
            id,
            true_0 != 0,
            false_0 != 0,
            table_mask,
        );
    }
    return flecs_query_sparse_select_id(op, redo, ctx, table_mask, id);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_sparse_with(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut not: bool,
) -> bool {
    let mut op_ctx: *mut ecs_query_sparse_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .sparse;
    let mut id: ecs_id_t = if redo as ::core::ffi::c_int != 0 {
        (*op_ctx).id
    } else {
        (*op_ctx).id = flecs_query_op_get_id(op, ctx);
        (*op_ctx).id
    };
    if ecs_id_is_wildcard(id) {
        return flecs_query_sparse_wildcard(
            op,
            redo,
            ctx,
            id,
            false_0 != 0,
            not,
            0 as ecs_flags32_t,
        );
    }
    return flecs_query_sparse_with_id(
        op,
        redo,
        ctx,
        not,
        if redo as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<ecs_component_record_t>()
        } else {
            flecs_components_get((*ctx).world, id)
        },
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_sparse_up(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if flecs_ref_is_written(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        written,
    ) {
        return flecs_query_up_with(op, redo, ctx)
    } else {
        return flecs_query_up_select(
            op,
            redo,
            ctx,
            FlecsQueryUpSelectUp,
            FlecsQueryUpSelectSparse,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_sparse_self_up(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut result_0: bool = false;
    let mut current_block: u64;
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if flecs_ref_is_written(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        written,
    ) {
        let mut op_ctx: *mut ecs_query_sparse_ctx_t = &raw mut (*(flecs_op_ctx_
            as unsafe extern "C" fn(
                *const ecs_query_run_ctx_t,
            ) -> *mut ecs_query_op_ctx_t)(ctx))
            .is
            .sparse;
        let mut up_ctx: *mut ecs_query_up_ctx_t = &raw mut (*(flecs_op_ctx_
            as unsafe extern "C" fn(
                *const ecs_query_run_ctx_t,
            ) -> *mut ecs_query_op_ctx_t)(ctx))
            .is
            .up;
        let mut it: *mut ecs_iter_t = (*ctx).it;
        if !redo {
            (*op_ctx).self_0 = true_0 != 0;
        }
        if (*op_ctx).self_0 {
            let mut result: bool = flecs_query_sparse_with(op, redo, ctx, false_0 != 0);
            if result {
                if (*op).flags as ::core::ffi::c_int & EcsQueryIsEntity << EcsQuerySrc
                    != 0
                {
                    *(*it).sources.offset((*op).field_index as isize) = (*op).src.entity;
                } else {
                    *(*it).sources.offset((*op).field_index as isize) = 0
                        as ecs_entity_t;
                }
                flecs_reset_source_set_flag(it, (*op).field_index as int32_t);
                return true_0 != 0;
            }
            (*op_ctx).self_0 = false_0 != 0;
            redo = false_0 != 0;
        } else if (*up_ctx).cur == -(1 as int32_t) {
            return flecs_query_sparse_next_entity(
                op,
                ctx,
                op_ctx,
                true_0 != 0,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
            )
        }
        loop {
            if !flecs_query_up_with(op, redo, ctx) {
                return false_0 != 0;
            }
            if (*up_ctx).cur != -(1 as int32_t) {
                let mut row: ecs_table_range_t = flecs_query_get_range(
                    op,
                    &raw const (*op).src,
                    EcsQuerySrc as ecs_flags16_t,
                    ctx,
                );
                let mut e: ecs_entity_t = *ecs_table_entities(row.table)
                    .offset(row.offset as isize);
                if !(*op_ctx).sparse.is_null()
                    && flecs_sparse_has((*op_ctx).sparse, e as uint64_t)
                        as ::core::ffi::c_int != 0
                {
                    redo = true_0 != 0;
                } else {
                    return true_0 != 0
                }
            } else {
                flecs_query_sparse_init_range(op, ctx, op_ctx);
                return flecs_query_sparse_next_entity(
                    op,
                    ctx,
                    op_ctx,
                    true_0 != 0,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                );
            }
        }
    } else {
        let mut op_ctx_0: *mut ecs_query_sparse_ctx_t = &raw mut (*(flecs_op_ctx_
            as unsafe extern "C" fn(
                *const ecs_query_run_ctx_t,
            ) -> *mut ecs_query_op_ctx_t)(ctx))
            .is
            .sparse;
        if !redo {
            (*op_ctx_0).self_0 = true_0 != 0;
        }
        let mut up_redo: bool = true_0 != 0;
        if (*op_ctx_0).self_0 {
            let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
            if flecs_query_sparse_select_id(
                op,
                redo,
                ctx,
                EcsTableNotQueryable as ecs_flags32_t | EcsTableIsPrefab as ecs_flags32_t
                    | EcsTableIsDisabled as ecs_flags32_t,
                id,
            ) {
                return true_0 != 0;
            }
            (*op_ctx_0).self_0 = false_0 != 0;
            up_redo = false_0 != 0;
            current_block = 14832935472441733737;
        } else {
            current_block = 14136749492126903395;
        }
        loop {
            match current_block {
                14832935472441733737 => {
                    if !flecs_query_up_select(
                        op,
                        up_redo,
                        ctx,
                        FlecsQueryUpSelectUp,
                        FlecsQueryUpSelectSparse,
                    ) {
                        return false_0 != 0;
                    }
                    (*op_ctx_0).prev_cur = (*op_ctx_0).cur;
                    (*op_ctx_0).prev_range = (*op_ctx_0).range;
                    flecs_query_sparse_init_range(op, ctx, op_ctx_0);
                    current_block = 14136749492126903395;
                }
                _ => {
                    result_0 = flecs_query_sparse_next_entity(
                        op,
                        ctx,
                        op_ctx_0,
                        true_0 != 0,
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                    );
                    if result_0 {
                        break;
                    }
                    (*op_ctx_0).cur = (*op_ctx_0).prev_cur;
                    (*op_ctx_0).range = (*op_ctx_0).prev_range;
                    current_block = 14832935472441733737;
                }
            }
        }
        return true_0 != 0;
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_sparse(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if written as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << (*op).src.var as ::core::ffi::c_int != 0
    {
        return flecs_query_sparse_with(op, redo, ctx, false_0 != 0)
    } else {
        return flecs_query_sparse_select(
            op,
            redo,
            ctx,
            EcsTableNotQueryable as ecs_flags32_t | EcsTableIsPrefab as ecs_flags32_t
                | EcsTableIsDisabled as ecs_flags32_t,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_trivial_sparse_search(
    mut ctx: *const ecs_query_run_ctx_t,
    mut redo: bool,
) -> bool {
    let mut current_block: u64;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut q: *const ecs_query_t = &raw const (*(*ctx).query).pub_0;
    let mut op_ctx: *mut ecs_query_sparse_trivial_ctx_t = &raw mut (*(*ctx)
        .op_ctx
        .offset(0 as ::core::ffi::c_int as isize))
        .is
        .sparse_trivial;
    let mut i: int8_t = 0;
    let mut field_count: int8_t = (*q).field_count;
    if !redo {
        (*op_ctx).entities = flecs_iter_calloc(
            it,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t * 1024 as ecs_size_t,
            ::core::mem::align_of::<ecs_entity_t>() as int64_t as ecs_size_t,
        ) as *mut ecs_entity_t;
        if field_count as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            let mut cr: *mut ecs_component_record_t = flecs_components_get(
                (*ctx).world,
                *(*q).ids.offset(0 as ::core::ffi::c_int as isize),
            );
            if cr.is_null() || (*cr).sparse.is_null() {
                return false_0 != 0;
            }
            (*op_ctx).lead_sparse = (*cr).sparse as *mut ecs_sparse_t;
        } else {
            (*op_ctx).sparse = flecs_iter_calloc(
                it,
                ::core::mem::size_of::<*mut ecs_sparse_t>() as ecs_size_t
                    * field_count as ecs_size_t,
                ::core::mem::align_of::<*mut ecs_sparse_t>() as int64_t as ecs_size_t,
            ) as *mut *mut ecs_sparse_t;
            let mut lead: int8_t = 0 as int8_t;
            i = 0 as int8_t;
            while (i as ::core::ffi::c_int) < field_count as ::core::ffi::c_int {
                let mut cr_0: *mut ecs_component_record_t = flecs_components_get(
                    (*ctx).world,
                    *(*q).ids.offset(i as isize),
                );
                if cr_0.is_null() || (*cr_0).sparse.is_null() {
                    return false_0 != 0;
                }
                let ref mut fresh2 = *(*op_ctx).sparse.offset(i as isize);
                *fresh2 = (*cr_0).sparse as *mut ecs_sparse_t;
                if (**(*op_ctx).sparse.offset(i as isize)).count
                    < (**(*op_ctx).sparse.offset(lead as isize)).count
                {
                    lead = i;
                }
                i += 1;
            }
            (*op_ctx).lead_sparse = *(*op_ctx).sparse.offset(lead as isize);
            let ref mut fresh3 = *(*op_ctx).sparse.offset(lead as isize);
            *fresh3 = *(*op_ctx).sparse.offset(0 as ::core::ffi::c_int as isize);
            let ref mut fresh4 = *(*op_ctx)
                .sparse
                .offset(0 as ::core::ffi::c_int as isize);
            *fresh4 = (*op_ctx).lead_sparse;
        }
        (*op_ctx).cur = 0 as ::core::ffi::c_int as int32_t;
    }
    let mut lead_sparse: *mut ecs_sparse_t = (*op_ctx).lead_sparse;
    let mut ids: *const uint64_t = flecs_sparse_ids(lead_sparse);
    let mut cur: int32_t = (*op_ctx).cur;
    let mut count: int32_t = flecs_sparse_count(lead_sparse);
    let mut entities: *mut ecs_entity_t = (*op_ctx).entities;
    let mut n: int32_t = 0 as int32_t;
    if field_count as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        let mut prev_table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
        let mut filtered: bool = false_0 != 0;
        while cur < count && n < FLECS_QUERY_SPARSE_BATCH_SIZE as int32_t {
            let mut e: ecs_entity_t = *ids.offset(cur as isize) as ecs_entity_t;
            let mut r: *mut ecs_record_t = flecs_entities_get((*ctx).world, e);
            if r.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    564 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !r.is_null() {} else {
                    __assert_fail(
                        b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        564 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_trivial_sparse_search(const ecs_query_run_ctx_t *, _Bool)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut table: *mut ecs_table_t = (*r).table;
            if table.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    566 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if !table.is_null() {} else {
                    __assert_fail(
                        b"table != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        566 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_trivial_sparse_search(const ecs_query_run_ctx_t *, _Bool)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if table != prev_table {
                prev_table = table;
                filtered = (*table).flags
                    & (EcsTableNotQueryable as ecs_flags32_t
                        | EcsTableIsPrefab as ecs_flags32_t
                        | EcsTableIsDisabled as ecs_flags32_t) != 0;
            }
            if !filtered {
                let fresh5 = n;
                n = n + 1;
                *entities.offset(fresh5 as isize) = e;
            }
            cur += 1;
        }
    } else {
        while cur < count && n < FLECS_QUERY_SPARSE_BATCH_SIZE as int32_t {
            let mut e_0: ecs_entity_t = *ids.offset(cur as isize) as ecs_entity_t;
            i = 1 as int8_t;
            loop {
                if !((i as ::core::ffi::c_int) < field_count as ::core::ffi::c_int) {
                    current_block = 10150597327160359210;
                    break;
                }
                if !flecs_sparse_has(
                    *(*op_ctx).sparse.offset(i as isize),
                    e_0 as uint64_t,
                ) {
                    current_block = 15512526488502093901;
                    break;
                }
                i += 1;
            }
            match current_block {
                10150597327160359210 => {
                    let mut r_0: *mut ecs_record_t = flecs_entities_get(
                        (*ctx).world,
                        e_0,
                    );
                    if r_0.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            590 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_1: {
                        if !r_0.is_null() {} else {
                            __assert_fail(
                                b"r != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                590 as ::core::ffi::c_uint,
                                b"_Bool flecs_query_trivial_sparse_search(const ecs_query_run_ctx_t *, _Bool)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let mut table_0: *mut ecs_table_t = (*r_0).table;
                    if table_0.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"table != NULL\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            592 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_2: {
                        if !table_0.is_null() {} else {
                            __assert_fail(
                                b"table != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/engine/eval_sparse.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                592 as ::core::ffi::c_uint,
                                b"_Bool flecs_query_trivial_sparse_search(const ecs_query_run_ctx_t *, _Bool)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    if !((*table_0).flags
                        & (EcsTableNotQueryable as ecs_flags32_t
                            | EcsTableIsPrefab as ecs_flags32_t
                            | EcsTableIsDisabled as ecs_flags32_t) != 0)
                    {
                        let fresh6 = n;
                        n = n + 1;
                        *entities.offset(fresh6 as isize) = e_0;
                    }
                }
                _ => {}
            }
            cur += 1;
        }
    }
    (*op_ctx).cur = cur;
    if n == 0 {
        return false_0 != 0;
    }
    (*it).table = ::core::ptr::null_mut::<ecs_table_t>();
    (*it).offset = 0 as ::core::ffi::c_int as int32_t;
    (*it).count = n;
    (*it).entities = entities;
    return true_0 != 0;
}

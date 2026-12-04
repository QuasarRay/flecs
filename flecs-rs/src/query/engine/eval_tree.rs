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
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_iter(
        cr: *const ecs_component_record_t,
        iter_out: *mut ecs_table_cache_iter_t,
    ) -> bool;
    fn flecs_component_next(
        iter: *mut ecs_table_cache_iter_t,
    ) -> *const ecs_table_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    fn ecs_table_get_column(
        table: *const ecs_table_t,
        index: int32_t,
        offset: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_table_cache_iter(
        cache: *const ecs_table_cache_t,
        out: *mut ecs_table_cache_iter_t,
        empty_flags: ecs_flags32_t,
    ) -> bool;
    fn flecs_table_cache_next(
        it: *mut ecs_table_cache_iter_t,
    ) -> *const ecs_table_cache_elem_t;
    fn flecs_component_first_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_op_ctx_(ctx: *const ecs_query_run_ctx_t) -> *mut ecs_query_op_ctx_t;
    fn flecs_reset_source_set_flag(it: *mut ecs_iter_t, field_index: int32_t);
    fn flecs_query_get_range(
        op: *const ecs_query_op_t,
        ref_0: *const ecs_query_ref_t,
        ref_kind: ecs_flags16_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_table_range_t;
    fn flecs_query_var_reset(var_id: ecs_var_id_t, ctx: *const ecs_query_run_ctx_t);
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
    fn flecs_query_op_get_id(
        op: *const ecs_query_op_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_id_t;
    fn flecs_query_it_set_tr(
        it: *mut ecs_iter_t,
        field_index: int32_t,
        tr: *const ecs_table_record_t,
    );
    fn flecs_query_table_filter(
        table: *mut ecs_table_t,
        other: ecs_query_lbl_t,
        filter_mask: ecs_flags32_t,
    ) -> bool;
    fn flecs_query_and(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_and_any(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_with(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_select_w_id(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
        id: ecs_id_t,
        filter_mask: ecs_flags32_t,
    ) -> bool;
    fn flecs_query_up(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_self_up(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_up_init(
        op: *const ecs_query_op_t,
        ctx: *const ecs_query_run_ctx_t,
        op_ctx: *mut ecs_query_up_ctx_t,
    ) -> bool;
    fn flecs_query_up_parent_begin(
        op: *const ecs_query_op_t,
        ctx: *const ecs_query_run_ctx_t,
        op_ctx: *mut ecs_query_up_ctx_t,
        range: ecs_table_range_t,
    );
    fn flecs_query_up_parent_next(
        op: *const ecs_query_op_t,
        ctx: *const ecs_query_run_ctx_t,
        op_ctx: *mut ecs_query_up_ctx_t,
        up: *mut ecs_trav_up_t,
        found: *mut bool,
    ) -> bool;
    fn flecs_query_up_set_fields(
        op: *const ecs_query_op_t,
        ctx: *const ecs_query_run_ctx_t,
        op_ctx: *const ecs_query_up_ctx_t,
        up: *const ecs_trav_up_t,
    );
    fn flecs_query_up_with(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_self_up_with(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_ref_is_written(
        op: *const ecs_query_op_t,
        ref_0: *const ecs_query_ref_t,
        kind: ecs_flags16_t,
        written: uint64_t,
    ) -> bool;
    fn flecs_query_iter_set_id(
        it: *mut ecs_iter_t,
        field: int8_t,
        id: ecs_id_t,
    ) -> ecs_id_t;
    fn flecs_range_from_entity(
        world: *const ecs_world_t,
        e: ecs_entity_t,
    ) -> ecs_table_range_t;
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
pub const EcsIdOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_int;
pub const EcsTermMatchAny: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsTableIsPrefab: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsTableHasChildOf: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_uint;
pub const EcsTableHasParent: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsTableIsDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_uint;
pub const EcsTableNotQueryable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn flecs_component_has_non_fragmenting_childof(
    mut cr: *const ecs_component_record_t,
) -> bool {
    return (*cr).flags & EcsIdOrderedChildren as ecs_flags32_t != 0
        && (*(*cr).pair).non_fragmenting_child_count != 0;
}
pub const EcsQueryIsVar: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const EcsQuerySrc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EcsQueryFirst: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EcsQuerySecond: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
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
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_get_parents(
    mut range: ecs_table_range_t,
) -> *const EcsParent {
    let mut parent_column: int32_t = *(*range.table)
        .component_map
        .offset(FLECS_IDEcsParentID_ as isize) as int32_t;
    if !(parent_column > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"parent_column > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            14 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if parent_column > 0 as int32_t {} else {
            __assert_fail(
                b"parent_column > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                14 as ::core::ffi::c_uint,
                b"const EcsParent *flecs_query_tree_get_parents(ecs_table_range_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_table_get_column(range.table, parent_column - 1 as int32_t, range.offset)
        as *const EcsParent;
}
unsafe extern "C" fn flecs_query_children_need_filter(
    mut op: *const ecs_query_op_t,
    mut cr: *mut ecs_component_record_t,
) -> bool {
    let mut filter: uint32_t = flecs_ito_(
        ::core::mem::size_of::<uint32_t>() as size_t,
        flecs_signed_uint32_t__ != 0,
        ((*op).other as ::core::ffi::c_int) < 0 as ::core::ffi::c_int,
        (*op).other as uint64_t,
        b"illegal conversion from value (op->other) to type uint32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as uint32_t & (EcsTableIsDisabled as uint32_t | EcsTableIsPrefab as uint32_t);
    if filter == 0 {
        return false_0 != 0;
    }
    let mut pr: *mut ecs_pair_record_t = (*cr).pair;
    if filter & EcsTableIsDisabled as uint32_t != 0 && (*pr).disabled_children != 0
        || filter & EcsTableIsPrefab as uint32_t != 0 && (*pr).prefab_children != 0
    {
        return true_0 != 0;
    }
    let mut it: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
        elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        remaining: 0,
        cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        flags: 0,
    };
    if flecs_table_cache_iter(
        &raw mut (*cr).cache,
        &raw mut it,
        EcsTableNotEmpty as ecs_flags32_t,
    ) {
        let mut elem: *const ecs_table_cache_elem_t = ::core::ptr::null::<
            ecs_table_cache_elem_t,
        >();
        loop {
            elem = flecs_table_cache_next(&raw mut it);
            if elem.is_null() {
                break;
            }
            if (*(*elem).table).flags & filter as ecs_flags32_t != 0 {
                return true_0 != 0;
            }
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_tree_select_tgt(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut child: ecs_entity_t = 0;
    let mut range: ecs_table_range_t = ecs_table_range_t {
        table: ::core::ptr::null_mut::<ecs_table_t>(),
        offset: 0,
        count: 0,
    };
    let mut op_ctx: *mut ecs_query_tree_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree;
    loop {
        if redo {
            (*op_ctx).cur += 1;
            if (*op_ctx).cur >= (*op_ctx).range.count {
                return false_0 != 0;
            }
        }
        child = *(*op_ctx).entities.offset((*op_ctx).cur as isize);
        if !(child != 0 as ecs_entity_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"child != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                64 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if child != 0 as ecs_entity_t {} else {
                __assert_fail(
                    b"child != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    64 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_select_tgt(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        range = flecs_range_from_entity((*ctx).world, child);
        if !flecs_query_table_filter(
            range.table,
            (*op).other,
            EcsTableIsDisabled as ecs_flags32_t | EcsTableIsPrefab as ecs_flags32_t,
        ) {
            break;
        }
        redo = true_0 != 0;
    }
    flecs_query_var_set_range(
        op,
        (*op).src.var,
        range.table,
        range.offset,
        range.count,
        ctx,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_tree_with_children(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_tree_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree;
    let mut range: ecs_table_range_t = (*op_ctx).range;
    if redo {
        (*op_ctx).cur += 1;
    }
    while (*op_ctx).cur < (*op_ctx).count {
        let mut child: ecs_entity_t = *(*op_ctx).entities.offset((*op_ctx).cur as isize);
        let mut r: *mut ecs_record_t = flecs_entities_get((*ctx).world, child);
        if r.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                95 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !r.is_null() {} else {
                __assert_fail(
                    b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    95 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_with_children(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*r).table != range.table) {
            let mut row: int32_t = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
            if !(row < range.offset || row >= range.offset + range.count) {
                flecs_query_iter_set_id(
                    (*ctx).it,
                    (*op).field_index,
                    ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add((*op_ctx).tgt as uint32_t as ecs_id_t),
                );
                flecs_query_src_set_single(op, row, ctx);
                return true_0 != 0;
            }
        }
        (*op_ctx).cur += 1;
    }
    flecs_query_src_set_range(op, &raw mut (*op_ctx).range, ctx);
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_tree_with_parent(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut tgt: ecs_entity_t = 0;
    let mut parent: ecs_entity_t = 0;
    let mut it: *mut ecs_iter_t = ::core::ptr::null_mut::<ecs_iter_t>();
    let mut actual_id: ecs_id_t = 0;
    let mut op_ctx: *mut ecs_query_tree_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree;
    let mut range: ecs_table_range_t = (*op_ctx).range;
    loop {
        if redo {
            (*op_ctx).cur += 1;
        }
        if (*op_ctx).cur - range.offset >= range.count {
            flecs_query_src_set_range(op, &raw mut (*op_ctx).range, ctx);
            return false_0 != 0;
        }
        if !((*op_ctx).cur >= range.offset) {
            ecs_assert_log_(
                7 as int32_t,
                b"op_ctx->cur >= range.offset\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                133 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*op_ctx).cur >= range.offset {} else {
                __assert_fail(
                    b"op_ctx->cur >= range.offset\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    133 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_with_parent(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*op_ctx).cur < range.offset + range.count) {
            ecs_assert_log_(
                7 as int32_t,
                b"op_ctx->cur < (range.offset + range.count)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                134 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*op_ctx).cur < range.offset + range.count {} else {
                __assert_fail(
                    b"op_ctx->cur < (range.offset + range.count)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    134 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_with_parent(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        tgt = (*op_ctx).tgt;
        parent = (*(*op_ctx).parents.offset(((*op_ctx).cur - range.offset) as isize))
            .value;
        it = (*ctx).it;
        actual_id = flecs_query_iter_set_id(
            it,
            (*op).field_index,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(parent as uint32_t as ecs_id_t),
        );
        if tgt != EcsWildcard {
            if !(parent as uint32_t as ecs_entity_t != (*op_ctx).tgt) {
                break;
            }
            redo = true_0 != 0;
        } else {
            flecs_query_set_vars(op, actual_id, ctx);
            break;
        }
    }
    flecs_query_src_set_single(op, (*op_ctx).cur, ctx);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_tree_select(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_tree_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree;
    if !redo {
        let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
        if !(((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_PAIR_FIRST(id) == EcsChildOf\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                167 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
            {} else {
                __assert_fail(
                    b"(((uint32_t)((id & (~(0xFFull << 60))) >> 32))) == EcsChildOf\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    167 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*op_ctx).tgt = id as uint32_t as ecs_entity_t;
        (*op_ctx).cur = 0 as ::core::ffi::c_int as int32_t;
        let mut cr: *mut ecs_component_record_t = flecs_components_get((*ctx).world, id);
        if cr.is_null() {
            return false_0 != 0;
        }
        if (*cr).flags & EcsIdOrderedChildren as ecs_flags32_t == 0 {
            (*op_ctx).tgt = 0 as ecs_entity_t;
            return flecs_query_and(op, redo, ctx);
        }
        if !((*op_ctx).tgt != EcsWildcard) {
            ecs_assert_log_(
                7 as int32_t,
                b"op_ctx->tgt != EcsWildcard\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                181 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*op_ctx).tgt != EcsWildcard {} else {
                __assert_fail(
                    b"op_ctx->tgt != EcsWildcard\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    181 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*cr).pair.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                182 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !(*cr).pair.is_null() {} else {
                __assert_fail(
                    b"cr->pair != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    182 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut v_children: *mut ecs_vec_t = &raw mut (*(*cr).pair).ordered_children;
        (*op_ctx).entities = ecs_vec_first(v_children) as *mut ecs_entity_t;
        (*op_ctx).range.count = ecs_vec_count(v_children);
        if (*op_ctx).range.count == 0 {
            return false_0 != 0;
        }
    } else if (*op_ctx).tgt == 0 {
        return flecs_query_and(op, redo, ctx)
    }
    return flecs_query_tree_select_tgt(op, redo, ctx);
}
unsafe extern "C" fn flecs_query_tree_select_any(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut pair: ecs_id_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_tree_wildcard_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree_wildcard;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut field_index: int8_t = (*op).field_index;
    if !(field_index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"field_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            207 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if field_index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"field_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                207 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_select_any(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !redo {
        (*op_ctx).cr = (*(*ctx).world).cr_childof_wildcard;
        if (*op_ctx).cr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"op_ctx->cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                211 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !(*op_ctx).cr.is_null() {} else {
                __assert_fail(
                    b"op_ctx->cr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    211 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_select_any(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*op_ctx).state = EcsQueryTreeIterEntities;
    }
    loop {
        match (*op_ctx).state as ::core::ffi::c_uint {
            3 => {
                let mut result: bool = flecs_query_select_w_id(
                    op,
                    redo,
                    ctx,
                    FLECS_IDEcsParentID_ as ecs_id_t,
                    EcsTableNotQueryable as ecs_flags32_t
                        | EcsTableIsPrefab as ecs_flags32_t
                        | EcsTableIsDisabled as ecs_flags32_t,
                );
                if !result {
                    (*op_ctx).state = EcsQueryTreeIterTables;
                    redo = false_0 != 0;
                } else {
                    *(*it).ids.offset(field_index as isize) = ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
                    return true_0 != 0;
                }
            }
            2 => {
                let mut result_0: bool = flecs_query_select_w_id(
                    op,
                    redo,
                    ctx,
                    pair,
                    EcsTableNotQueryable as ecs_flags32_t
                        | EcsTableIsPrefab as ecs_flags32_t
                        | EcsTableIsDisabled as ecs_flags32_t,
                );
                if !result_0 {
                    return false_0 != 0;
                }
                *(*it).ids.offset(field_index as isize) = pair;
                return true_0 != 0;
            }
            1 | _ => return false_0 != 0,
        }
    };
}
unsafe extern "C" fn flecs_query_tree_select_wildcard(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut bulk_return: bool,
) -> bool {
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut field_index: int8_t = (*op).field_index;
    if !(field_index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"field_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            255 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if field_index as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"field_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                255 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_select_wildcard(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
    if !(((id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"ECS_PAIR_FIRST(id) == EcsChildOf\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            259 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
        {} else {
            __assert_fail(
                b"(((uint32_t)((id & (~(0xFFull << 60))) >> 32))) == EcsChildOf\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                259 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_select_wildcard(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
    if tgt != EcsWildcard {
        *(*it).ids.offset(field_index as isize) = id;
        if bulk_return {
            return flecs_query_children(op, redo, ctx)
        } else {
            return flecs_query_tree_select(op, redo, ctx)
        }
    }
    let mut op_ctx: *mut ecs_query_tree_wildcard_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree_wildcard;
    if !redo {
        (*op_ctx).cr = (*(*ctx).world).cr_childof_wildcard;
        if (*op_ctx).cr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"op_ctx->cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                276 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !(*op_ctx).cr.is_null() {} else {
                __assert_fail(
                    b"op_ctx->cr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    276 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_tree_select_wildcard(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*op_ctx).state = EcsQueryTreeIterNext;
    }
    loop {
        match (*op_ctx).state as ::core::ffi::c_uint {
            1 => {
                (*op_ctx).cr = flecs_component_first_next((*op_ctx).cr);
                let mut cr: *mut ecs_component_record_t = (*op_ctx).cr;
                if cr.is_null() {
                    return false_0 != 0;
                }
                if cr == (*(*ctx).world).cr_childof_0 {
                    continue;
                }
                flecs_query_var_reset((*op).src.var, ctx);
                if (*op).match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0 {
                    *(*it).ids.offset(field_index as isize) = ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
                } else {
                    *(*it).ids.offset(field_index as isize) = (*(*op_ctx).cr).id;
                }
                if (*cr).flags & EcsIdOrderedChildren as ecs_flags32_t != 0 {
                    if (*cr).pair.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"cr->pair != NULL\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            303 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_2: {
                        if !(*cr).pair.is_null() {} else {
                            __assert_fail(
                                b"cr->pair != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                303 as ::core::ffi::c_uint,
                                b"_Bool flecs_query_tree_select_wildcard(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, _Bool)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let mut v_children: *mut ecs_vec_t = &raw mut (*(*cr).pair)
                        .ordered_children;
                    if bulk_return as ::core::ffi::c_int != 0
                        && !flecs_query_children_need_filter(op, cr)
                    {
                        (*op_ctx).state = EcsQueryTreeIterNext;
                        (*it).table = ::core::ptr::null_mut::<ecs_table_t>();
                        (*it).offset = 0 as ::core::ffi::c_int as int32_t;
                        (*it).entities = ecs_vec_first(v_children) as *mut ecs_entity_t;
                        (*it).count = ecs_vec_count(v_children);
                        break;
                    } else {
                        (*op_ctx).entities = ecs_vec_first(v_children)
                            as *mut ecs_entity_t;
                        (*op_ctx).count = ecs_vec_count(v_children);
                        (*op_ctx).cur = -(1 as ::core::ffi::c_int) as int32_t;
                        (*op_ctx).state = EcsQueryTreeIterEntities;
                    }
                } else if !flecs_component_iter(cr, &raw mut (*op_ctx).it) {
                    (*op_ctx).state = EcsQueryTreeIterNext;
                } else {
                    (*op_ctx).state = EcsQueryTreeIterTables;
                }
            }
            2 => {
                let mut tr: *const ecs_table_record_t = flecs_component_next(
                    &raw mut (*op_ctx).it,
                );
                if tr.is_null() {
                    (*op_ctx).state = EcsQueryTreeIterNext;
                } else {
                    let mut table: *mut ecs_table_t = (*tr).hdr.table;
                    if ecs_table_count(table) == 0
                        || (*table).flags & EcsTableNotQueryable as ecs_flags32_t != 0
                        || flecs_query_table_filter(
                            table,
                            (*op).other,
                            EcsTableIsDisabled as ecs_flags32_t
                                | EcsTableIsPrefab as ecs_flags32_t,
                        ) as ::core::ffi::c_int != 0
                    {
                        continue;
                    }
                    flecs_query_it_set_tr(it, field_index as int32_t, tr);
                    flecs_query_var_set_range(
                        op,
                        (*op).src.var,
                        table,
                        0 as int32_t,
                        0 as int32_t,
                        ctx,
                    );
                    break;
                }
            }
            3 => {
                (*op_ctx).cur += 1;
                if (*op_ctx).cur >= (*op_ctx).count {
                    (*op_ctx).state = EcsQueryTreeIterNext;
                } else {
                    let mut child: ecs_entity_t = *(*op_ctx)
                        .entities
                        .offset((*op_ctx).cur as isize);
                    if !(child != 0 as ecs_entity_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"child != 0\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            359 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_3: {
                        if child != 0 as ecs_entity_t {} else {
                            __assert_fail(
                                b"child != 0\0" as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                359 as ::core::ffi::c_uint,
                                b"_Bool flecs_query_tree_select_wildcard(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, _Bool)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let mut range: ecs_table_range_t = flecs_range_from_entity(
                        (*ctx).world,
                        child,
                    );
                    if flecs_query_table_filter(
                        range.table,
                        (*op).other,
                        EcsTableIsDisabled as ecs_flags32_t
                            | EcsTableIsPrefab as ecs_flags32_t,
                    ) {
                        continue;
                    }
                    flecs_query_var_set_range(
                        op,
                        (*op).src.var,
                        range.table,
                        range.offset,
                        range.count,
                        ctx,
                    );
                    break;
                }
            }
            _ => {
                break;
            }
        }
    }
    flecs_query_set_vars(op, *(*it).ids.offset(field_index as isize), ctx);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_with(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_tree_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree;
    if redo {
        if (*op_ctx).tgt != 0 {
            if (*op_ctx).state as ::core::ffi::c_uint
                == EcsQueryTreeIterEntities as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return flecs_query_tree_with_children(op, redo, ctx);
            }
            return flecs_query_tree_with_parent(op, redo, ctx);
        }
        flecs_query_src_set_range(op, &raw mut (*op_ctx).range, ctx);
        return false_0 != 0;
    }
    let mut range: ecs_table_range_t = flecs_query_get_range(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        ctx,
    );
    if range.count == 0 {
        range.count = ecs_table_count(range.table);
    }
    (*op_ctx).range = range;
    (*op_ctx).tgt = 0 as ecs_entity_t;
    (*op_ctx).state = EcsQueryTreeIterTables;
    let mut table: *mut ecs_table_t = range.table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            409 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                409 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table).flags & EcsTableHasChildOf as ecs_flags32_t != 0 {
        if (*op).match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0 {
            return flecs_query_and_any(op, redo, ctx)
        } else {
            return flecs_query_with(op, redo, ctx)
        }
    }
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
    if !(id as ::core::ffi::c_ulonglong
        & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"ECS_IS_PAIR(id)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            422 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if id as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong
                & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {} else {
            __assert_fail(
                b"((((id) & (0xFFull << 60)) == ECS_PAIR) || (((id) & (0xFFull << 60)) == ECS_VALUE_PAIR))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                422 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(((id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"ECS_PAIR_FIRST(id) == EcsChildOf\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            423 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
        {} else {
            __assert_fail(
                b"(((uint32_t)((id & (~(0xFFull << 60))) >> 32))) == EcsChildOf\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                423 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
    if (*table).flags & EcsTableHasParent as ecs_flags32_t == 0 {
        if tgt == 0 {
            let mut field_index: int8_t = (*op).field_index;
            (*it).set_fields = ((*it).set_fields as ::core::ffi::c_uint
                & !((1 as ::core::ffi::c_uint) << field_index as ::core::ffi::c_int))
                as ecs_flags32_t;
            flecs_query_iter_set_id(
                it,
                (*op).field_index,
                ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            );
            return true_0 != 0;
        }
        return false_0 != 0;
    }
    let mut parents: *const EcsParent = flecs_query_tree_get_parents(range);
    if range.count == 1 as int32_t {
        let mut parent: ecs_entity_t = (*parents
            .offset(0 as ::core::ffi::c_int as isize))
            .value;
        if tgt == EcsWildcard {
            if (*op).match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0 {
                flecs_query_iter_set_id(
                    it,
                    (*op).field_index,
                    ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                );
            } else {
                let mut actual_id: ecs_id_t = flecs_query_iter_set_id(
                    it,
                    (*op).field_index,
                    ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add(parent as uint32_t as ecs_id_t),
                );
                flecs_query_set_vars(op, actual_id, ctx);
            }
        } else {
            if parent as uint32_t as ecs_entity_t != tgt {
                return false_0 != 0;
            }
            let mut actual_id_0: ecs_id_t = flecs_query_iter_set_id(
                it,
                (*op).field_index,
                ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(parent as uint32_t as ecs_id_t),
            );
            flecs_query_set_vars(op, actual_id_0, ctx);
        }
    } else if tgt == EcsWildcard {
        if (*op).match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0 {
            flecs_query_iter_set_id(
                it,
                (*op).field_index,
                ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            );
        } else {
            (*op_ctx).parents = parents;
            (*op_ctx).tgt = tgt;
            (*op_ctx).cur = range.offset;
            return flecs_query_tree_with_parent(op, redo, ctx);
        }
    } else {
        let mut cr: *mut ecs_component_record_t = flecs_components_get(
            (*ctx).world,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(tgt as uint32_t as ecs_id_t),
        );
        if cr.is_null() {
            return false_0 != 0;
        }
        if !flecs_component_has_non_fragmenting_childof(cr) {
            return false_0 != 0;
        }
        let mut children: *mut ecs_vec_t = &raw mut (*(*cr).pair).ordered_children;
        let mut count: int32_t = ecs_vec_count(children);
        let mut ordered: bool = false_0 != 0;
        ordered = !(*(*ctx).query).cache.is_null()
            && (*(*(*ctx).query).cache).order_by_callback.is_some();
        if count < range.count && !ordered {
            (*op_ctx).entities = ecs_vec_first(children) as *mut ecs_entity_t;
            (*op_ctx).count = count;
            (*op_ctx).cur = 0 as ::core::ffi::c_int as int32_t;
            (*op_ctx).tgt = tgt;
            (*op_ctx).state = EcsQueryTreeIterEntities;
            return flecs_query_tree_with_children(op, redo, ctx);
        }
        (*op_ctx).parents = parents;
        (*op_ctx).tgt = tgt;
        (*op_ctx).cur = range.offset;
        return flecs_query_tree_with_parent(op, redo, ctx);
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_tree_with_pre(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    if redo {
        return false_0 != 0;
    }
    let mut range: ecs_table_range_t = flecs_query_get_range(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        ctx,
    );
    if (*range.table).flags & EcsTableHasChildOf as ecs_flags32_t != 0 {
        let mut result: bool = flecs_query_with(op, redo, ctx);
        if (*op).match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0 {
            flecs_query_iter_set_id(
                (*ctx).it,
                (*op).field_index,
                ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
            );
        }
        return result;
    }
    if (*range.table).flags & EcsTableHasParent as ecs_flags32_t != 0 {
        flecs_query_iter_set_id(
            (*ctx).it,
            (*op).field_index,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        );
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_children_select(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_tree_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree;
    if !((*op_ctx).tgt == 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"op_ctx->tgt == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            555 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*op_ctx).tgt == 0 as ecs_entity_t {} else {
            __assert_fail(
                b"op_ctx->tgt == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                555 as ::core::ffi::c_uint,
                b"_Bool flecs_query_children_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut it: *mut ecs_iter_t = (*ctx).it;
    if !redo {
        let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
        if !(((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ECS_PAIR_FIRST(id) == EcsChildOf\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                561 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
            {} else {
                __assert_fail(
                    b"(((uint32_t)((id & (~(0xFFull << 60))) >> 32))) == EcsChildOf\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    561 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_children_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
        if !(tgt != EcsWildcard) {
            ecs_assert_log_(
                7 as int32_t,
                b"tgt != EcsWildcard\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                564 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if tgt != EcsWildcard {} else {
                __assert_fail(
                    b"tgt != EcsWildcard\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    564 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_children_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(tgt != EcsAny) {
            ecs_assert_log_(
                7 as int32_t,
                b"tgt != EcsAny\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                565 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if tgt != EcsAny {} else {
                __assert_fail(
                    b"tgt != EcsAny\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    565 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_children_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut cr: *mut ecs_component_record_t = flecs_components_get((*ctx).world, id);
        if cr.is_null() {
            return false_0 != 0;
        }
        (*op_ctx).tgt = 0 as ecs_entity_t;
        if (*cr).flags & EcsIdOrderedChildren as ecs_flags32_t == 0 {
            (*op_ctx).state = EcsQueryTreeIterTables;
        } else {
            let mut pr: *mut ecs_pair_record_t = (*cr).pair;
            if pr.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"pr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    581 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if !pr.is_null() {} else {
                    __assert_fail(
                        b"pr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        581 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_children_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut v_children: *mut ecs_vec_t = &raw mut (*pr).ordered_children;
            if !flecs_query_children_need_filter(op, cr) {
                (*it).table = ::core::ptr::null_mut::<ecs_table_t>();
                (*it).offset = 0 as ::core::ffi::c_int as int32_t;
                (*it).entities = ecs_vec_first(v_children) as *mut ecs_entity_t;
                (*it).count = ecs_vec_count(v_children);
                return true_0 != 0;
            } else {
                (*op_ctx).state = EcsQueryTreeIterEntities;
                (*op_ctx).entities = ecs_vec_first(v_children) as *mut ecs_entity_t;
                (*op_ctx).cur = -(1 as ::core::ffi::c_int) as int32_t;
                (*op_ctx).range.count = ecs_vec_count(v_children);
                (*op_ctx).cr = cr;
            }
        }
    } else if (*op_ctx).state as u64 == 0 {
        return false_0 != 0
    }
    loop {
        if (*op_ctx).state as ::core::ffi::c_uint
            == EcsQueryTreeIterEntities as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*op_ctx).cur += 1;
            let mut cur: int32_t = (*op_ctx).cur;
            if cur >= (*op_ctx).range.count {
                return false_0 != 0;
            }
            let mut e: *mut ecs_entity_t = (*op_ctx).entities.offset(cur as isize)
                as *mut ecs_entity_t;
            let mut r: *mut ecs_record_t = flecs_entities_get((*ctx).world, *e);
            if r.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    614 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if !r.is_null() {} else {
                    __assert_fail(
                        b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        614 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_children_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if (*r).table.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"r->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    615 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if !(*r).table.is_null() {} else {
                    __assert_fail(
                        b"r->table != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        615 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_children_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if flecs_query_table_filter(
                (*r).table,
                (*op).other,
                EcsTableIsDisabled as ecs_flags32_t | EcsTableIsPrefab as ecs_flags32_t,
            ) {
                continue;
            }
            (*it).entities = e;
            (*it).count = 1 as ::core::ffi::c_int as int32_t;
            return true_0 != 0;
        } else {
            if !((*op_ctx).state as ::core::ffi::c_uint
                == EcsQueryTreeIterTables as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"op_ctx->state == EcsQueryTreeIterTables\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    629 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_6: {
                if (*op_ctx).state as ::core::ffi::c_uint
                    == EcsQueryTreeIterTables as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {} else {
                    __assert_fail(
                        b"op_ctx->state == EcsQueryTreeIterTables\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        629 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_children_select(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            return flecs_query_and(op, redo, ctx);
        }
    };
}
unsafe extern "C" fn flecs_query_children_with(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    if redo {
        return false_0 != 0;
    }
    let mut range: ecs_table_range_t = flecs_query_get_range(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        ctx,
    );
    if (*range.table).flags & EcsTableHasChildOf as ecs_flags32_t != 0 {
        return flecs_query_and(op, redo, ctx);
    }
    if (*range.table).flags & EcsTableHasParent as ecs_flags32_t == 0 {
        return false_0 != 0;
    }
    let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
    if !(((id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"ECS_PAIR_FIRST(id) == EcsChildOf\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            656 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf
        {} else {
            __assert_fail(
                b"(((uint32_t)((id & (~(0xFFull << 60))) >> 32))) == EcsChildOf\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                656 as ::core::ffi::c_uint,
                b"_Bool flecs_query_children_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
    if tgt == EcsWildcard || tgt == EcsAny {
        return true_0 != 0;
    }
    if !(range.count < 2 as int32_t) {
        ecs_assert_log_(
            6 as int32_t,
            b"range.count < 2\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            669 as int32_t,
            b"can only use set_var() to a single entity for ChildOf($this, parent) terms\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if range.count < 2 as int32_t {} else {
            __assert_fail(
                b"range.count < 2\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                669 as ::core::ffi::c_uint,
                b"_Bool flecs_query_children_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if range.count == 0 as int32_t {
        return true_0 != 0;
    }
    if flecs_query_table_filter(
        range.table,
        (*op).other,
        EcsTableIsDisabled as ecs_flags32_t | EcsTableIsPrefab as ecs_flags32_t,
    ) {
        return false_0 != 0;
    }
    let mut parents: *const EcsParent = flecs_query_tree_get_parents(range);
    if (*parents).value as uint32_t as ecs_entity_t == tgt {
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_children(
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
        return flecs_query_children_with(op, redo, ctx)
    } else {
        return flecs_query_children_select(op, redo, ctx)
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_and(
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
        return flecs_query_tree_with(op, redo, ctx)
    } else {
        return flecs_query_tree_select(op, redo, ctx)
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_and_wildcard(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut bulk_return: bool,
) -> bool {
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if flecs_ref_is_written(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        written,
    ) {
        return flecs_query_tree_with(op, redo, ctx)
    } else if (*op).match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0 {
        return flecs_query_tree_select_any(
            op,
            redo,
            ctx,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        )
    } else {
        return flecs_query_tree_select_wildcard(op, redo, ctx, bulk_return)
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_pre(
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
        return flecs_query_tree_with_pre(op, redo, ctx)
    } else {
        let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
        return flecs_query_tree_select_any(op, redo, ctx, id);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_post(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if !flecs_ref_is_written(op, &raw const (*op).src, 0 as ecs_flags16_t, written) {
        ecs_assert_log_(
            7 as int32_t,
            b"flecs_ref_is_written(op, &op->src, EcsQuerySrc, written)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            760 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if flecs_ref_is_written(
            op,
            &raw const (*op).src,
            0 as ecs_flags16_t,
            written,
        ) {} else {
            __assert_fail(
                b"flecs_ref_is_written(op, &op->src, 0, written)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                760 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_post(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut range: ecs_table_range_t = flecs_query_get_range(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        ctx,
    );
    if (*range.table).flags & EcsTableHasChildOf as ecs_flags32_t != 0 {
        return !redo;
    }
    if (*range.table).flags & (1 as ecs_flags32_t) << 5 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"range.table->flags & EcsTableHasParent\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            771 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*range.table).flags & (1 as ecs_flags32_t) << 5 as ::core::ffi::c_uint != 0
        {} else {
            __assert_fail(
                b"range.table->flags & (1u << 5u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                771 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_post(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_query_tree_with(op, redo, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_up_pre(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut self_0: bool,
) -> bool {
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if flecs_ref_is_written(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        written,
    ) {
        if self_0 {
            return flecs_query_self_up(op, redo, ctx)
        } else {
            return flecs_query_up(op, redo, ctx)
        }
    } else {
        let mut op_ctx: *mut ecs_query_tree_pre_ctx_t = &raw mut (*(flecs_op_ctx_
            as unsafe extern "C" fn(
                *const ecs_query_run_ctx_t,
            ) -> *mut ecs_query_op_ctx_t)(ctx))
            .is
            .tree_pre;
        if !redo {
            (*op_ctx).state = EcsQueryTreeIterTables;
        }
        if (*op_ctx).state as ::core::ffi::c_uint
            == EcsQueryTreeIterTables as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            's_116: {
                let mut result: bool = false;
                loop {
                    if self_0 {
                        result = flecs_query_self_up(op, redo, ctx);
                    } else {
                        result = flecs_query_up(op, redo, ctx);
                    }
                    if !result {
                        (*op_ctx).state = EcsQueryTreeIterEntities;
                        redo = false_0 != 0;
                        break 's_116;
                    } else {
                        let mut range: ecs_table_range_t = flecs_query_get_range(
                            op,
                            &raw const (*op).src,
                            EcsQuerySrc as ecs_flags16_t,
                            ctx,
                        );
                        if range.table.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"range.table != NULL\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                810 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label: {
                            if !range.table.is_null() {} else {
                                __assert_fail(
                                    b"range.table != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    810 as ::core::ffi::c_uint,
                                    b"_Bool flecs_query_tree_up_pre(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, _Bool)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        if (*range.table).flags & EcsTableHasParent as ecs_flags32_t != 0
                        {
                            redo = true_0 != 0;
                        } else {
                            return true_0 != 0
                        }
                    }
                }
            }
        }
        let mut result_0: bool = flecs_query_select_w_id(
            op,
            redo,
            ctx,
            FLECS_IDEcsParentID_ as ecs_id_t,
            EcsTableNotQueryable as ecs_flags32_t | EcsTableIsPrefab as ecs_flags32_t
                | EcsTableIsDisabled as ecs_flags32_t,
        );
        if result_0 {
            *(*(*ctx).it).sources.offset((*op).field_index as isize) = EcsWildcard;
            *((*(*ctx).it).columns as uintptr_t as *mut int16_t)
                .offset((*op).field_index as isize) = -(1 as ::core::ffi::c_int)
                as int16_t;
        }
        return result_0;
    };
}
unsafe extern "C" fn flecs_query_tree_up_not_yield(
    mut op: *const ecs_query_op_t,
    mut ctx: *const ecs_query_run_ctx_t,
) {
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
    if id != 0 {
        *(*it).ids.offset((*op).field_index as isize) = id;
    }
    *(*it).sources.offset((*op).field_index as isize) = 0 as ecs_entity_t;
    flecs_query_it_set_tr(
        it,
        (*op).field_index as int32_t,
        ::core::ptr::null::<ecs_table_record_t>(),
    );
    flecs_reset_source_set_flag(it, (*op).field_index as int32_t);
}
unsafe extern "C" fn flecs_query_tree_up_rows(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut range: ecs_table_range_t,
    mut not_oper: bool,
    mut yield_not: bool,
) -> bool {
    let mut op_ctx: *mut ecs_query_tree_up_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree_up;
    let mut up_ctx: *mut ecs_query_up_ctx_t = &raw mut (*op_ctx).is.up_;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut field_bit: uint64_t = ((1 as ::core::ffi::c_ulonglong)
        << (*op).field_index as ::core::ffi::c_int) as uint64_t;
    if !redo {
        if range.count == 0 {
            range.count = ecs_table_count(range.table);
        }
        (*op_ctx).range = range;
        (*op_ctx).cur = flecs_query_up_init(op, ctx, up_ctx) as int32_t;
        if (*op_ctx).cur == 0 {
            if not_oper {
                if yield_not {
                    flecs_query_tree_up_not_yield(op, ctx);
                }
            } else {
                (*it).set_fields &= !field_bit as ecs_flags32_t;
            }
            return true_0 != 0;
        }
        flecs_query_up_parent_begin(op, ctx, up_ctx, (*op_ctx).range);
    } else if (*op_ctx).cur == 0 {
        return false_0 != 0
    }
    let mut up: ecs_trav_up_t = ecs_trav_up_t {
        src: 0,
        id: 0,
        tr: ::core::ptr::null_mut::<ecs_table_record_t>(),
        ready: false,
    };
    let mut found: bool = false;
    while flecs_query_up_parent_next(op, ctx, up_ctx, &raw mut up, &raw mut found) {
        if not_oper {
            if found {
                continue;
            }
            if yield_not {
                flecs_query_tree_up_not_yield(op, ctx);
            }
            return true_0 != 0;
        } else {
            if found {
                flecs_query_up_set_fields(op, ctx, up_ctx, &raw mut up);
                (*it).set_fields |= field_bit as ecs_flags32_t;
            } else {
                (*it).set_fields &= !field_bit as ecs_flags32_t;
            }
            return true_0 != 0;
        }
    }
    flecs_query_src_set_range(op, &raw mut (*op_ctx).range, ctx);
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_up_post(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut self_0: bool,
) -> bool {
    let mut op_ctx: *mut ecs_query_tree_up_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .tree_up;
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if !flecs_ref_is_written(op, &raw const (*op).src, 0 as ecs_flags16_t, written) {
        ecs_assert_log_(
            7 as int32_t,
            b"flecs_ref_is_written(op, &op->src, EcsQuerySrc, written)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0" as *const u8
                as *const ::core::ffi::c_char,
            929 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if flecs_ref_is_written(
            op,
            &raw const (*op).src,
            0 as ecs_flags16_t,
            written,
        ) {} else {
            __assert_fail(
                b"flecs_ref_is_written(op, &op->src, 0, written)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_tree.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                929 as ::core::ffi::c_uint,
                b"_Bool flecs_query_tree_up_post(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut range: ecs_table_range_t = flecs_query_get_range(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        ctx,
    );
    if (*range.table).flags & EcsTableHasParent as ecs_flags32_t == 0 {
        return !redo;
    }
    if !redo {
        (*op_ctx).tgt = *(*(*ctx).it).sources.offset((*op).field_index as isize);
    }
    let mut term: *const ecs_term_t = (*(*ctx).query)
        .pub_0
        .terms
        .offset((*op).term_index as isize) as *mut ecs_term_t;
    if (*term).oper as ::core::ffi::c_int != EcsNot as ::core::ffi::c_int
        && (*op_ctx).tgt != EcsWildcard
    {
        return !redo;
    }
    let mut result: bool = false;
    if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int {
        result = flecs_query_tree_up_rows(
            op,
            redo,
            ctx,
            range,
            true_0 != 0,
            false_0 != 0,
        );
    } else if (*term).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int {
        result = flecs_query_tree_up_rows(
            op,
            redo,
            ctx,
            range,
            false_0 != 0,
            false_0 != 0,
        );
    } else if self_0 {
        result = flecs_query_self_up_with(op, redo, ctx);
    } else {
        result = flecs_query_up_with(op, redo, ctx);
    }
    if !result {
        *(*(*ctx).it).sources.offset((*op).field_index as isize) = (*op_ctx).tgt;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_tree_up_not(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut self_0: bool,
) -> bool {
    let mut range: ecs_table_range_t = flecs_query_get_range(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        ctx,
    );
    if range.table.is_null() {
        return false_0 != 0;
    }
    if (*range.table).flags & EcsTableHasParent as ecs_flags32_t == 0 {
        if redo {
            return false_0 != 0;
        }
        let mut result: bool = false;
        if self_0 {
            result = flecs_query_self_up_with(op, false_0 != 0, ctx);
        } else {
            result = flecs_query_up_with(op, false_0 != 0, ctx);
        }
        if result {
            return false_0 != 0;
        }
        flecs_query_tree_up_not_yield(op, ctx);
        return true_0 != 0;
    }
    return flecs_query_tree_up_rows(op, redo, ctx, range, true_0 != 0, true_0 != 0);
}

use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type ecs_script_runtime_t;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    fn abort() -> !;
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn flecs_stack_alloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_get_cursor(stack: *mut ecs_stack_t) -> *mut ecs_stack_cursor_t;
    fn flecs_stack_get_cursor_w_alloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
        data_out: *mut *mut ::core::ffi::c_void,
    ) -> *mut ecs_stack_cursor_t;
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_check_exclusive_world_access_write(world: *const ecs_world_t);
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_table(
        cr: *const ecs_component_record_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    fn flecs_poly_is_(object: *const ::core::ffi::c_void, type_0: int32_t) -> bool;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_query_str(query: *const ecs_query_t) -> *mut ::core::ffi::c_char;
    fn ecs_query_plan_w_profile(
        query: *const ecs_query_t,
        it: *const ecs_iter_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_iter_fini(it: *mut ecs_iter_t);
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
    fn ecs_abort_(
        error_code: int32_t,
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
    fn flecs_table_bloom_filter_test(
        table: *const ecs_table_t,
        filter: uint64_t,
    ) -> bool;
    fn flecs_query_cache_iter_init(
        it: *mut ecs_iter_t,
        qit: *mut ecs_query_iter_t,
        impl_0: *mut ecs_query_impl_t,
    );
    fn flecs_query_is_cache_search(ctx: *const ecs_query_run_ctx_t, redo: bool) -> bool;
    fn flecs_query_is_cache_test(ctx: *const ecs_query_run_ctx_t, redo: bool) -> bool;
    fn flecs_query_is_trivial_cache_search(ctx: *const ecs_query_run_ctx_t) -> bool;
    fn flecs_query_is_trivial_cache_test(
        ctx: *const ecs_query_run_ctx_t,
        redo: bool,
    ) -> bool;
    fn flecs_query_tree_cache_search(ctx: *mut ecs_query_run_ctx_t, redo: bool) -> bool;
    fn flecs_query_mark_fields_dirty(impl_0: *mut ecs_query_impl_t, it: *mut ecs_iter_t);
    fn flecs_query_sync_match_monitor(
        impl_0: *mut ecs_query_impl_t,
        match_0: *mut ecs_query_cache_match_t,
    );
    fn flecs_query_mark_fixed_fields_dirty(
        impl_0: *mut ecs_query_impl_t,
        it: *mut ecs_iter_t,
    );
    fn flecs_query_update_fixed_monitor(impl_0: *mut ecs_query_impl_t) -> bool;
    fn flecs_query_trivial_set_ids(ctx: *mut ecs_query_run_ctx_t);
    fn flecs_query_is_trivial_search(
        ctx: *const ecs_query_run_ctx_t,
        op_ctx: *mut ecs_query_trivial_ctx_t,
        redo: bool,
    ) -> bool;
    fn flecs_query_trivial_test(
        ctx: *const ecs_query_run_ctx_t,
        first: bool,
        field_set: ecs_flags64_t,
    ) -> bool;
    fn flecs_query_trivial_set_iter_this(
        it: *mut ecs_iter_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_query_trav_cache_fini(
        a: *mut ecs_allocator_t,
        cache: *mut ecs_trav_cache_t,
    );
    fn flecs_query_down_cache_fini(
        a: *mut ecs_allocator_t,
        cache: *mut ecs_trav_up_cache_t,
    );
    fn flecs_query_up_cache_fini(cache: *mut ecs_trav_up_cache_t);
    fn flecs_query_set_iter_this(it: *mut ecs_iter_t, ctx: *const ecs_query_run_ctx_t);
    fn flecs_query_run_until(
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
        ops: *const ecs_query_op_t,
        first: ecs_query_lbl_t,
        cur: ecs_query_lbl_t,
        last: int32_t,
    ) -> bool;
    fn flecs_query_trivial_sparse_search(
        ctx: *const ecs_query_run_ctx_t,
        redo: bool,
    ) -> bool;
    fn flecs_itolbl(val: int64_t) -> ecs_query_lbl_t;
    fn flecs_query_get_allocator(it: *const ecs_iter_t) -> *mut ecs_allocator_t;
    fn flecs_query_apply_iter_flags(it: *mut ecs_iter_t, query: *const ecs_query_t);
    fn flecs_range_from_entity(
        world: *const ecs_world_t,
        e: ecs_entity_t,
    ) -> ecs_table_range_t;
    fn flecs_default_next_callback(it: *mut ecs_iter_t) -> bool;
    fn flecs_iter_init(
        world: *const ecs_world_t,
        it: *mut ecs_iter_t,
        alloc_resources: bool,
    );
    fn flecs_iter_free(ptr: *mut ::core::ffi::c_void, size: ecs_size_t);
    fn flecs_iter_alloc(
        it: *mut ecs_iter_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_iter_calloc(
        it: *mut ecs_iter_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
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
pub const EcsVarTable: C2RustUnnamed_6 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_iter_layout_t {
    pub written_size: ecs_size_t,
    pub vars_size: ecs_size_t,
    pub fields_size: ecs_size_t,
    pub op_ctx_offset: ecs_size_t,
    pub op_ctx_size: ecs_size_t,
    pub total: ecs_size_t,
    pub field_count: int32_t,
    pub op_ctx: bool,
    pub op_ctx_split: bool,
}
pub type ecs_write_flags_t = ecs_flags64_t;
pub const EcsQuerySparseSelfUp: C2RustUnnamed_7 = 39;
pub const EcsQuerySparseUp: C2RustUnnamed_7 = 40;
pub const EcsQueryTreeSelfUpNot: C2RustUnnamed_7 = 52;
pub const EcsQueryTreeUpNot: C2RustUnnamed_7 = 51;
pub const EcsQueryTreeSelfUpPost: C2RustUnnamed_7 = 50;
pub const EcsQueryTreeUpPost: C2RustUnnamed_7 = 49;
pub const EcsQueryTreeSelfUpPre: C2RustUnnamed_7 = 48;
pub const EcsQueryTreeUpPre: C2RustUnnamed_7 = 47;
pub const EcsQuerySelfUp: C2RustUnnamed_7 = 8;
pub const EcsQueryUp: C2RustUnnamed_7 = 7;
pub const EcsQueryTrav: C2RustUnnamed_7 = 11;
pub const EcsQueryYield: C2RustUnnamed_7 = 63;
pub type C2RustUnnamed_6 = ::core::ffi::c_uint;
pub const EcsVarAny: C2RustUnnamed_6 = 2;
pub const EcsVarEntity: C2RustUnnamed_6 = 0;
pub type C2RustUnnamed_7 = ::core::ffi::c_uint;
pub const EcsQueryNothing: C2RustUnnamed_7 = 64;
pub const EcsQueryPairEq: C2RustUnnamed_7 = 62;
pub const EcsQueryContain: C2RustUnnamed_7 = 61;
pub const EcsQuerySetId: C2RustUnnamed_7 = 60;
pub const EcsQuerySetIds: C2RustUnnamed_7 = 59;
pub const EcsQuerySetFixed: C2RustUnnamed_7 = 58;
pub const EcsQuerySetThis: C2RustUnnamed_7 = 57;
pub const EcsQuerySetVars: C2RustUnnamed_7 = 56;
pub const EcsQueryLookup: C2RustUnnamed_7 = 55;
pub const EcsQueryChildrenWc: C2RustUnnamed_7 = 54;
pub const EcsQueryChildren: C2RustUnnamed_7 = 53;
pub const EcsQueryTreePost: C2RustUnnamed_7 = 46;
pub const EcsQueryTreePre: C2RustUnnamed_7 = 45;
pub const EcsQueryTreeWith: C2RustUnnamed_7 = 44;
pub const EcsQueryTreeWildcard: C2RustUnnamed_7 = 43;
pub const EcsQueryTree: C2RustUnnamed_7 = 42;
pub const EcsQuerySparseWith: C2RustUnnamed_7 = 41;
pub const EcsQuerySparseNot: C2RustUnnamed_7 = 38;
pub const EcsQuerySparse: C2RustUnnamed_7 = 37;
pub const EcsQueryToggleOption: C2RustUnnamed_7 = 36;
pub const EcsQueryToggle: C2RustUnnamed_7 = 35;
pub const EcsQueryMemberNeq: C2RustUnnamed_7 = 34;
pub const EcsQueryMemberEq: C2RustUnnamed_7 = 33;
pub const EcsQueryPredNeqMatch: C2RustUnnamed_7 = 32;
pub const EcsQueryPredEqMatch: C2RustUnnamed_7 = 31;
pub const EcsQueryPredNeqName: C2RustUnnamed_7 = 30;
pub const EcsQueryPredEqName: C2RustUnnamed_7 = 29;
pub const EcsQueryPredNeq: C2RustUnnamed_7 = 28;
pub const EcsQueryPredEq: C2RustUnnamed_7 = 27;
pub const EcsQueryEnd: C2RustUnnamed_7 = 26;
pub const EcsQueryNot: C2RustUnnamed_7 = 25;
pub const EcsQueryIfSet: C2RustUnnamed_7 = 24;
pub const EcsQueryIfVar: C2RustUnnamed_7 = 23;
pub const EcsQueryOptional: C2RustUnnamed_7 = 22;
pub const EcsQueryOr: C2RustUnnamed_7 = 21;
pub const EcsQueryReset: C2RustUnnamed_7 = 20;
pub const EcsQueryEach: C2RustUnnamed_7 = 19;
pub const EcsQueryIdsAll: C2RustUnnamed_7 = 18;
pub const EcsQueryIdsLeft: C2RustUnnamed_7 = 17;
pub const EcsQueryIdsRight: C2RustUnnamed_7 = 16;
pub const EcsQueryIds: C2RustUnnamed_7 = 15;
pub const EcsQueryNotFrom: C2RustUnnamed_7 = 14;
pub const EcsQueryOrFrom: C2RustUnnamed_7 = 13;
pub const EcsQueryAndFrom: C2RustUnnamed_7 = 12;
pub const EcsQueryWithWcTgt: C2RustUnnamed_7 = 10;
pub const EcsQueryWith: C2RustUnnamed_7 = 9;
pub const EcsQueryIsCache: C2RustUnnamed_7 = 6;
pub const EcsQueryCache: C2RustUnnamed_7 = 5;
pub const EcsQueryTriv: C2RustUnnamed_7 = 4;
pub const EcsQueryAndWcTgt: C2RustUnnamed_7 = 3;
pub const EcsQueryAndAny: C2RustUnnamed_7 = 2;
pub const EcsQueryAnd: C2RustUnnamed_7 = 1;
pub const EcsQueryAll: C2RustUnnamed_7 = 0;
pub const EcsIterIsValid: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_uint;
pub const EcsIterMatchEmptyTables: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_uint;
pub const EcsIterTrivialChangeDetection: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsIterProfile: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_uint;
pub const EcsIterTrivialSearch: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_uint;
pub const EcsIterTrivialSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_uint;
pub const EcsIterTrivialTest: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_uint;
pub const EcsIterTreeCached: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_uint;
pub const EcsIterOpCtxFini: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 13 as ::core::ffi::c_uint;
pub const EcsIterTrivialCached: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 14 as ::core::ffi::c_uint;
pub const EcsIterCached: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 15 as ::core::ffi::c_uint;
pub const EcsIterSkip: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 18 as ::core::ffi::c_uint;
pub const EcsIterOpCtxSplit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_uint;
pub const EcsQueryTrivialSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_uint;
pub const EcsQuerySelfTrivial: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsQueryMatchOnlyThis: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_uint;
pub const EcsQueryMatchOnlySelf: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 13 as ::core::ffi::c_uint;
pub const EcsQueryMatchWildcards: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 14 as ::core::ffi::c_uint;
pub const EcsQueryHasChangeDetection: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_uint;
pub const EcsQueryIsTrivial: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 23 as ::core::ffi::c_uint;
pub const EcsQueryIsCacheable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_uint;
pub const EcsQueryTrivialCache: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 28 as ::core::ffi::c_uint;
pub const EcsQueryCacheWithFilter: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ecs_world_t_magic: ::core::ffi::c_int = 0x65637377 as ::core::ffi::c_int;
pub const ecs_stage_t_magic: ::core::ffi::c_int = 0x65637373 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const FLECS_STACK_PAGE_OFFSET: ecs_size_t = (::core::mem::size_of::<
    ecs_stack_page_t,
>() as ecs_size_t as size_t)
    .wrapping_sub(1 as size_t)
    .wrapping_div(16 as ::core::ffi::c_int as size_t)
    .wrapping_add(1 as size_t)
    .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t;
pub const FLECS_STACK_PAGE_SIZE: ecs_size_t = 1024 as ecs_size_t
    - FLECS_STACK_PAGE_OFFSET;
pub const EcsUp: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 62 as ::core::ffi::c_int;
pub const EcsQueryMatchEmptyTables: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_uint;
pub const EcsVarNone: ecs_var_id_t = -(1 as ::core::ffi::c_int) as ecs_var_id_t;
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
unsafe extern "C" fn flecs_query_iter_run_ctx_init(
    mut it: *mut ecs_iter_t,
    mut ctx: *mut ecs_query_run_ctx_t,
) {
    let mut qit: *mut ecs_query_iter_t = &raw mut (*it).priv_.iter.query;
    let mut impl_0: *mut ecs_query_impl_t = (*it).query as uintptr_t
        as *mut ecs_query_impl_t;
    (*ctx).world = (*it).world;
    (*ctx).query = impl_0;
    (*ctx).it = it;
    (*ctx).vars = (*qit).vars as *mut ecs_var_t;
    (*ctx).query_vars = (*qit).query_vars as *const ecs_query_var_t;
    (*ctx).written = (*qit).written;
    (*ctx).op_ctx = (*qit).op_ctx as *mut ecs_query_op_ctx_t;
    (*ctx).qit = qit;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_iter_constrain(mut it: *mut ecs_iter_t) {
    let mut ctx: ecs_query_run_ctx_t = ecs_query_run_ctx_t {
        written: ::core::ptr::null_mut::<uint64_t>(),
        op_index: 0,
        vars: ::core::ptr::null_mut::<ecs_var_t>(),
        op_ctx: ::core::ptr::null_mut::<ecs_query_op_ctx_t>(),
        query_vars: ::core::ptr::null::<ecs_query_var_t>(),
        it: ::core::ptr::null_mut::<ecs_iter_t>(),
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        query: ::core::ptr::null::<ecs_query_impl_t>(),
        qit: ::core::ptr::null_mut::<ecs_query_iter_t>(),
    };
    flecs_query_iter_run_ctx_init(it, &raw mut ctx);
    if ctx.written.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ctx.written != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            33 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ctx.written.is_null() {} else {
            __assert_fail(
                b"ctx.written != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                33 as ::core::ffi::c_uint,
                b"void flecs_query_iter_constrain(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut query: *const ecs_query_impl_t = ctx.query;
    let mut q: *const ecs_query_t = &raw const (*query).pub_0;
    let mut it_written: ecs_flags64_t = (*it).constrained_vars;
    *ctx.written.offset(0 as ::core::ffi::c_int as isize) = it_written as uint64_t;
    if it_written != 0 && !(*ctx.query).src_vars.is_null() {
        let mut vars: *mut ecs_var_t = ctx.vars;
        let mut i: int32_t = 0;
        let mut count: int32_t = (*q).field_count as int32_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut var_id: ecs_var_id_t = *(*query).src_vars.offset(i as isize);
            let mut var: *mut ecs_query_var_t = (*query).vars.offset(var_id as isize)
                as *mut ecs_query_var_t;
            if !(it_written as ::core::ffi::c_ulonglong
                & (1 as ::core::ffi::c_ulonglong) << var_id as ::core::ffi::c_int == 0
                || (*var).kind as ::core::ffi::c_int == EcsVarTable as ::core::ffi::c_int
                || (*var).table_id as ::core::ffi::c_int
                    == EcsVarNone as ::core::ffi::c_int)
            {
                let mut tvar: *mut ecs_var_t = vars.offset((*var).table_id as isize)
                    as *mut ecs_var_t;
                (*tvar).range = flecs_range_from_entity(
                    ctx.world,
                    (*vars.offset(var_id as isize)).entity,
                );
                let ref mut fresh1 = *ctx
                    .written
                    .offset(0 as ::core::ffi::c_int as isize);
                *fresh1 = (*fresh1 as ::core::ffi::c_ulonglong
                    | (1 as ::core::ffi::c_ulonglong)
                        << (*var).table_id as ::core::ffi::c_int) as uint64_t;
            }
            i += 1;
        }
    }
    (*it).flags = ((*it).flags as ::core::ffi::c_uint
        & !(EcsIterTrivialTest | EcsIterTrivialCached | EcsIterTrivialSearch
            | EcsIterTrivialSparse | EcsIterTreeCached | EcsIterCached))
        as ecs_flags32_t;
    let mut flags: ecs_flags32_t = (*q).flags;
    let mut trivial_flags: ecs_flags32_t = EcsQueryIsTrivial as ecs_flags32_t
        | EcsQueryMatchOnlySelf as ecs_flags32_t;
    let mut cache: *mut ecs_query_cache_t = (*query).cache as *mut ecs_query_cache_t;
    if it_written != 0 {
        flecs_query_trivial_set_iter_this(it, &raw mut ctx);
        if (*query).cache.is_null() {
            if flags & trivial_flags == trivial_flags {
                if flags & EcsQueryMatchWildcards as ecs_flags32_t == 0 {
                    (*it).flags = ((*it).flags as ::core::ffi::c_uint
                        | EcsIterTrivialTest) as ecs_flags32_t;
                    flecs_query_trivial_set_ids(&raw mut ctx);
                }
            } else if flags
                & (EcsQueryMatchOnlyThis as ecs_flags32_t
                    | EcsQueryMatchOnlySelf as ecs_flags32_t)
                == EcsQueryMatchOnlyThis as ecs_flags32_t
                    | EcsQueryMatchOnlySelf as ecs_flags32_t
            {
                (*it).flags = ((*it).flags as ::core::ffi::c_uint
                    | EcsIterTrivialChangeDetection) as ecs_flags32_t;
            }
        } else if flags & EcsQueryIsCacheable as ecs_flags32_t != 0 {
            if (*query).ops.is_null() {
                if (*cache).order_by_callback.is_none()
                    && ((*(*cache).query).flags & EcsQueryTrivialCache as ecs_flags32_t
                        != 0
                        && (*query).pub_0.flags
                            & EcsQueryHasChangeDetection as ecs_flags32_t == 0)
                {
                    (*it).flags = ((*it).flags as ::core::ffi::c_uint
                        | (EcsIterTrivialTest | EcsIterTrivialCached
                            | EcsIterTrivialChangeDetection)) as ecs_flags32_t;
                    (*it).ids = (*(*cache).query).ids;
                    (*it).sources = (*cache).sources;
                    (*it).set_fields = flecs_ito_(
                        ::core::mem::size_of::<uint32_t>() as size_t,
                        flecs_signed_uint32_t__ != 0,
                        false_0 != 0,
                        ((1 as ::core::ffi::c_ulonglong)
                            << (*it).field_count as ::core::ffi::c_int)
                            .wrapping_sub(1 as ::core::ffi::c_ulonglong) as uint64_t,
                        b"illegal conversion from value ((1llu << it->field_count) - 1) to type uint32_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as uint32_t as ecs_flags32_t;
                } else {
                    (*it).flags = ((*it).flags as ::core::ffi::c_uint
                        | (EcsIterTrivialTest | EcsIterCached)) as ecs_flags32_t;
                }
            }
        } else if (*query).tree_cache_op as ::core::ffi::c_int
            != -(1 as ::core::ffi::c_int)
        {
            let mut i_0: int32_t = 0;
            let mut op_count: int32_t = (*query).op_count;
            i_0 = ((*query).tree_cache_op as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as int32_t;
            while i_0 < op_count {
                let ref mut fresh2 = *ctx.written.offset(i_0 as isize);
                *fresh2 = (*fresh2 as ::core::ffi::c_ulonglong
                    | 1 as ::core::ffi::c_ulonglong) as uint64_t;
                i_0 += 1;
            }
            (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterTreeCached)
                as ecs_flags32_t;
        }
    } else if (*query).cache.is_null() {
        if flags & trivial_flags == trivial_flags {
            if flags & EcsQueryMatchWildcards as ecs_flags32_t == 0 {
                (*it).flags = ((*it).flags as ::core::ffi::c_uint
                    | (EcsIterTrivialSearch | EcsIterTrivialChangeDetection))
                    as ecs_flags32_t;
                flecs_query_trivial_set_ids(&raw mut ctx);
            }
        } else if flags & EcsQueryTrivialSparse as ecs_flags32_t != 0 {
            (*it).flags = ((*it).flags as ::core::ffi::c_uint
                | (EcsIterTrivialSparse | EcsIterTrivialChangeDetection))
                as ecs_flags32_t;
            flecs_query_trivial_set_ids(&raw mut ctx);
        } else if flags
            & (EcsQueryMatchOnlyThis as ecs_flags32_t
                | EcsQueryMatchOnlySelf as ecs_flags32_t)
            == EcsQueryMatchOnlyThis as ecs_flags32_t
                | EcsQueryMatchOnlySelf as ecs_flags32_t
        {
            (*it).flags = ((*it).flags as ::core::ffi::c_uint
                | EcsIterTrivialChangeDetection) as ecs_flags32_t;
        }
    } else if flags & EcsQueryIsCacheable as ecs_flags32_t != 0 {
        if (*query).ops.is_null() {
            if (*cache).order_by_callback.is_none()
                && ((*(*cache).query).flags & EcsQueryTrivialCache as ecs_flags32_t != 0
                    && (*query).pub_0.flags & EcsQueryHasChangeDetection as ecs_flags32_t
                        == 0)
            {
                (*it).flags = ((*it).flags as ::core::ffi::c_uint
                    | (EcsIterTrivialSearch | EcsIterTrivialCached
                        | EcsIterTrivialChangeDetection)) as ecs_flags32_t;
                (*it).ids = (*(*cache).query).ids;
                (*it).sources = (*cache).sources;
                (*it).set_fields = flecs_ito_(
                    ::core::mem::size_of::<uint32_t>() as size_t,
                    flecs_signed_uint32_t__ != 0,
                    false_0 != 0,
                    ((1 as ::core::ffi::c_ulonglong)
                        << (*it).field_count as ::core::ffi::c_int)
                        .wrapping_sub(1 as ::core::ffi::c_ulonglong) as uint64_t,
                    b"illegal conversion from value ((1llu << it->field_count) - 1) to type uint32_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as uint32_t as ecs_flags32_t;
            } else {
                (*it).flags = ((*it).flags as ::core::ffi::c_uint
                    | (EcsIterTrivialSearch | EcsIterCached)) as ecs_flags32_t;
            }
        }
    } else if (*query).tree_cache_op as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)
    {
        let mut i_1: int32_t = 0;
        let mut op_count_0: int32_t = (*query).op_count;
        i_1 = ((*query).tree_cache_op as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as int32_t;
        while i_1 < op_count_0 {
            let ref mut fresh3 = *ctx.written.offset(i_1 as isize);
            *fresh3 = (*fresh3 as ::core::ffi::c_ulonglong
                | 1 as ::core::ffi::c_ulonglong) as uint64_t;
            i_1 += 1;
        }
        (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterTreeCached)
            as ecs_flags32_t;
    }
}
unsafe extern "C" fn flecs_query_change_detection(
    mut it: *mut ecs_iter_t,
    mut qit: *mut ecs_query_iter_t,
    mut impl_0: *mut ecs_query_impl_t,
) {
    if (*it).flags & EcsIterSkip as ecs_flags32_t == 0 {
        flecs_query_mark_fields_dirty(impl_0, it);
        if !(*qit).elem.is_null() {
            if (*impl_0).pub_0.flags & EcsQueryHasChangeDetection as ecs_flags32_t != 0 {
                flecs_query_sync_match_monitor(impl_0, (*qit).elem);
            }
        }
    }
}
unsafe extern "C" fn flecs_query_self_change_detection(
    mut it: *mut ecs_iter_t,
    mut qit: *mut ecs_query_iter_t,
    mut impl_0: *mut ecs_query_impl_t,
) {
    if (*it).table.is_null() || (*(*it).table).dirty_state.is_null() {
        return;
    }
    flecs_query_change_detection(it, qit, impl_0);
}
unsafe extern "C" fn flecs_iter_assert_columns(mut it: *mut ecs_iter_t) {
    let mut columns: *const int16_t = (*it).columns;
    let mut trs: *mut *const ecs_table_record_t = (*it).trs;
    let mut sources: *const ecs_entity_t = (*it).sources;
    let mut up_fields: ecs_flags32_t = (*it).up_fields;
    let mut i: int8_t = 0;
    let mut count: int8_t = (*it).field_count;
    i = 0 as int8_t;
    while (i as ::core::ffi::c_int) < count as ::core::ffi::c_int {
        let mut tr: *const ecs_table_record_t = *trs.offset(i as isize);
        let mut expected: int16_t = (if !tr.is_null() && *sources.offset(i as isize) == 0
            && up_fields as ::core::ffi::c_ulonglong
                & (1 as ::core::ffi::c_ulonglong) << i as ::core::ffi::c_int == 0
        {
            (*tr).column as ::core::ffi::c_int
        } else {
            -(1 as ::core::ffi::c_int)
        }) as int16_t;
        if !(*columns.offset(i as isize) as ::core::ffi::c_int
            == expected as ::core::ffi::c_int)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"columns[i] == expected\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                270 as int32_t,
                b"it->columns[%d]=%d does not match expected %d (tr=%p src=%llu up=%d)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                i as ::core::ffi::c_int,
                *columns.offset(i as isize) as ::core::ffi::c_int,
                expected as ::core::ffi::c_int,
                tr as *const ::core::ffi::c_void,
                *sources.offset(i as isize) as ::core::ffi::c_ulonglong,
                (up_fields >> i as ::core::ffi::c_int & 1 as ecs_flags32_t)
                    as ::core::ffi::c_int,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if *columns.offset(i as isize) as ::core::ffi::c_int
                == expected as ::core::ffi::c_int
            {} else {
                __assert_fail(
                    b"columns[i] == expected\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    270 as ::core::ffi::c_uint,
                    b"void flecs_iter_assert_columns(ecs_iter_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_op_ctx_fini(
    mut it: *mut ecs_iter_t,
    mut op: *const ecs_query_op_t,
    mut ctx: *mut ecs_query_op_ctx_t,
) {
    match (*op).kind as ::core::ffi::c_int {
        11 => {
            let mut a: *mut ecs_allocator_t = flecs_query_get_allocator(it);
            flecs_query_trav_cache_fini(a, &raw mut (*ctx).is.trav.cache);
        }
        7 | 8 | 47 | 48 | 49 | 50 | 51 | 52 | 40 | 39 => {
            let mut a_0: *mut ecs_allocator_t = flecs_query_get_allocator(it);
            let mut op_ctx: *mut ecs_query_up_ctx_t = &raw mut (*ctx).is.up;
            let mut impl_0: *mut ecs_query_up_impl_t = (*op_ctx).impl_0;
            if !impl_0.is_null() {
                let mut cache: *mut ecs_trav_up_cache_t = &raw mut (*impl_0).cache;
                if (*cache).dir as ::core::ffi::c_uint
                    == EcsTravDown as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    flecs_query_down_cache_fini(a_0, cache);
                } else {
                    flecs_query_up_cache_fini(cache);
                }
                flecs_bfree_w_dbg_info(
                    if !impl_0.is_null() {
                        flecs_allocator_get(
                            a_0,
                            ::core::mem::size_of::<ecs_query_up_impl_t>() as ecs_size_t,
                        )
                    } else {
                        ::core::ptr::null_mut::<ecs_block_allocator_t>()
                    },
                    impl_0 as *mut ::core::ffi::c_void,
                    b"ecs_query_up_impl_t\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn flecs_query_iter_fini_ctx(
    mut it: *mut ecs_iter_t,
    mut qit: *mut ecs_query_iter_t,
) {
    let mut query: *const ecs_query_impl_t = (*it).query as uintptr_t
        as *mut ecs_query_impl_t;
    let mut i: int32_t = 0;
    let mut first: int32_t = (*query).op_ctx_fini_first as int32_t;
    let mut last: int32_t = first + (*query).op_ctx_fini_count as int32_t;
    let mut ops: *mut ecs_query_op_t = (*query).ops;
    let mut ctx: *mut ecs_query_op_ctx_t = (*qit).op_ctx as *mut ecs_query_op_ctx_t;
    if ctx.is_null() {
        return;
    }
    i = first;
    while i < last {
        let mut op: *mut ecs_query_op_t = ops.offset(i as isize) as *mut ecs_query_op_t;
        flecs_query_op_ctx_fini(
            it,
            op,
            ctx.offset(i as isize) as *mut ecs_query_op_ctx_t,
        );
        i += 1;
    }
}
pub const FLECS_QUERY_ITER_CURSOR_SIZE: ecs_size_t = (::core::mem::size_of::<
    ecs_stack_cursor_t,
>() as ecs_size_t as size_t)
    .wrapping_sub(1 as size_t)
    .wrapping_div(::core::mem::align_of::<ecs_query_op_ctx_t>() as int64_t as size_t)
    .wrapping_add(1 as size_t)
    .wrapping_mul(::core::mem::align_of::<ecs_query_op_ctx_t>() as int64_t as size_t)
    as ecs_size_t;
unsafe extern "C" fn flecs_query_iter_layout(
    mut impl_0: *const ecs_query_impl_t,
    mut l: *mut ecs_query_iter_layout_t,
) {
    let mut q: *const ecs_query_t = &raw const (*impl_0).pub_0;
    let mut field_count: int32_t = (*q).field_count as int32_t;
    let mut op_ctx: bool = true_0 != 0;
    if !(*impl_0).cache.is_null() {
        if (*q).flags & EcsQueryIsCacheable as ecs_flags32_t != 0
            && (*q).flags & EcsQueryCacheWithFilter as ecs_flags32_t == 0
        {
            field_count = 0 as ::core::ffi::c_int as int32_t;
        }
        op_ctx = !(*impl_0).ops.is_null();
    }
    let mut op_count: int32_t = if (*impl_0).op_count != 0 {
        (*impl_0).op_count
    } else {
        1 as int32_t
    };
    (*l).field_count = field_count;
    (*l).op_ctx = op_ctx;
    (*l).written_size = ::core::mem::size_of::<ecs_write_flags_t>() as ecs_size_t
        * op_count as ecs_size_t;
    (*l).vars_size = ::core::mem::size_of::<ecs_var_t>() as ecs_size_t
        * (*impl_0).var_count as ecs_size_t;
    (*l).fields_size = (::core::mem::size_of::<ecs_id_t>() as ecs_size_t
        + ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t
        + ::core::mem::size_of::<*mut ecs_table_record_t>() as ecs_size_t)
        * field_count as ecs_size_t;
    let mut cols_size: ecs_size_t = ::core::mem::size_of::<int16_t>() as ecs_size_t
        * field_count as ecs_size_t;
    (*l).op_ctx_offset = (((*l).written_size + (*l).vars_size + (*l).fields_size
        + cols_size) as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(::core::mem::align_of::<ecs_query_op_ctx_t>() as int64_t as size_t)
        .wrapping_add(1 as size_t)
        .wrapping_mul(::core::mem::align_of::<ecs_query_op_ctx_t>() as int64_t as size_t)
        as ecs_size_t;
    (*l).op_ctx_size = if op_ctx as ::core::ffi::c_int != 0 {
        ::core::mem::size_of::<ecs_query_op_ctx_t>() as ecs_size_t
            * op_count as ecs_size_t
    } else {
        0 as ecs_size_t
    };
    (*l).total = (*l).op_ctx_offset + (*l).op_ctx_size;
    (*l).op_ctx_split = false_0 != 0;
    if (*l).total + FLECS_QUERY_ITER_CURSOR_SIZE > FLECS_STACK_PAGE_SIZE {
        (*l).op_ctx_split = true_0 != 0;
        (*l).total = (*l).op_ctx_offset;
    }
}
unsafe extern "C" fn flecs_query_iter_alloc(
    mut it: *mut ecs_iter_t,
    mut impl_0: *const ecs_query_impl_t,
) {
    let mut qit: *mut ecs_query_iter_t = &raw mut (*it).priv_.iter.query;
    let mut l: ecs_query_iter_layout_t = ecs_query_iter_layout_t {
        written_size: 0,
        vars_size: 0,
        fields_size: 0,
        op_ctx_offset: 0,
        op_ctx_size: 0,
        total: 0,
        field_count: 0,
        op_ctx: false,
        op_ctx_split: false,
    };
    flecs_query_iter_layout(impl_0, &raw mut l);
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut stack: *mut ecs_stack_t = &raw mut (*stage).allocators.iter_stack;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if !l.op_ctx_split {
        let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
            ::core::ffi::c_void,
        >();
        (*it).priv_.stack_cursor = flecs_stack_get_cursor_w_alloc(
            stack,
            l.total,
            ::core::mem::align_of::<ecs_query_op_ctx_t>() as int64_t as ecs_size_t,
            &raw mut data,
        );
        buf = data as *mut ::core::ffi::c_char;
    } else {
        (*it).priv_.stack_cursor = flecs_stack_get_cursor(stack);
        buf = flecs_stack_alloc(
            stack,
            l.total,
            ::core::mem::align_of::<ecs_query_op_ctx_t>() as int64_t as ecs_size_t,
        ) as *mut ::core::ffi::c_char;
        (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterOpCtxSplit)
            as ecs_flags32_t;
    }
    memset(
        buf as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (l.written_size + l.vars_size + l.fields_size) as size_t,
    );
    (*qit).written = buf as *mut ::core::ffi::c_void as *mut ecs_write_flags_t
        as *mut uint64_t;
    (*qit).vars = (if (*impl_0).var_count != 0 {
        buf.offset(l.written_size as isize) as *mut ::core::ffi::c_void as *mut ecs_var_t
    } else {
        ::core::ptr::null_mut::<ecs_var_t>()
    }) as *mut ecs_var_t;
    let mut i: int32_t = 0;
    let mut field_count: int32_t = l.field_count;
    if field_count != 0 {
        if !(*it).ids.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->ids == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                418 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*it).ids.is_null() {} else {
                __assert_fail(
                    b"it->ids == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    418 as ::core::ffi::c_uint,
                    b"void flecs_query_iter_alloc(ecs_iter_t *, const ecs_query_impl_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*it).sources.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->sources == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                419 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*it).sources.is_null() {} else {
                __assert_fail(
                    b"it->sources == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    419 as ::core::ffi::c_uint,
                    b"void flecs_query_iter_alloc(ecs_iter_t *, const ecs_query_impl_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*it).trs.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->trs == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                420 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*it).trs.is_null() {} else {
                __assert_fail(
                    b"it->trs == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    420 as ::core::ffi::c_uint,
                    b"void flecs_query_iter_alloc(ecs_iter_t *, const ecs_query_impl_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*it).columns.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->columns == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                421 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if (*it).columns.is_null() {} else {
                __assert_fail(
                    b"it->columns == ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    421 as ::core::ffi::c_uint,
                    b"void flecs_query_iter_alloc(ecs_iter_t *, const ecs_query_impl_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut fields: *mut ::core::ffi::c_char = buf
            .offset(l.written_size as isize)
            .offset(l.vars_size as isize);
        (*it).ids = fields as *mut ::core::ffi::c_void as *mut ecs_id_t;
        (*it).sources = fields
            .offset(
                (::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                    * field_count as ecs_size_t) as isize,
            ) as *mut ::core::ffi::c_void as *mut ecs_entity_t;
        (*it).trs = fields
            .offset(
                ((::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                    + ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t)
                    * field_count as ecs_size_t) as isize,
            ) as *mut ::core::ffi::c_void as *mut *const ecs_table_record_t;
        let mut columns: *mut int16_t = fields.offset(l.fields_size as isize)
            as *mut ::core::ffi::c_void as *mut int16_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < field_count {
            *columns.offset(i as isize) = -(1 as ::core::ffi::c_int) as int16_t;
            i += 1;
        }
        (*it).columns = columns;
    }
    if l.op_ctx {
        let mut op_ctx: *mut ecs_query_op_ctx_t = ::core::ptr::null_mut::<
            ecs_query_op_ctx_t,
        >();
        if l.op_ctx_split {
            op_ctx = flecs_iter_alloc(
                it,
                l.op_ctx_size,
                ::core::mem::align_of::<ecs_query_op_ctx_t>() as int64_t as ecs_size_t,
            ) as *mut ecs_query_op_ctx_t;
        } else {
            op_ctx = buf.offset(l.op_ctx_offset as isize) as *mut ::core::ffi::c_void
                as *mut ecs_query_op_ctx_t;
        }
        let mut zero_count: int32_t = (*impl_0).op_ctx_zero_count as int32_t;
        if zero_count != 0 {
            memset(
                op_ctx.offset((*impl_0).op_ctx_zero_first as isize)
                    as *mut ecs_query_op_ctx_t as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                (::core::mem::size_of::<ecs_query_op_ctx_t>() as ecs_size_t
                    * zero_count as ecs_size_t) as size_t,
            );
        }
        (*qit).op_ctx = op_ctx as *mut ecs_query_op_ctx_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_next(mut it: *mut ecs_iter_t) -> bool {
    let mut current_block: u64;
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            458 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                458 as ::core::ffi::c_uint,
                b"_Bool ecs_query_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*it).next
        == Some(ecs_query_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
        || (*it).next
            == Some(
                flecs_query_trivial_cached_next
                    as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
            )
        || (*it).next
            == Some(
                flecs_default_next_callback
                    as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
            ))
    {
        ecs_assert_log_(
            2 as int32_t,
            b"it->next == ecs_query_next || it->next == flecs_query_trivial_cached_next || it->next == flecs_default_next_callback\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            463 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*it).next
            == Some(ecs_query_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
            || (*it).next
                == Some(
                    flecs_query_trivial_cached_next
                        as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
                )
            || (*it).next
                == Some(
                    flecs_default_next_callback
                        as unsafe extern "C" fn(*mut ecs_iter_t) -> bool,
                )
        {} else {
            __assert_fail(
                b"it->next == ecs_query_next || it->next == flecs_query_trivial_cached_next || it->next == flecs_default_next_callback\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                463 as ::core::ffi::c_uint,
                b"_Bool ecs_query_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).flags
        & (EcsIterTrivialCached as ecs_flags32_t | EcsIterTrivialSearch as ecs_flags32_t)
        == EcsIterTrivialCached as ecs_flags32_t | EcsIterTrivialSearch as ecs_flags32_t
    {
        return flecs_query_trivial_cached_next(it);
    }
    let mut qit: *mut ecs_query_iter_t = &raw mut (*it).priv_.iter.query;
    let mut impl_0: *mut ecs_query_impl_t = (*it).query as uintptr_t
        as *mut ecs_query_impl_t;
    if impl_0.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"impl != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            482 as int32_t,
            b"cannot call ecs_query_next on invalid iterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !impl_0.is_null() {} else {
            __assert_fail(
                b"impl != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                482 as ::core::ffi::c_uint,
                b"_Bool ecs_query_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*impl_0).pub_0.term_count == 0 {
        (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterSkip)
            as ecs_flags32_t;
        ecs_iter_fini(it);
        (*(*it).world).info.queries_ran_total += 1;
        return false_0 != 0;
    }
    let mut ctx: ecs_query_run_ctx_t = ecs_query_run_ctx_t {
        written: ::core::ptr::null_mut::<uint64_t>(),
        op_index: 0,
        vars: ::core::ptr::null_mut::<ecs_var_t>(),
        op_ctx: ::core::ptr::null_mut::<ecs_query_op_ctx_t>(),
        query_vars: ::core::ptr::null::<ecs_query_var_t>(),
        it: ::core::ptr::null_mut::<ecs_iter_t>(),
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        query: ::core::ptr::null::<ecs_query_impl_t>(),
        qit: ::core::ptr::null_mut::<ecs_query_iter_t>(),
    };
    flecs_query_iter_run_ctx_init(it, &raw mut ctx);
    let mut redo: bool = (*it).flags & EcsIterIsValid as ecs_flags32_t != 0;
    if redo {
        if (*it).flags & EcsIterTrivialChangeDetection as ecs_flags32_t != 0 {
            flecs_query_self_change_detection(it, qit, impl_0);
        } else {
            flecs_query_change_detection(it, qit, impl_0);
        }
    }
    (*it).flags = ((*it).flags as ::core::ffi::c_uint
        & !((1 as ::core::ffi::c_uint) << 18 as ::core::ffi::c_uint)) as ecs_flags32_t;
    (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterIsValid) as ecs_flags32_t;
    (*it).frame_offset += (*it).count;
    if (*it).flags & EcsIterTrivialCached as ecs_flags32_t != 0 {
        if (*it).flags & EcsIterTrivialSearch as ecs_flags32_t != 0 {
            if flecs_query_is_trivial_cache_search(&raw mut ctx) {
                return true_0 != 0;
            }
        } else if (*it).flags & EcsIterTrivialTest as ecs_flags32_t != 0 {
            if flecs_query_is_trivial_cache_test(&raw mut ctx, redo) {
                return true_0 != 0;
            }
        }
    } else {
        if (*it).flags & EcsIterCached as ecs_flags32_t != 0 {
            if (*it).flags & EcsIterTrivialSearch as ecs_flags32_t != 0 {
                if flecs_query_is_cache_search(&raw mut ctx, redo) {
                    (*it).table = (*ctx.vars.offset(0 as ::core::ffi::c_int as isize))
                        .range
                        .table;
                    (*it).count = ecs_table_count((*it).table);
                    (*it).entities = ecs_table_entities((*it).table);
                    current_block = 11879298917871679342;
                } else {
                    current_block = 10853015579903106591;
                }
            } else if (*it).flags & EcsIterTrivialTest as ecs_flags32_t != 0 {
                if flecs_query_is_cache_test(&raw mut ctx, redo) {
                    current_block = 11879298917871679342;
                } else {
                    current_block = 10853015579903106591;
                }
            } else {
                current_block = 10853015579903106591;
            }
        } else if (*it).flags & EcsIterTreeCached as ecs_flags32_t != 0 {
            if flecs_query_tree_cache_search(&raw mut ctx, redo) {
                current_block = 11879298917871679342;
            } else {
                current_block = 10853015579903106591;
            }
        } else if (*it).flags & EcsIterTrivialSearch as ecs_flags32_t != 0 {
            let mut op_ctx: *mut ecs_query_trivial_ctx_t = &raw mut (*ctx
                .op_ctx
                .offset(0 as ::core::ffi::c_int as isize))
                .is
                .trivial;
            if flecs_query_is_trivial_search(&raw mut ctx, op_ctx, redo) {
                current_block = 11879298917871679342;
            } else {
                current_block = 10853015579903106591;
            }
        } else if (*it).flags & EcsIterTrivialSparse as ecs_flags32_t != 0 {
            if flecs_query_trivial_sparse_search(&raw mut ctx, redo) {
                current_block = 11879298917871679342;
            } else {
                current_block = 10853015579903106591;
            }
        } else if (*it).flags & EcsIterTrivialTest as ecs_flags32_t != 0 {
            let mut fields: int32_t = (*ctx.query).pub_0.term_count as int32_t;
            let mut mask: ecs_flags64_t = ((2 as ::core::ffi::c_ulonglong)
                << fields - 1 as int32_t)
                .wrapping_sub(1 as ::core::ffi::c_ulonglong) as ecs_flags64_t;
            if flecs_query_trivial_test(&raw mut ctx, redo, mask) {
                current_block = 11879298917871679342;
            } else {
                current_block = 10853015579903106591;
            }
        } else {
            let mut ops: *const ecs_query_op_t = (*qit).ops as *const ecs_query_op_t;
            if flecs_query_run_until(
                redo,
                &raw mut ctx,
                ops,
                -(1 as ::core::ffi::c_int) as ecs_query_lbl_t,
                (*qit).op as ecs_query_lbl_t,
                (*impl_0).op_count - 1 as int32_t,
            ) {
                if !((*ops.offset(ctx.op_index as isize)).kind as ::core::ffi::c_int
                    == EcsQueryYield as ::core::ffi::c_int)
                {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"ops[ctx.op_index].kind == EcsQueryYield\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        580 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_2: {
                    if (*ops.offset(ctx.op_index as isize)).kind as ::core::ffi::c_int
                        == EcsQueryYield as ::core::ffi::c_int
                    {} else {
                        __assert_fail(
                            b"ops[ctx.op_index].kind == EcsQueryYield\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            580 as ::core::ffi::c_uint,
                            b"_Bool ecs_query_next(ecs_iter_t *)\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                };
                flecs_query_set_iter_this(it, &raw mut ctx);
                if !((*it).count >= 0 as int32_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"it->count >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        582 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_3: {
                    if (*it).count >= 0 as int32_t {} else {
                        __assert_fail(
                            b"it->count >= 0\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            582 as ::core::ffi::c_uint,
                            b"_Bool ecs_query_next(ecs_iter_t *)\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                };
                (*qit).op = flecs_itolbl(
                    (ctx.op_index as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        as int64_t,
                ) as int16_t;
                flecs_iter_assert_columns(it);
                current_block = 11879298917871679342;
            } else {
                current_block = 10853015579903106591;
            }
        }
        match current_block {
            10853015579903106591 => {}
            _ => return true_0 != 0,
        }
    }
    if (*impl_0).pub_0.write_fields & (*impl_0).pub_0.fixed_fields != 0 {
        flecs_query_mark_fixed_fields_dirty(impl_0, it);
    }
    if !(*ctx.query).monitor.is_null() {
        flecs_query_update_fixed_monitor(
            ctx.query as uintptr_t as *mut ecs_query_impl_t,
        );
    }
    (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterSkip) as ecs_flags32_t;
    ecs_iter_fini(it);
    (*(*it).world).info.queries_ran_total += 1;
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_trivial_cached_next(
    mut it: *mut ecs_iter_t,
) -> bool {
    if it.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"it != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            631 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !it.is_null() {} else {
            __assert_fail(
                b"it != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                631 as ::core::ffi::c_uint,
                b"_Bool flecs_query_trivial_cached_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut qit: *mut ecs_query_iter_t = &raw mut (*it).priv_.iter.query;
    let mut impl_0: *mut ecs_query_impl_t = (*it).query as uintptr_t
        as *mut ecs_query_impl_t;
    if impl_0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"impl != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            635 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !impl_0.is_null() {} else {
            __assert_fail(
                b"impl != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                635 as ::core::ffi::c_uint,
                b"_Bool flecs_query_trivial_cached_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ctx: ecs_query_run_ctx_t = ecs_query_run_ctx_t {
        written: ::core::ptr::null_mut::<uint64_t>(),
        op_index: 0,
        vars: ::core::ptr::null_mut::<ecs_var_t>(),
        op_ctx: ::core::ptr::null_mut::<ecs_query_op_ctx_t>(),
        query_vars: ::core::ptr::null::<ecs_query_var_t>(),
        it: ::core::ptr::null_mut::<ecs_iter_t>(),
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        query: ::core::ptr::null::<ecs_query_impl_t>(),
        qit: ::core::ptr::null_mut::<ecs_query_iter_t>(),
    };
    flecs_query_iter_run_ctx_init(it, &raw mut ctx);
    let mut redo: bool = (*it).flags & EcsIterIsValid as ecs_flags32_t != 0;
    if redo {
        flecs_query_self_change_detection(it, qit, impl_0);
    }
    (*it).flags = ((*it).flags as ::core::ffi::c_uint
        & !((1 as ::core::ffi::c_uint) << 18 as ::core::ffi::c_uint)) as ecs_flags32_t;
    (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterIsValid) as ecs_flags32_t;
    (*it).frame_offset += (*it).count;
    if (*it).flags & (1 as ecs_flags32_t) << 14 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"it->flags & EcsIterTrivialCached\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            650 as int32_t,
            b"query does not have trivial cache, use ecs_query_next instead\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*it).flags & (1 as ecs_flags32_t) << 14 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"it->flags & (1u << 14u)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                650 as ::core::ffi::c_uint,
                b"_Bool flecs_query_trivial_cached_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).flags & (1 as ecs_flags32_t) << 8 as ::core::ffi::c_uint == 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"it->flags & EcsIterTrivialSearch\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            652 as int32_t,
            b"iterator is constrained, use ecs_query_next instead\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*it).flags & (1 as ecs_flags32_t) << 8 as ::core::ffi::c_uint != 0 {} else {
            __assert_fail(
                b"it->flags & (1u << 8u)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                652 as ::core::ffi::c_uint,
                b"_Bool flecs_query_trivial_cached_next(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_query_is_trivial_cache_search(&raw mut ctx) {
        return true_0 != 0;
    }
    (*it).flags = ((*it).flags as ::core::ffi::c_uint | EcsIterSkip) as ecs_flags32_t;
    ecs_iter_fini(it);
    (*(*it).world).info.queries_ran_total += 1;
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_iter_fini(mut it: *mut ecs_iter_t) {
    let mut qit: *mut ecs_query_iter_t = &raw mut (*it).priv_.iter.query;
    let mut q: *const ecs_query_t = (*it).query;
    if q.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            674 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                674 as ::core::ffi::c_uint,
                b"void flecs_query_iter_fini(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            675 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                675 as ::core::ffi::c_uint,
                b"void flecs_query_iter_fini(ecs_iter_t *)\0" as *const u8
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
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            675 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                675 as ::core::ffi::c_uint,
                b"void flecs_query_iter_fini(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*it).flags & (EcsIterIsValid as ecs_flags32_t | EcsIterSkip as ecs_flags32_t)
        == EcsIterIsValid as ecs_flags32_t
    {
        flecs_query_change_detection(it, qit, q as uintptr_t as *mut ecs_query_impl_t);
    }
    if (*it).flags & EcsIterProfile as ecs_flags32_t != 0 {
        let mut str: *mut ::core::ffi::c_char = ecs_query_plan_w_profile(q, it);
        printf(b"%s\n\0" as *const u8 as *const ::core::ffi::c_char, str);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
    }
    let mut op_count: int32_t = (*(q as uintptr_t as *mut ecs_query_impl_t)).op_count;
    flecs_iter_free(
        (*qit).profile as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ecs_query_op_profile_t>() as ecs_size_t
            * op_count as ecs_size_t,
    );
    if (*q).term_count == 0 {
        (*it).query = ::core::ptr::null::<ecs_query_t>();
        return;
    }
    if (*it).flags & EcsIterTrivialSparse as ecs_flags32_t != 0
        && !(*qit).op_ctx.is_null()
    {
        let mut op_ctx: *mut ecs_query_sparse_trivial_ctx_t = &raw mut (*(*qit)
            .op_ctx
            .offset(0 as ::core::ffi::c_int as isize))
            .is
            .sparse_trivial;
        if !(*op_ctx).entities.is_null() {
            flecs_iter_free(
                (*op_ctx).entities as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t * 1024 as ecs_size_t,
            );
        }
    }
    if (*it).flags & EcsIterOpCtxFini as ecs_flags32_t != 0 {
        flecs_query_iter_fini_ctx(it, qit);
    }
    if (*it).flags & EcsIterOpCtxSplit as ecs_flags32_t != 0 {
        let mut l: ecs_query_iter_layout_t = ecs_query_iter_layout_t {
            written_size: 0,
            vars_size: 0,
            fields_size: 0,
            op_ctx_offset: 0,
            op_ctx_size: 0,
            total: 0,
            field_count: 0,
            op_ctx: false,
            op_ctx_split: false,
        };
        flecs_query_iter_layout(q as uintptr_t as *mut ecs_query_impl_t, &raw mut l);
        if !l.op_ctx_split {
            ecs_assert_log_(
                7 as int32_t,
                b"l.op_ctx_split\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                717 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if l.op_ctx_split {} else {
                __assert_fail(
                    b"l.op_ctx_split\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    717 as ::core::ffi::c_uint,
                    b"void flecs_query_iter_fini(ecs_iter_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_iter_free((*qit).op_ctx as *mut ::core::ffi::c_void, l.op_ctx_size);
        flecs_iter_free((*qit).written as *mut ::core::ffi::c_void, l.total);
    }
    (*qit).vars = ::core::ptr::null_mut::<ecs_var_t>();
    (*qit).written = ::core::ptr::null_mut::<uint64_t>();
    (*qit).op_ctx = ::core::ptr::null_mut::<ecs_query_op_ctx_t>();
    (*it).query = ::core::ptr::null::<ecs_query_t>();
}
unsafe extern "C" fn flecs_query_validate_final_fields(mut q: *const ecs_query_t) {
    let mut impl_0: *mut ecs_query_impl_t = q as uintptr_t as *mut ecs_query_impl_t;
    let mut world: *mut ecs_world_t = (*q).world;
    if (*impl_0).final_terms == 0 {
        return;
    }
    if (*world).cr_isa_wildcard.is_null() {
        return;
    }
    let mut i: int32_t = 0;
    let mut count: int32_t = (*impl_0).pub_0.term_count as int32_t;
    let mut terms: *mut ecs_term_t = (*impl_0).pub_0.terms;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        let mut id: ecs_id_t = (*term).id;
        if !((*impl_0).final_terms as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << i == 0)
        {
            if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_PAIR as ::core::ffi::c_ulonglong
                || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
            {
                id = ((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_id_t;
            }
            if !ecs_id_is_wildcard(id) {
                if !flecs_components_get(
                        world,
                        ECS_PAIR
                            | (EcsIsA << 32 as ::core::ffi::c_int)
                                .wrapping_add(id as uint32_t as ecs_id_t),
                    )
                    .is_null()
                {
                    let mut query_str: *mut ::core::ffi::c_char = ecs_query_str(q);
                    let mut id_str: *mut ::core::ffi::c_char = ecs_id_str(world, id);
                    ecs_abort_(
                        1 as int32_t,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        772 as int32_t,
                        b"query '%s' was created before '(IsA, %s)' relationship, create query after adding inheritance relationship or add 'Inheritable' trait to '%s'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        query_str,
                        id_str,
                        id_str,
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                    abort();
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_iter(
    mut world: *const ecs_world_t,
    mut q: *const ecs_query_t,
) -> ecs_iter_t {
    let mut it: ecs_iter_t = ecs_iter_t {
        stage: ::core::ptr::null_mut::<ecs_world_t>(),
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        offset: 0,
        count: 0,
        entities: ::core::ptr::null::<ecs_entity_t>(),
        ptrs: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        trs: ::core::ptr::null_mut::<*const ecs_table_record_t>(),
        columns: ::core::ptr::null::<int16_t>(),
        sizes: ::core::ptr::null::<ecs_size_t>(),
        table: ::core::ptr::null_mut::<ecs_table_t>(),
        other_table: ::core::ptr::null_mut::<ecs_table_t>(),
        ids: ::core::ptr::null_mut::<ecs_id_t>(),
        sources: ::core::ptr::null_mut::<ecs_entity_t>(),
        constrained_vars: 0,
        set_fields: 0,
        ref_fields: 0,
        row_fields: 0,
        up_fields: 0,
        system: 0,
        event: 0,
        event_id: 0,
        event_cur: 0,
        field_count: 0,
        term_index: 0,
        query: ::core::ptr::null::<ecs_query_t>(),
        param: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        delta_time: 0.,
        delta_system_time: 0.,
        frame_offset: 0,
        flags: 0,
        interrupted_by: 0,
        priv_: ecs_iter_private_t {
            iter: C2RustUnnamed_1 {
                query: ecs_query_iter_t {
                    vars: ::core::ptr::null_mut::<ecs_var_t>(),
                    query_vars: ::core::ptr::null::<ecs_query_var_t>(),
                    ops: ::core::ptr::null::<ecs_query_op_t>(),
                    op_ctx: ::core::ptr::null_mut::<ecs_query_op_ctx_t>(),
                    written: ::core::ptr::null_mut::<uint64_t>(),
                    profile: ::core::ptr::null_mut::<ecs_query_op_profile_t>(),
                    op: 0,
                    group: ::core::ptr::null_mut::<ecs_query_cache_group_t>(),
                    tables: ::core::ptr::null_mut::<ecs_vec_t>(),
                    all_tables: ::core::ptr::null_mut::<ecs_vec_t>(),
                    elem: ::core::ptr::null_mut::<ecs_query_cache_match_t>(),
                    cur: 0,
                    all_cur: 0,
                    iter_single_group: false,
                    trivial: ecs_query_trivial_ctx_t {
                        it: ecs_table_cache_iter_t {
                            elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                            remaining: 0,
                            cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                            flags: 0,
                        },
                        tr: ::core::ptr::null::<ecs_table_record_t>(),
                        start_from: 0,
                        first_to_eval: 0,
                    },
                },
            },
            entity_iter: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            stack_cursor: ::core::ptr::null_mut::<ecs_stack_cursor_t>(),
        },
        next: None,
        callback: None,
        fini: None,
        chain_it: ::core::ptr::null_mut::<ecs_iter_t>(),
    };
    let mut qit: *mut ecs_query_iter_t = &raw mut it.priv_.iter.query;
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            792 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                792 as ::core::ffi::c_uint,
                b"ecs_iter_t flecs_query_iter(const ecs_world_t *, const ecs_query_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_check_exclusive_world_access_write((*q).world);
    flecs_query_validate_final_fields(q);
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            802 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                802 as ::core::ffi::c_uint,
                b"ecs_iter_t flecs_query_iter(const ecs_world_t *, const ecs_query_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            802 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                802 as ::core::ffi::c_uint,
                b"ecs_iter_t flecs_query_iter(const ecs_world_t *, const ecs_query_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_query_impl_t = q as uintptr_t as *mut ecs_query_impl_t;
    it.stage = world as uintptr_t as *mut ecs_world_t;
    if flecs_poly_is_(
        it.stage as *const ::core::ffi::c_void,
        ecs_world_t_magic as int32_t,
    ) as ::core::ffi::c_int != 0
        && flecs_poly_is_(
            (*q).stage as *const ::core::ffi::c_void,
            ecs_stage_t_magic as int32_t,
        ) as ::core::ffi::c_int != 0
    {
        it.stage = (*q).stage as uintptr_t as *mut ecs_world_t;
    }
    it.world = (*q).world;
    if !flecs_poly_is_(it.world as *const ::core::ffi::c_void, 0x65637377 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"flecs_poly_is(it.world, ecs_world_t)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            819 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if flecs_poly_is_(
            it.world as *const ::core::ffi::c_void,
            0x65637377 as int32_t,
        ) {} else {
            __assert_fail(
                b"flecs_poly_is_(it.world, (0x65637377))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                819 as ::core::ffi::c_uint,
                b"ecs_iter_t flecs_query_iter(const ecs_world_t *, const ecs_query_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*it.world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0
        || it.stage != it.world)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!(it.world->flags & EcsWorldMultiThreaded) || it.stage != it.world\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            822 as int32_t,
            b"create iterator for stage when world is in multithreaded mode\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*it.world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0
            || it.stage != it.world
        {} else {
            __assert_fail(
                b"!(it.world->flags & (1u << 7)) || it.stage != it.world\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                822 as ::core::ffi::c_uint,
                b"ecs_iter_t flecs_query_iter(const ecs_world_t *, const ecs_query_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    it.query = q;
    it.system = (*q).entity;
    it.next = Some(ecs_query_next as unsafe extern "C" fn(*mut ecs_iter_t) -> bool)
        as ecs_iter_next_action_t;
    it.fini = Some(flecs_query_iter_fini as unsafe extern "C" fn(*mut ecs_iter_t) -> ())
        as ecs_iter_fini_action_t;
    it.field_count = (*q).field_count;
    it.sizes = (*q).sizes;
    it.set_fields = (*q).set_fields;
    it.ref_fields = (*q).fixed_fields | (*q).row_fields | (*q).var_fields;
    it.row_fields = (*q).row_fields;
    it.up_fields = 0 as ecs_flags32_t;
    flecs_query_apply_iter_flags(&raw mut it, q);
    if (*q).term_count == 0 {
        flecs_iter_init(it.stage, &raw mut it, false_0 != 0);
    }
    (*qit).query_vars = (*impl_0).vars;
    (*qit).ops = (*impl_0).ops;
    if (*q).flags & EcsQueryMatchEmptyTables as ecs_flags32_t != 0 {
        it.flags = (it.flags as ::core::ffi::c_uint | EcsIterMatchEmptyTables)
            as ecs_flags32_t;
    }
    flecs_query_cache_iter_init(&raw mut it, qit, impl_0);
    if (*q).term_count == 0 {
        let mut op_count: int32_t = if (*impl_0).op_count != 0 {
            (*impl_0).op_count
        } else {
            1 as int32_t
        };
        (*qit).profile = flecs_iter_calloc(
            &raw mut it,
            ::core::mem::size_of::<ecs_query_op_profile_t>() as ecs_size_t
                * op_count as ecs_size_t,
            ::core::mem::align_of::<ecs_query_op_profile_t>() as int64_t as ecs_size_t,
        ) as *mut ecs_query_op_profile_t;
        return it;
    }
    let mut i: int32_t = 0;
    let mut var_count: int32_t = (*impl_0).var_count;
    flecs_query_iter_alloc(&raw mut it, impl_0);
    let mut op_count_0: int32_t = if (*impl_0).op_count != 0 {
        (*impl_0).op_count
    } else {
        1 as int32_t
    };
    (*qit).profile = flecs_iter_calloc(
        &raw mut it,
        ::core::mem::size_of::<ecs_query_op_profile_t>() as ecs_size_t
            * op_count_0 as ecs_size_t,
        ::core::mem::align_of::<ecs_query_op_profile_t>() as int64_t as ecs_size_t,
    ) as *mut ecs_query_op_profile_t;
    i = 1 as ::core::ffi::c_int as int32_t;
    while i < var_count {
        (*(*qit).vars.offset(i as isize)).entity = EcsWildcard;
        i += 1;
    }
    flecs_query_iter_constrain(&raw mut it);
    return it;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_trivial_has_range(
    mut q: *const ecs_query_t,
    mut it: *mut ecs_iter_t,
    mut world: *const ecs_world_t,
    mut table: *mut ecs_table_t,
    mut offset: int32_t,
    mut count: int32_t,
) -> ::core::ffi::c_int {
    let mut entities: *const ecs_entity_t = ::core::ptr::null::<ecs_entity_t>();
    let mut current_block: u64;
    let mut flags: ecs_flags32_t = (*q).flags;
    let mut trivial_flags: ecs_flags32_t = EcsQueryIsTrivial as ecs_flags32_t
        | EcsQueryMatchOnlySelf as ecs_flags32_t;
    if !(*(q as uintptr_t as *mut ecs_query_impl_t)).cache.is_null()
        || flags & trivial_flags != trivial_flags
            && flags & EcsQuerySelfTrivial as ecs_flags32_t == 0
        || flags & EcsQueryMatchWildcards as ecs_flags32_t != 0 || (*q).row_fields != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let ref mut fresh4 = (*(q as uintptr_t as *mut ecs_query_t)).eval_count;
    *fresh4 += 1;
    if table.is_null() || offset + count > ecs_table_count(table) {
        return 0 as ::core::ffi::c_int;
    }
    if !flecs_table_bloom_filter_test(table, (*q).bloom_filter) {
        return 0 as ::core::ffi::c_int;
    }
    let mut lit: ecs_iter_t = ecs_iter_t {
        stage: ::core::ptr::null_mut::<ecs_world_t>(),
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        offset: 0,
        count: 0,
        entities: ::core::ptr::null::<ecs_entity_t>(),
        ptrs: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        trs: ::core::ptr::null_mut::<*const ecs_table_record_t>(),
        columns: ::core::ptr::null::<int16_t>(),
        sizes: ::core::ptr::null::<ecs_size_t>(),
        table: ::core::ptr::null_mut::<ecs_table_t>(),
        other_table: ::core::ptr::null_mut::<ecs_table_t>(),
        ids: ::core::ptr::null_mut::<ecs_id_t>(),
        sources: ::core::ptr::null_mut::<ecs_entity_t>(),
        constrained_vars: 0,
        set_fields: 0,
        ref_fields: 0,
        row_fields: 0,
        up_fields: 0,
        system: 0,
        event: 0,
        event_id: 0,
        event_cur: 0,
        field_count: 0,
        term_index: 0,
        query: ::core::ptr::null::<ecs_query_t>(),
        param: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        delta_time: 0.,
        delta_system_time: 0.,
        frame_offset: 0,
        flags: 0,
        interrupted_by: 0,
        priv_: ecs_iter_private_t {
            iter: C2RustUnnamed_1 {
                query: ecs_query_iter_t {
                    vars: ::core::ptr::null_mut::<ecs_var_t>(),
                    query_vars: ::core::ptr::null::<ecs_query_var_t>(),
                    ops: ::core::ptr::null::<ecs_query_op_t>(),
                    op_ctx: ::core::ptr::null_mut::<ecs_query_op_ctx_t>(),
                    written: ::core::ptr::null_mut::<uint64_t>(),
                    profile: ::core::ptr::null_mut::<ecs_query_op_profile_t>(),
                    op: 0,
                    group: ::core::ptr::null_mut::<ecs_query_cache_group_t>(),
                    tables: ::core::ptr::null_mut::<ecs_vec_t>(),
                    all_tables: ::core::ptr::null_mut::<ecs_vec_t>(),
                    elem: ::core::ptr::null_mut::<ecs_query_cache_match_t>(),
                    cur: 0,
                    all_cur: 0,
                    iter_single_group: false,
                    trivial: ecs_query_trivial_ctx_t {
                        it: ecs_table_cache_iter_t {
                            elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                            remaining: 0,
                            cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
                            flags: 0,
                        },
                        tr: ::core::ptr::null::<ecs_table_record_t>(),
                        start_from: 0,
                        first_to_eval: 0,
                    },
                },
            },
            entity_iter: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            stack_cursor: ::core::ptr::null_mut::<ecs_stack_cursor_t>(),
        },
        next: None,
        callback: None,
        fini: None,
        chain_it: ::core::ptr::null_mut::<ecs_iter_t>(),
    };
    lit.stage = world as uintptr_t as *mut ecs_world_t;
    lit.world = (*q).world as uintptr_t as *mut ecs_world_t;
    lit.query = q;
    lit.system = (*q).entity;
    lit.field_count = (*q).field_count;
    lit.sizes = (*q).sizes;
    lit.set_fields = (*q).set_fields;
    lit.table = table;
    lit.offset = offset;
    lit.count = count;
    flecs_iter_init(lit.stage, &raw mut lit, true_0 != 0);
    lit.flags = (lit.flags as ::core::ffi::c_uint | EcsIterIsValid) as ecs_flags32_t;
    if flags & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint != 0 {
        lit.flags = (lit.flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 10 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        lit.flags = (lit.flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 10 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
    memcpy(
        lit.ids as uintptr_t as *mut ecs_id_t as *mut ::core::ffi::c_void,
        (*q).ids as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
            .wrapping_mul((*q).field_count as size_t),
    );
    let mut terms: *const ecs_term_t = (*q).terms;
    let mut columns: *mut int16_t = lit.columns as uintptr_t as *mut int16_t;
    let mut t: int32_t = 0;
    let mut term_count: int32_t = (*q).term_count as int32_t;
    t = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(t < term_count) {
            current_block = 11636175345244025579;
            break;
        }
        let mut term: *const ecs_term_t = terms.offset(t as isize) as *const ecs_term_t;
        let mut up: bool = (*term).src.id as ::core::ffi::c_ulonglong & EcsUp
            != 0 as ::core::ffi::c_ulonglong;
        let mut is_not: bool = (*term).oper as ::core::ffi::c_int
            == EcsNot as ::core::ffi::c_int;
        let mut tr: *const ecs_table_record_t = ::core::ptr::null::<
            ecs_table_record_t,
        >();
        let mut cr: *mut ecs_component_record_t = flecs_components_get(
            lit.world,
            (*term).id,
        );
        if !cr.is_null() {
            tr = flecs_component_get_table(cr, table);
        }
        if tr.is_null() {
            if up {
                current_block = 9524852685758056524;
                break;
            }
            if !is_not {
                current_block = 12420150735633508120;
                break;
            }
        } else {
            if is_not {
                current_block = 12420150735633508120;
                break;
            }
            let ref mut fresh5 = *lit.trs.offset((*term).field_index as isize);
            *fresh5 = tr;
            *columns.offset((*term).field_index as isize) = (*tr).column;
        }
        t += 1;
    }
    match current_block {
        9524852685758056524 => {
            lit.flags = (lit.flags as ::core::ffi::c_uint | EcsIterSkip)
                as ecs_flags32_t;
            ecs_iter_fini(&raw mut lit);
            let ref mut fresh6 = (*(q as uintptr_t as *mut ecs_query_t)).eval_count;
            *fresh6 -= 1;
            return -(1 as ::core::ffi::c_int);
        }
        12420150735633508120 => {
            lit.flags = (lit.flags as ::core::ffi::c_uint | EcsIterSkip)
                as ecs_flags32_t;
            ecs_iter_fini(&raw mut lit);
            return 0 as ::core::ffi::c_int;
        }
        _ => {
            entities = ecs_table_entities(table);
            if !entities.is_null() {
                lit.entities = entities.offset(offset as isize) as *const ecs_entity_t;
            }
            *it = lit;
            return 1 as ::core::ffi::c_int;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_query_iter(
    mut world: *const ecs_world_t,
    mut q: *const ecs_query_t,
) -> ecs_iter_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1015 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1015 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_query_iter(const ecs_world_t *, const ecs_query_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if q.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"q != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1016 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !q.is_null() {} else {
            __assert_fail(
                b"q != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval_iter.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1016 as ::core::ffi::c_uint,
                b"ecs_iter_t ecs_query_iter(const ecs_world_t *, const ecs_query_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let ref mut fresh0 = (*(q as uintptr_t as *mut ecs_query_t)).eval_count;
    *fresh0 += 1;
    return flecs_query_iter(world, q);
}

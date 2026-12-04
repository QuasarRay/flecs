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
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn flecs_sparse_get_dense(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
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
    fn flecs_component_get_table(
        cr: *const ecs_component_record_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_table(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_table_t;
    fn ecs_lookup_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        path: *const ::core::ffi::c_char,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
        recursive: bool,
    ) -> ecs_entity_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_field_is_set(it: *const ecs_iter_t, index: int8_t) -> bool;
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
    fn flecs_table_cache_get_elem(
        cache: *const ecs_table_cache_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_cache_elem_t;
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
    fn flecs_component_second_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_components_next(
        world: *const ecs_world_t,
        it: *mut ecs_components_iter_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_query_is_cache_search(ctx: *const ecs_query_run_ctx_t, redo: bool) -> bool;
    fn flecs_query_is_cache_test(ctx: *const ecs_query_run_ctx_t, redo: bool) -> bool;
    fn flecs_query_cache_search(ctx: *const ecs_query_run_ctx_t, redo: bool) -> bool;
    fn flecs_query_cache_test(ctx: *const ecs_query_run_ctx_t, redo: bool) -> bool;
    fn flecs_query_trivial_test(
        ctx: *const ecs_query_run_ctx_t,
        first: bool,
        field_set: ecs_flags64_t,
    ) -> bool;
    fn flecs_query_trivial_search(
        ctx: *const ecs_query_run_ctx_t,
        op_ctx: *mut ecs_query_trivial_ctx_t,
        redo: bool,
        field_set: ecs_flags64_t,
    ) -> bool;
    fn flecs_query_set_iter_this(it: *mut ecs_iter_t, ctx: *const ecs_query_run_ctx_t);
    fn flecs_op_ctx_(ctx: *const ecs_query_run_ctx_t) -> *mut ecs_query_op_ctx_t;
    fn flecs_query_op_ctx_fini(
        it: *mut ecs_iter_t,
        op: *const ecs_query_op_t,
        ctx: *mut ecs_query_op_ctx_t,
    );
    fn flecs_query_var_get_range(
        var_id: int32_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_table_range_t;
    fn flecs_query_var_get_table(
        var_id: int32_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> *mut ecs_table_t;
    fn flecs_query_get_table(
        op: *const ecs_query_op_t,
        ref_0: *const ecs_query_ref_t,
        ref_kind: ecs_flags16_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> *mut ecs_table_t;
    fn flecs_query_get_range(
        op: *const ecs_query_op_t,
        ref_0: *const ecs_query_ref_t,
        ref_kind: ecs_flags16_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_table_range_t;
    fn flecs_query_var_get_entity(
        var_id: ecs_var_id_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_entity_t;
    fn flecs_query_var_reset(var_id: ecs_var_id_t, ctx: *const ecs_query_run_ctx_t);
    fn flecs_query_var_set_range(
        op: *const ecs_query_op_t,
        var_id: ecs_var_id_t,
        table: *mut ecs_table_t,
        offset: int32_t,
        count: int32_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_query_var_set_entity(
        op: *const ecs_query_op_t,
        var_id: ecs_var_id_t,
        entity: ecs_entity_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_query_set_vars_w_var_refs(
        op: *const ecs_query_op_t,
        id: ecs_id_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_query_op_get_id_w_written(
        op: *const ecs_query_op_t,
        written: uint64_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_id_t;
    fn flecs_query_op_get_id(
        op: *const ecs_query_op_t,
        ctx: *const ecs_query_run_ctx_t,
    ) -> ecs_id_t;
    fn flecs_query_next_column(
        table: *mut ecs_table_t,
        id: ecs_id_t,
        column: int32_t,
    ) -> int16_t;
    fn flecs_query_it_set_tr(
        it: *mut ecs_iter_t,
        field_index: int32_t,
        tr: *const ecs_table_record_t,
    );
    fn flecs_query_set_match(
        op: *const ecs_query_op_t,
        table: *mut ecs_table_t,
        column: int32_t,
        ctx: *const ecs_query_run_ctx_t,
    );
    fn flecs_query_table_filter(
        table: *mut ecs_table_t,
        other: ecs_query_lbl_t,
        filter_mask: ecs_flags32_t,
    ) -> bool;
    fn flecs_query_sparse(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_sparse_with(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
        not: bool,
    ) -> bool;
    fn flecs_query_sparse_up(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_sparse_self_up(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_tree_and(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_tree_and_wildcard(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
        bulk_return: bool,
    ) -> bool;
    fn flecs_query_tree_pre(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_tree_post(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_tree_up_pre(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
        self_0: bool,
    ) -> bool;
    fn flecs_query_tree_up_post(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
        self_0: bool,
    ) -> bool;
    fn flecs_query_tree_up_not(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
        self_0: bool,
    ) -> bool;
    fn flecs_query_tree_with(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_children(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_toggle(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_toggle_option(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_pred_eq_match(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_pred_neq_match(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_pred_eq(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_pred_eq_name(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_pred_neq(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_pred_neq_name(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_member_eq(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_query_member_neq(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *mut ecs_query_run_ctx_t,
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
    fn flecs_query_trav(
        op: *const ecs_query_op_t,
        redo: bool,
        ctx: *const ecs_query_run_ctx_t,
    ) -> bool;
    fn flecs_itolbl(val: int64_t) -> ecs_query_lbl_t;
    fn flecs_query_ref_flags(flags: ecs_flags16_t, kind: ecs_flags16_t) -> ecs_flags16_t;
    fn flecs_ref_is_written(
        op: *const ecs_query_op_t,
        ref_0: *const ecs_query_ref_t,
        kind: ecs_flags16_t,
        written: uint64_t,
    ) -> bool;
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
    fn flecs_table_offset_search_w_inherited(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        offset: int32_t,
        id: ecs_id_t,
        id_out: *mut ecs_id_t,
    ) -> int32_t;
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
pub type C2RustUnnamed_6 = ::core::ffi::c_uint;
pub const EcsQueryNothing: C2RustUnnamed_6 = 64;
pub const EcsQueryYield: C2RustUnnamed_6 = 63;
pub const EcsQueryPairEq: C2RustUnnamed_6 = 62;
pub const EcsQueryContain: C2RustUnnamed_6 = 61;
pub const EcsQuerySetId: C2RustUnnamed_6 = 60;
pub const EcsQuerySetIds: C2RustUnnamed_6 = 59;
pub const EcsQuerySetFixed: C2RustUnnamed_6 = 58;
pub const EcsQuerySetThis: C2RustUnnamed_6 = 57;
pub const EcsQuerySetVars: C2RustUnnamed_6 = 56;
pub const EcsQueryLookup: C2RustUnnamed_6 = 55;
pub const EcsQueryChildrenWc: C2RustUnnamed_6 = 54;
pub const EcsQueryChildren: C2RustUnnamed_6 = 53;
pub const EcsQueryTreeSelfUpNot: C2RustUnnamed_6 = 52;
pub const EcsQueryTreeUpNot: C2RustUnnamed_6 = 51;
pub const EcsQueryTreeSelfUpPost: C2RustUnnamed_6 = 50;
pub const EcsQueryTreeUpPost: C2RustUnnamed_6 = 49;
pub const EcsQueryTreeSelfUpPre: C2RustUnnamed_6 = 48;
pub const EcsQueryTreeUpPre: C2RustUnnamed_6 = 47;
pub const EcsQueryTreePost: C2RustUnnamed_6 = 46;
pub const EcsQueryTreePre: C2RustUnnamed_6 = 45;
pub const EcsQueryTreeWith: C2RustUnnamed_6 = 44;
pub const EcsQueryTreeWildcard: C2RustUnnamed_6 = 43;
pub const EcsQueryTree: C2RustUnnamed_6 = 42;
pub const EcsQuerySparseWith: C2RustUnnamed_6 = 41;
pub const EcsQuerySparseUp: C2RustUnnamed_6 = 40;
pub const EcsQuerySparseSelfUp: C2RustUnnamed_6 = 39;
pub const EcsQuerySparseNot: C2RustUnnamed_6 = 38;
pub const EcsQuerySparse: C2RustUnnamed_6 = 37;
pub const EcsQueryToggleOption: C2RustUnnamed_6 = 36;
pub const EcsQueryToggle: C2RustUnnamed_6 = 35;
pub const EcsQueryMemberNeq: C2RustUnnamed_6 = 34;
pub const EcsQueryMemberEq: C2RustUnnamed_6 = 33;
pub const EcsQueryPredNeqMatch: C2RustUnnamed_6 = 32;
pub const EcsQueryPredEqMatch: C2RustUnnamed_6 = 31;
pub const EcsQueryPredNeqName: C2RustUnnamed_6 = 30;
pub const EcsQueryPredEqName: C2RustUnnamed_6 = 29;
pub const EcsQueryPredNeq: C2RustUnnamed_6 = 28;
pub const EcsQueryPredEq: C2RustUnnamed_6 = 27;
pub const EcsQueryEnd: C2RustUnnamed_6 = 26;
pub const EcsQueryNot: C2RustUnnamed_6 = 25;
pub const EcsQueryIfSet: C2RustUnnamed_6 = 24;
pub const EcsQueryIfVar: C2RustUnnamed_6 = 23;
pub const EcsQueryOptional: C2RustUnnamed_6 = 22;
pub const EcsQueryOr: C2RustUnnamed_6 = 21;
pub const EcsQueryReset: C2RustUnnamed_6 = 20;
pub const EcsQueryEach: C2RustUnnamed_6 = 19;
pub const EcsQueryIdsAll: C2RustUnnamed_6 = 18;
pub const EcsQueryIdsLeft: C2RustUnnamed_6 = 17;
pub const EcsQueryIdsRight: C2RustUnnamed_6 = 16;
pub const EcsQueryIds: C2RustUnnamed_6 = 15;
pub const EcsQueryNotFrom: C2RustUnnamed_6 = 14;
pub const EcsQueryOrFrom: C2RustUnnamed_6 = 13;
pub const EcsQueryAndFrom: C2RustUnnamed_6 = 12;
pub const EcsQueryTrav: C2RustUnnamed_6 = 11;
pub const EcsQueryWithWcTgt: C2RustUnnamed_6 = 10;
pub const EcsQueryWith: C2RustUnnamed_6 = 9;
pub const EcsQuerySelfUp: C2RustUnnamed_6 = 8;
pub const EcsQueryUp: C2RustUnnamed_6 = 7;
pub const EcsQueryIsCache: C2RustUnnamed_6 = 6;
pub const EcsQueryCache: C2RustUnnamed_6 = 5;
pub const EcsQueryTriv: C2RustUnnamed_6 = 4;
pub const EcsQueryAndWcTgt: C2RustUnnamed_6 = 3;
pub const EcsQueryAndAny: C2RustUnnamed_6 = 2;
pub const EcsQueryAnd: C2RustUnnamed_6 = 1;
pub const EcsQueryAll: C2RustUnnamed_6 = 0;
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
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateDontInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_int;
pub const EcsIdMatchDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 23 as ::core::ffi::c_int;
pub const EcsIdOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_int;
pub const EcsIdHasDerived: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 28 as ::core::ffi::c_int;
pub const EcsTermMatchAny: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsTermMatchAnySrc: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsTermIdInherited: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_int;
pub const EcsTableIsPrefab: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsTableHasDerived: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_uint;
pub const EcsTableIsDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_uint;
pub const EcsTableNotQueryable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_uint;
pub const EcsTableEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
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
pub const EcsQueryMatchEmptyTables: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_uint;
pub const EcsQueryIsEntity: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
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
pub const flecs_signed_int8_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_int16_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_query_must_search_derived(
    mut op: *const ecs_query_op_t,
    mut cr: *const ecs_component_record_t,
    mut table: *mut ecs_table_t,
    mut tr: *const ecs_table_record_t,
) -> bool {
    return (*op).match_flags as ::core::ffi::c_uint & EcsTermIdInherited != 0
        && (*cr).flags & EcsIdHasDerived as ecs_flags32_t != 0
        && (*table).flags & EcsTableHasDerived as ecs_flags32_t != 0
        && !(tr.offset_from((*(*table)._).records) as ::core::ffi::c_long
            >= (*(*table)._).inherited_start as ::core::ffi::c_long);
}
unsafe extern "C" fn flecs_query_search_derived(
    mut ctx: *const ecs_query_run_ctx_t,
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
) -> int16_t {
    let mut column: int32_t = flecs_table_offset_search_w_inherited(
        (*ctx).world,
        table,
        0 as int32_t,
        id,
        ::core::ptr::null_mut::<ecs_id_t>(),
    );
    if !(column != -(1 as int32_t)) {
        ecs_assert_log_(
            7 as int32_t,
            b"column != -1\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                as *const ::core::ffi::c_char,
            48 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if column != -(1 as int32_t) {} else {
            __assert_fail(
                b"column != -1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                48 as ::core::ffi::c_uint,
                b"int16_t flecs_query_search_derived(const ecs_query_run_ctx_t *, ecs_table_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        column < 0 as int32_t,
        column as uint64_t,
        b"illegal conversion from value (column) to type int16_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int16_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_select_w_id(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut id: ecs_id_t,
    mut filter_mask: ecs_flags32_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_and_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .and_;
    let mut cr: *mut ecs_component_record_t = (*op_ctx).cr;
    let mut table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
    if !redo {
        if cr.is_null() || (*cr).id != id {
            (*op_ctx).cr = flecs_components_get((*ctx).world, id);
            cr = (*op_ctx).cr;
            if cr.is_null() {
                return false_0 != 0;
            }
        }
        if (*(*ctx).query).pub_0.flags & EcsQueryMatchEmptyTables as ecs_flags32_t != 0 {
            if !flecs_table_cache_iter(
                &raw mut (*cr).cache,
                &raw mut (*op_ctx).it,
                EcsTableEmpty as ecs_flags32_t | EcsTableNotEmpty as ecs_flags32_t,
            ) {
                return false_0 != 0;
            }
        } else if !flecs_table_cache_iter(
            &raw mut (*cr).cache,
            &raw mut (*op_ctx).it,
            EcsTableNotEmpty as ecs_flags32_t,
        ) {
            return false_0 != 0
        }
    }
    loop {
        let mut next_table: bool = !redo;
        if redo {
            if (*op_ctx).it.cur.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"op_ctx->it.cur != NULL\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    86 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !(*op_ctx).it.cur.is_null() {} else {
                    __assert_fail(
                        b"op_ctx->it.cur != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        86 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_select_w_id(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, ecs_id_t, ecs_flags32_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            table = (*(*op_ctx).it.cur).table;
            if (*op_ctx).remaining as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
                next_table = true_0 != 0;
            } else if (*op).match_flags as ::core::ffi::c_uint & EcsTermIdInherited != 0
            {
                let mut column: int32_t = flecs_table_offset_search_w_inherited(
                    (*ctx).world,
                    table,
                    (*op_ctx).column as int32_t + 1 as int32_t,
                    (*cr).id,
                    ::core::ptr::null_mut::<ecs_id_t>(),
                );
                if column == -(1 as int32_t) {
                    next_table = true_0 != 0;
                } else {
                    (*op_ctx).column = flecs_ito_(
                        ::core::mem::size_of::<int16_t>() as size_t,
                        flecs_signed_int16_t__ != 0,
                        column < 0 as int32_t,
                        column as uint64_t,
                        b"illegal conversion from value (column) to type int16_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as int16_t;
                    (*op_ctx).remaining -= 1;
                }
            } else {
                (*op_ctx).column = flecs_query_next_column(
                    table,
                    (*cr).id,
                    (*op_ctx).column as int32_t,
                );
                (*op_ctx).remaining -= 1;
            }
        }
        if next_table {
            let mut elem: *const ecs_table_cache_elem_t = flecs_table_cache_next(
                &raw mut (*op_ctx).it,
            );
            if elem.is_null() {
                return false_0 != 0;
            }
            table = (*elem).table;
            if flecs_query_must_search_derived(op, cr, table, (*elem).tr) {
                (*op_ctx).column = flecs_query_search_derived(ctx, table, (*cr).id);
                (*op_ctx).remaining = flecs_ito_(
                    ::core::mem::size_of::<int16_t>() as size_t,
                    flecs_signed_int16_t__ != 0,
                    ((*table).type_0.count - 1 as int32_t) < 0 as int32_t,
                    ((*table).type_0.count - 1 as int32_t) as uint64_t,
                    b"illegal conversion from value (table->type.count - 1) to type int16_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int16_t;
            } else {
                (*op_ctx).column = (*elem).index;
                (*op_ctx).remaining = flecs_ito_(
                    ::core::mem::size_of::<int16_t>() as size_t,
                    flecs_signed_int16_t__ != 0,
                    ((*elem).count as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        < 0 as ::core::ffi::c_int,
                    ((*elem).count as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        as uint64_t,
                    b"illegal conversion from value (elem->count - 1) to type int16_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int16_t;
            }
        }
        flecs_query_var_set_range(
            op,
            (*op).src.var,
            table,
            0 as int32_t,
            0 as int32_t,
            ctx,
        );
        if !flecs_query_table_filter(table, (*op).other, filter_mask) {
            break;
        }
    }
    flecs_query_set_match(op, table, (*op_ctx).column as int32_t, ctx);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_select(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut id: ecs_id_t = 0 as ecs_id_t;
    if !redo {
        id = flecs_query_op_get_id(op, ctx);
    }
    return flecs_query_select_w_id(
        op,
        redo,
        ctx,
        id,
        EcsTableNotQueryable as ecs_flags32_t | EcsTableIsPrefab as ecs_flags32_t
            | EcsTableIsDisabled as ecs_flags32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_with(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_and_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .and_;
    let mut cr: *mut ecs_component_record_t = (*op_ctx).cr;
    let mut table: *mut ecs_table_t = flecs_query_get_table(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        ctx,
    );
    if table.is_null() {
        return false_0 != 0;
    }
    if !redo {
        let mut tr: *const ecs_table_record_t = ::core::ptr::null::<
            ecs_table_record_t,
        >();
        if !cr.is_null() && (*op_ctx).prev_table == table
            && (*op).flags as ::core::ffi::c_int
                & (EcsQueryIsVar << EcsQueryFirst | EcsQueryIsVar << EcsQuerySecond) == 0
        {
            tr = (*op_ctx).prev_tr;
        } else {
            let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
            if cr.is_null() || (*cr).id != id {
                let mut field_index: int8_t = (*op).field_index;
                if field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
                    let mut cr_cache: *mut *mut ecs_component_record_t = (*(*ctx).query)
                        .cr_cache;
                    cr = *cr_cache.offset(field_index as isize);
                    if cr.is_null() || (*cr).id != id {
                        let ref mut fresh2 = *cr_cache.offset(field_index as isize);
                        *fresh2 = flecs_components_get((*ctx).world, id);
                        cr = *fresh2;
                    }
                } else {
                    cr = flecs_components_get((*ctx).world, id);
                }
                (*op_ctx).cr = cr;
                if cr.is_null() {
                    return false_0 != 0;
                }
            }
            if id < FLECS_HI_COMPONENT_ID as ecs_id_t
                && (*op).match_flags as ::core::ffi::c_uint & EcsTermIdInherited == 0
            {
                let mut res: int16_t = *(*table).component_map.offset(id as isize);
                if res != 0 {
                    let mut type_index: int32_t = if res as ::core::ffi::c_int
                        > 0 as ::core::ffi::c_int
                    {
                        *(*table)
                            .column_map
                            .offset(
                                ((*table).type_0.count + (res as int32_t - 1 as int32_t))
                                    as isize,
                            ) as int32_t
                    } else {
                        -(res as int32_t) - 1 as int32_t
                    };
                    tr = (*(*table)._).records.offset(type_index as isize)
                        as *mut ecs_table_record_t;
                    if !((*tr).hdr.cr == cr) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tr->hdr.cr == cr\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            199 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label: {
                        if (*tr).hdr.cr == cr {} else {
                            __assert_fail(
                                b"tr->hdr.cr == cr\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                199 as ::core::ffi::c_uint,
                                b"_Bool flecs_query_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                } else {
                    tr = ::core::ptr::null::<ecs_table_record_t>();
                }
                (*op_ctx).it.cur = ::core::ptr::null::<ecs_table_cache_elem_t>();
            } else {
                let mut elem: *const ecs_table_cache_elem_t = flecs_table_cache_get_elem(
                    &raw mut (*cr).cache,
                    table,
                );
                tr = if !elem.is_null() {
                    (*elem).tr
                } else {
                    ::core::ptr::null_mut::<ecs_table_record_t>()
                };
                (*op_ctx).it.cur = elem;
            }
            (*op_ctx).prev_table = table;
            (*op_ctx).prev_tr = tr;
        }
        if tr.is_null() {
            return false_0 != 0;
        }
        if flecs_query_must_search_derived(op, cr, table, tr) {
            (*op_ctx).column = flecs_query_search_derived(ctx, table, (*cr).id);
            (*op_ctx).remaining = flecs_ito_(
                ::core::mem::size_of::<int16_t>() as size_t,
                flecs_signed_int16_t__ != 0,
                (*table).type_0.count < 0 as int32_t,
                (*table).type_0.count as uint64_t,
                b"illegal conversion from value (table->type.count) to type int16_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int16_t;
        } else {
            (*op_ctx).column = (*tr).index;
            (*op_ctx).remaining = flecs_ito_(
                ::core::mem::size_of::<int16_t>() as size_t,
                flecs_signed_int16_t__ != 0,
                ((*tr).count as ::core::ffi::c_int) < 0 as ::core::ffi::c_int,
                (*tr).count as uint64_t,
                b"illegal conversion from value (tr->count) to type int16_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int16_t;
        }
    } else {
        if !((*op_ctx).remaining as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
            ecs_assert_log_(
                7 as int32_t,
                b"op_ctx->remaining >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                227 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*op_ctx).remaining as ::core::ffi::c_int >= 0 as ::core::ffi::c_int
            {} else {
                __assert_fail(
                    b"op_ctx->remaining >= 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    227 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*op_ctx).remaining -= 1;
        if (*op_ctx).remaining as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
            return false_0 != 0;
        }
        if (*op).match_flags as ::core::ffi::c_uint & EcsTermIdInherited != 0 {
            let mut column: int32_t = flecs_table_offset_search_w_inherited(
                (*ctx).world,
                table,
                (*op_ctx).column as int32_t + 1 as int32_t,
                (*cr).id,
                ::core::ptr::null_mut::<ecs_id_t>(),
            );
            if column == -(1 as int32_t) {
                return false_0 != 0;
            }
            (*op_ctx).column = flecs_ito_(
                ::core::mem::size_of::<int16_t>() as size_t,
                flecs_signed_int16_t__ != 0,
                column < 0 as int32_t,
                column as uint64_t,
                b"illegal conversion from value (column) to type int16_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as int16_t;
        } else {
            if !(((*op_ctx).remaining as int32_t + (*op_ctx).column as int32_t)
                < (*table).type_0.count)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"(op_ctx->remaining + op_ctx->column) < table->type.count\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    243 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_1: {
                if ((*op_ctx).remaining as int32_t + (*op_ctx).column as int32_t)
                    < (*table).type_0.count
                {} else {
                    __assert_fail(
                        b"(op_ctx->remaining + op_ctx->column) < table->type.count\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        243 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*op_ctx).column = flecs_query_next_column(
                table,
                (*cr).id,
                (*op_ctx).column as int32_t,
            );
            if !((*op_ctx).column as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"op_ctx->column != -1\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    246 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_2: {
                if (*op_ctx).column as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)
                {} else {
                    __assert_fail(
                        b"op_ctx->column != -1\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        246 as ::core::ffi::c_uint,
                        b"_Bool flecs_query_with(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
    }
    flecs_query_set_match(op, table, (*op_ctx).column as int32_t, ctx);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_all(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut field_index: int8_t = (*op).field_index;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if written as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << (*op).src.var as ::core::ffi::c_int != 0
    {
        if field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
            *(*it).ids.offset(field_index as isize) = EcsWildcard as ecs_id_t;
        }
        return !redo;
    } else {
        let mut op_ctx: *mut ecs_query_all_ctx_t = &raw mut (*(flecs_op_ctx_
            as unsafe extern "C" fn(
                *const ecs_query_run_ctx_t,
            ) -> *mut ecs_query_op_ctx_t)(ctx))
            .is
            .all;
        let mut world: *mut ecs_world_t = (*ctx).world;
        let mut tables: *mut ecs_sparse_t = &raw mut (*world).store.tables;
        let mut match_empty: bool = (*(*ctx).query).pub_0.flags
            & EcsQueryMatchEmptyTables as ecs_flags32_t != 0;
        let mut table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
        if !redo {
            (*op_ctx).cur = 0 as ::core::ffi::c_int as int32_t;
            (*op_ctx).dummy_tr.column = -(1 as ::core::ffi::c_int) as int16_t;
            (*op_ctx).dummy_tr.index = -(1 as ::core::ffi::c_int) as int16_t;
            (*op_ctx).dummy_tr.count = 0 as int16_t;
            (*op_ctx).dummy_tr.hdr.cr = ::core::ptr::null_mut::<
                ecs_component_record_t,
            >();
            if field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
                *(*it).ids.offset(field_index as isize) = EcsWildcard as ecs_id_t;
                flecs_query_it_set_tr(
                    it,
                    field_index as int32_t,
                    &raw mut (*op_ctx).dummy_tr,
                );
            }
            table = &raw mut (*world).store.root;
        } else if (*op_ctx).cur < flecs_sparse_count(tables) {
            table = flecs_sparse_get_dense(
                tables,
                ::core::mem::size_of::<ecs_table_t>() as ecs_size_t,
                (*op_ctx).cur,
            ) as *mut ecs_table_t;
        } else {
            return false_0 != 0
        }
        loop {
            (*op_ctx).cur += 1;
            if match_empty as ::core::ffi::c_int != 0 || ecs_table_count(table) != 0 {
                if !flecs_query_table_filter(
                    table,
                    (*op).other,
                    EcsTableNotQueryable as ecs_flags32_t
                        | EcsTableIsPrefab as ecs_flags32_t
                        | EcsTableIsDisabled as ecs_flags32_t,
                ) {
                    (*op_ctx).dummy_tr.hdr.table = table;
                    flecs_query_var_set_range(
                        op,
                        (*op).src.var,
                        table,
                        0 as int32_t,
                        0 as int32_t,
                        ctx,
                    );
                    return true_0 != 0;
                }
            }
            if !((*op_ctx).cur < flecs_sparse_count(tables)) {
                break;
            }
            table = flecs_sparse_get_dense(
                tables,
                ::core::mem::size_of::<ecs_table_t>() as ecs_size_t,
                (*op_ctx).cur,
            ) as *mut ecs_table_t;
        }
        return false_0 != 0;
    };
}
unsafe extern "C" fn flecs_query_select_dont_fragment(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_and_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .and_;
    let mut world: *mut ecs_world_t = (*ctx).world;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut field_index: int8_t = (*op).field_index;
    if !redo {
        (*op_ctx).df_cr = (*world).cr_non_fragmenting_head;
        (*op_ctx).row = -(1 as ::core::ffi::c_int) as int32_t;
    }
    while !(*op_ctx).df_cr.is_null() {
        let mut cr: *mut ecs_component_record_t = (*op_ctx).df_cr;
        if !(ecs_id_is_wildcard((*cr).id) as ::core::ffi::c_int != 0
            || (*cr).sparse.is_null())
        {
            let mut entities: *const uint64_t = flecs_sparse_ids(
                (*cr).sparse as *const ecs_sparse_t,
            );
            let mut count: int32_t = flecs_sparse_count(
                (*cr).sparse as *const ecs_sparse_t,
            );
            loop {
                (*op_ctx).row += 1;
                if !((*op_ctx).row < count) {
                    break;
                }
                let mut r: *mut ecs_record_t = flecs_entities_get(
                    world,
                    *entities.offset((*op_ctx).row as isize) as ecs_entity_t,
                );
                if r.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        344 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if !r.is_null() {} else {
                        __assert_fail(
                            b"r != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            344 as ::core::ffi::c_uint,
                            b"_Bool flecs_query_select_dont_fragment(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut table: *mut ecs_table_t = (*r).table;
                if flecs_query_table_filter(
                    table,
                    (*op).other,
                    EcsTableNotQueryable as ecs_flags32_t
                        | EcsTableIsPrefab as ecs_flags32_t
                        | EcsTableIsDisabled as ecs_flags32_t,
                ) {
                    continue;
                }
                flecs_query_var_set_range(
                    op,
                    (*op).src.var,
                    table,
                    ((*r).row & 0x7ffffff as uint32_t) as int32_t,
                    1 as int32_t,
                    ctx,
                );
                if field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
                    *(*it).ids.offset(field_index as isize) = (*cr).id;
                    flecs_query_it_set_tr(
                        it,
                        field_index as int32_t,
                        ::core::ptr::null::<ecs_table_record_t>(),
                    );
                }
                flecs_query_set_vars(op, (*cr).id, ctx);
                return true_0 != 0;
            }
            (*op_ctx).row = -(1 as ::core::ffi::c_int) as int32_t;
        }
        (*op_ctx).df_cr = (*(*op_ctx).df_cr).non_fragmenting.next
            as *mut ecs_component_record_t;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_and(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    if written as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << (*op).src.var as ::core::ffi::c_int != 0
    {
        return flecs_query_with(op, redo, ctx)
    } else {
        let mut op_ctx: *mut ecs_query_and_ctx_t = &raw mut (*(flecs_op_ctx_
            as unsafe extern "C" fn(
                *const ecs_query_run_ctx_t,
            ) -> *mut ecs_query_op_ctx_t)(ctx))
            .is
            .and_;
        if !redo {
            (*op_ctx).non_fragmenting = false_0 != 0;
        }
        if !(*op_ctx).non_fragmenting {
            if flecs_query_select(op, redo, ctx) {
                return true_0 != 0;
            }
            let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
            if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_PAIR as ::core::ffi::c_ulonglong
                || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
                || !ecs_id_is_wildcard(id)
                || (*(*ctx).world).cr_non_fragmenting_head.is_null()
            {
                return false_0 != 0;
            }
            (*op_ctx).non_fragmenting = true_0 != 0;
            return flecs_query_select_dont_fragment(op, false_0 != 0, ctx);
        }
        return flecs_query_select_dont_fragment(op, true_0 != 0, ctx);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_and_any(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut match_flags: ecs_flags16_t = (*op).match_flags;
    if redo {
        if match_flags as ::core::ffi::c_uint & EcsTermMatchAnySrc != 0 {
            return false_0 != 0;
        }
    }
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    let mut remaining: int32_t = 1 as int32_t;
    let mut result: bool = false;
    if flecs_ref_is_written(
        op,
        &raw const (*op).src,
        EcsQuerySrc as ecs_flags16_t,
        written,
    ) {
        result = flecs_query_with(op, redo, ctx);
    } else {
        result = flecs_query_select(op, redo, ctx);
        remaining = 0 as ::core::ffi::c_int as int32_t;
    }
    let mut op_ctx: *mut ecs_query_and_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .and_;
    if match_flags as ::core::ffi::c_uint & EcsTermMatchAny != 0
        && (*op_ctx).remaining as ::core::ffi::c_int != 0
    {
        (*op_ctx).remaining = flecs_ito_(
            ::core::mem::size_of::<int16_t>() as size_t,
            flecs_signed_int16_t__ != 0,
            remaining < 0 as int32_t,
            remaining as uint64_t,
            b"illegal conversion from value (remaining) to type int16_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int16_t;
    }
    let mut field: int32_t = (*op).field_index as int32_t;
    if field != -(1 as int32_t) {
        *(*(*ctx).it).ids.offset(field as isize) = flecs_query_op_get_id(op, ctx);
    }
    flecs_query_it_set_tr(
        (*ctx).it,
        field,
        if !(*op_ctx).it.cur.is_null() {
            (*(*op_ctx).it.cur).tr
        } else {
            ::core::ptr::null_mut::<ecs_table_record_t>()
        },
    );
    return result;
}
unsafe extern "C" fn flecs_query_and_wctgt(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_and_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .and_;
    if !redo {
        (*op_ctx).non_fragmenting = false_0 != 0;
    }
    let mut sparse_redo: bool = true_0 != 0;
    if !(*op_ctx).non_fragmenting {
        let mut result: bool = flecs_query_and(op, redo, ctx);
        if result {
            return true_0 != 0;
        }
        let mut cr: *mut ecs_component_record_t = (*op_ctx).cr;
        if cr.is_null() {
            return false_0 != 0;
        }
        if (*cr).flags & EcsIdMatchDontFragment as ecs_flags32_t == 0
            && (*cr).id
                != ECS_PAIR
                    | (EcsWildcard << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
        {
            return false_0 != 0;
        }
        (*op_ctx).non_fragmenting = true_0 != 0;
        sparse_redo = false_0 != 0;
    }
    return flecs_query_sparse(op, sparse_redo, ctx);
}
unsafe extern "C" fn flecs_query_with_wctgt(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_and_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .and_;
    if !redo {
        (*op_ctx).non_fragmenting = false_0 != 0;
    }
    let mut sparse_redo: bool = true_0 != 0;
    if !(*op_ctx).non_fragmenting {
        let mut result: bool = flecs_query_with(op, redo, ctx);
        if result {
            return true_0 != 0;
        }
        if (*op_ctx).cr.is_null() {
            return false_0 != 0;
        }
        if (*(*op_ctx).cr).flags & EcsIdMatchDontFragment as ecs_flags32_t == 0 {
            return false_0 != 0;
        }
        (*op_ctx).non_fragmenting = true_0 != 0;
        sparse_redo = false_0 != 0;
    }
    return flecs_query_sparse_with(op, sparse_redo, ctx, false_0 != 0);
}
unsafe extern "C" fn flecs_query_triv(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_trivial_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .trivial;
    let mut termset: ecs_flags64_t = (*op).src.entity as ecs_flags64_t;
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    let ref mut fresh5 = *(*ctx)
        .written
        .offset(
            ((*ctx).op_index as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize,
        );
    *fresh5 = (*fresh5 as ::core::ffi::c_ulonglong | 1 as ::core::ffi::c_ulonglong)
        as uint64_t;
    if written as ::core::ffi::c_ulonglong & 1 as ::core::ffi::c_ulonglong != 0 {
        flecs_query_set_iter_this((*ctx).it, ctx);
        return flecs_query_trivial_test(ctx, redo, termset);
    } else {
        return flecs_query_trivial_search(ctx, op_ctx, redo, termset)
    };
}
unsafe extern "C" fn flecs_query_cache(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    let ref mut fresh4 = *(*ctx)
        .written
        .offset(
            ((*ctx).op_index as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize,
        );
    *fresh4 = (*fresh4 as ::core::ffi::c_ulonglong | 1 as ::core::ffi::c_ulonglong)
        as uint64_t;
    if written as ::core::ffi::c_ulonglong & 1 as ::core::ffi::c_ulonglong != 0 {
        return flecs_query_cache_test(ctx, redo)
    } else {
        return flecs_query_cache_search(ctx, redo)
    };
}
unsafe extern "C" fn flecs_query_is_cache(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
    let ref mut fresh3 = *(*ctx)
        .written
        .offset(
            ((*ctx).op_index as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize,
        );
    *fresh3 = (*fresh3 as ::core::ffi::c_ulonglong | 1 as ::core::ffi::c_ulonglong)
        as uint64_t;
    if written as ::core::ffi::c_ulonglong & 1 as ::core::ffi::c_ulonglong != 0 {
        return flecs_query_is_cache_test(ctx, redo)
    } else {
        return flecs_query_is_cache_search(ctx, redo)
    };
}
unsafe extern "C" fn flecs_query_next_inheritable_id(
    mut world: *mut ecs_world_t,
    mut type_0: *mut ecs_type_t,
    mut index: int32_t,
) -> int32_t {
    let mut i: int32_t = 0;
    i = index;
    while i < (*type_0).count {
        let mut cr: *mut ecs_component_record_t = flecs_components_get(
            world,
            *(*type_0).array.offset(i as isize),
        );
        if (*cr).flags & EcsIdOnInstantiateDontInherit as ecs_flags32_t == 0 {
            return i;
        }
        i += 1;
    }
    return -(1 as int32_t);
}
unsafe extern "C" fn flecs_query_x_from(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
    mut oper: ecs_oper_kind_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_xfrom_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .xfrom;
    let mut world: *mut ecs_world_t = (*ctx).world;
    let mut type_0: *mut ecs_type_t = ::core::ptr::null_mut::<ecs_type_t>();
    let mut type_id: ecs_entity_t = 0;
    let mut i: int32_t = 0;
    if !redo {
        type_id = flecs_query_op_get_id(op, ctx) as ecs_entity_t;
        (*op_ctx).type_id = type_id;
        if !ecs_is_alive(world, type_id) {
            ecs_assert_log_(
                7 as int32_t,
                b"ecs_is_alive(world, type_id)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                598 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if ecs_is_alive(world, type_id) {} else {
                __assert_fail(
                    b"ecs_is_alive(world, type_id)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    598 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_x_from(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, ecs_oper_kind_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut r: *mut ecs_record_t = flecs_entities_get(world, type_id);
        if r.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                600 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !r.is_null() {} else {
                __assert_fail(
                    b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    600 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_x_from(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, ecs_oper_kind_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut table: *mut ecs_table_t = (*r).table;
        if table.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                602 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !table.is_null() {} else {
                __assert_fail(
                    b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    602 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_x_from(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *, ecs_oper_kind_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*op_ctx).type_0 = &raw mut (*table).type_0;
        type_0 = (*op_ctx).type_0;
        (*op_ctx).first_id_index = flecs_query_next_inheritable_id(
            world,
            type_0,
            0 as int32_t,
        );
        (*op_ctx).cur_id_index = (*op_ctx).first_id_index;
        if (*op_ctx).cur_id_index == -(1 as int32_t) {
            return false_0 != 0;
        }
    } else {
        type_id = (*op_ctx).type_id;
        type_0 = (*op_ctx).type_0;
    }
    let mut ids: *mut ecs_id_t = (*type_0).array;
    let mut src_written: bool = true_0 != 0;
    if (*op).flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0 {
        let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
        src_written = written as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << (*op).src.var as ::core::ffi::c_int
            != 0;
    }
    's_135: loop {
        let mut id_index: int32_t = (*op_ctx).cur_id_index;
        if !src_written {
            let mut first_id: ecs_entity_t = *ids.offset(id_index as isize)
                as ecs_entity_t;
            if !flecs_query_select_w_id(
                op,
                redo,
                ctx,
                first_id as ecs_id_t,
                EcsTableNotQueryable as ecs_flags32_t | EcsTableIsPrefab as ecs_flags32_t
                    | EcsTableIsDisabled as ecs_flags32_t,
            ) {
                if oper as ::core::ffi::c_uint
                    == EcsOrFrom as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    id_index = flecs_query_next_inheritable_id(
                        world,
                        type_0,
                        id_index + 1 as int32_t,
                    );
                    if id_index != -(1 as int32_t) {
                        (*op_ctx).cur_id_index = id_index;
                        redo = false_0 != 0;
                        continue;
                    }
                }
                return false_0 != 0;
            } else {
                id_index += 1;
            }
        } else if redo as ::core::ffi::c_int != 0
            && src_written as ::core::ffi::c_int != 0
        {
            return false_0 != 0
        }
        let mut src_table: *mut ecs_table_t = flecs_query_get_table(
            op,
            &raw const (*op).src,
            EcsQuerySrc as ecs_flags16_t,
            ctx,
        );
        if src_table.is_null() {
            continue;
        }
        redo = true_0 != 0;
        if !src_written
            && oper as ::core::ffi::c_uint
                == EcsOrFrom as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if !((*op_ctx).cur_id_index != (*op_ctx).first_id_index) {
                break;
            }
            i = (*op_ctx).first_id_index;
            while i < (*op_ctx).cur_id_index {
                let mut cr: *mut ecs_component_record_t = flecs_components_get(
                    world,
                    *ids.offset(i as isize),
                );
                if !cr.is_null() {
                    if !((*cr).flags & EcsIdOnInstantiateDontInherit as ecs_flags32_t
                        != 0)
                    {
                        if !flecs_component_get_table(cr, src_table).is_null() {
                            break;
                        }
                    }
                }
                i += 1;
            }
            if !(i != (*op_ctx).cur_id_index) {
                break;
            }
        } else {
            if !(oper as ::core::ffi::c_uint
                == EcsAndFrom as ::core::ffi::c_int as ::core::ffi::c_uint
                || oper as ::core::ffi::c_uint
                    == EcsNotFrom as ::core::ffi::c_int as ::core::ffi::c_uint
                || src_written as ::core::ffi::c_int != 0)
            {
                continue;
            }
            i = id_index;
            while i < (*type_0).count {
                let mut cr_0: *mut ecs_component_record_t = flecs_components_get(
                    world,
                    *ids.offset(i as isize),
                );
                if cr_0.is_null() {
                    if oper as ::core::ffi::c_uint
                        == EcsAndFrom as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        return false_0 != 0;
                    }
                } else if !((*cr_0).flags
                    & EcsIdOnInstantiateDontInherit as ecs_flags32_t != 0)
                {
                    if flecs_component_get_table(cr_0, src_table).is_null() {
                        if oper as ::core::ffi::c_uint
                            == EcsAndFrom as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            break;
                        }
                    } else {
                        if oper as ::core::ffi::c_uint
                            == EcsNotFrom as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            break;
                        }
                        if oper as ::core::ffi::c_uint
                            == EcsOrFrom as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            break 's_135;
                        }
                    }
                }
                i += 1;
            }
            if !(i == (*type_0).count) {
                continue;
            }
            if oper as ::core::ffi::c_uint
                == EcsAndFrom as ::core::ffi::c_int as ::core::ffi::c_uint
                || oper as ::core::ffi::c_uint
                    == EcsNotFrom as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                break;
            }
        }
    }
    *(*(*ctx).it).ids.offset((*op).field_index as isize) = type_id as ecs_id_t;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_and_from(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    return flecs_query_x_from(op, redo, ctx, EcsAndFrom);
}
unsafe extern "C" fn flecs_query_not_from(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    return flecs_query_x_from(op, redo, ctx, EcsNotFrom);
}
unsafe extern "C" fn flecs_query_or_from(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    return flecs_query_x_from(op, redo, ctx, EcsOrFrom);
}
unsafe extern "C" fn flecs_query_ids_check(
    mut cur: *mut ecs_component_record_t,
) -> bool {
    if ecs_vec_count(&raw mut (*cur).cache.records) == 0 {
        if (*cur).flags & EcsIdOrderedChildren as ecs_flags32_t == 0 {
            return false_0 != 0;
        }
        if (*cur).pair.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cur->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                764 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(*cur).pair.is_null() {} else {
                __assert_fail(
                    b"cur->pair != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    764 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_ids_check(ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if ecs_vec_count(&raw mut (*(*cur).pair).ordered_children) == 0 {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_ids_in_use(
    mut cur: *mut ecs_component_record_t,
) -> bool {
    let mut it: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
        elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        remaining: 0,
        cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        flags: 0,
    };
    flecs_table_cache_iter(
        &raw mut (*cur).cache,
        &raw mut it,
        EcsTableNotEmpty as ecs_flags32_t,
    );
    if !flecs_table_cache_next(&raw mut it).is_null() {
        return true_0 != 0;
    }
    if !(*cur).sparse.is_null()
        && flecs_sparse_count((*cur).sparse as *const ecs_sparse_t) != 0
    {
        return true_0 != 0;
    }
    if (*cur).flags & EcsIdOrderedChildren as ecs_flags32_t != 0 {
        if (*cur).pair.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cur->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                788 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(*cur).pair.is_null() {} else {
                __assert_fail(
                    b"cur->pair != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    788 as ::core::ffi::c_uint,
                    b"_Bool flecs_query_ids_in_use(ecs_component_record_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if ecs_vec_count(&raw mut (*(*cur).pair).ordered_children) != 0 {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_ids(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    if redo {
        return false_0 != 0;
    }
    let mut cur: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
    cur = flecs_components_get((*ctx).world, id);
    if cur.is_null() {
        return false_0 != 0;
    }
    if !flecs_query_ids_check(cur) {
        return false_0 != 0;
    }
    flecs_query_set_vars(op, (*cur).id, ctx);
    if (*op).field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
        let mut it: *mut ecs_iter_t = (*ctx).it;
        *(*it).ids.offset((*op).field_index as isize) = id;
        *(*it).sources.offset((*op).field_index as isize) = EcsWildcard;
        flecs_query_it_set_tr(
            it,
            (*op).field_index as int32_t,
            ::core::ptr::null::<ecs_table_record_t>(),
        );
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_idsright(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_ids_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .ids;
    let mut cur: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    let mut it: *mut ecs_iter_t = (*ctx).it;
    if !redo {
        let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
        (*op_ctx).cur = flecs_components_get((*ctx).world, id);
        cur = (*op_ctx).cur;
        if !ecs_id_is_wildcard(id) {
            (*op_ctx).cur = ::core::ptr::null_mut::<ecs_component_record_t>();
            if cur.is_null() {
                return false_0 != 0;
            }
            flecs_query_set_vars(op, id, ctx);
            *(*it).ids.offset((*op).field_index as isize) = id;
            *(*it).sources.offset((*op).field_index as isize) = EcsWildcard;
            *((*it).columns as uintptr_t as *mut int16_t)
                .offset((*op).field_index as isize) = -(1 as ::core::ffi::c_int)
                as int16_t;
            (*it).set_fields
                |= ((1 as ::core::ffi::c_uint)
                    << (*op).field_index as ::core::ffi::c_int) as ecs_flags32_t;
            return flecs_query_ids_check(cur);
        }
        if cur.is_null() {
            return false_0 != 0;
        }
    } else if (*op_ctx).cur.is_null() {
        return false_0 != 0
    }
    loop {
        loop {
            (*op_ctx).cur = flecs_component_first_next((*op_ctx).cur);
            cur = (*op_ctx).cur;
            if !(!cur.is_null() && !flecs_query_ids_in_use(cur)) {
                break;
            }
        }
        if cur.is_null() {
            return false_0 != 0;
        }
        if !((*cur).id
            == ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as ::core::ffi::c_int as uint32_t as ecs_id_t))
        {
            break;
        }
    }
    flecs_query_set_vars(op, (*cur).id, ctx);
    if (*op).field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
        let mut id_0: ecs_id_t = flecs_query_op_get_id_w_written(
            op,
            (*op).written as uint64_t,
            ctx,
        );
        *(*it).ids.offset((*op).field_index as isize) = id_0;
        *(*it).sources.offset((*op).field_index as isize) = EcsWildcard;
        *((*it).columns as uintptr_t as *mut int16_t)
            .offset((*op).field_index as isize) = -(1 as ::core::ffi::c_int) as int16_t;
        (*it).set_fields
            |= ((1 as ::core::ffi::c_uint) << (*op).field_index as ::core::ffi::c_int)
                as ecs_flags32_t;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_idsleft(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_ids_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .ids;
    let mut cur: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    if !redo {
        let mut id: ecs_id_t = flecs_query_op_get_id(op, ctx);
        if !ecs_id_is_wildcard(id) {
            (*op_ctx).cur = ::core::ptr::null_mut::<ecs_component_record_t>();
            flecs_query_set_vars(op, id, ctx);
            return true_0 != 0;
        }
        (*op_ctx).cur = flecs_components_get((*ctx).world, id);
        cur = (*op_ctx).cur;
        if cur.is_null() {
            return false_0 != 0;
        }
    } else if (*op_ctx).cur.is_null() {
        return false_0 != 0
    }
    loop {
        (*op_ctx).cur = flecs_component_second_next((*op_ctx).cur);
        cur = (*op_ctx).cur;
        if !(!cur.is_null() && !flecs_query_ids_in_use(cur)) {
            break;
        }
    }
    if cur.is_null() {
        return false_0 != 0;
    }
    flecs_query_set_vars(op, (*cur).id, ctx);
    if (*op).field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
        let mut it: *mut ecs_iter_t = (*ctx).it;
        let mut id_0: ecs_id_t = flecs_query_op_get_id_w_written(
            op,
            (*op).written as uint64_t,
            ctx,
        );
        *(*it).ids.offset((*op).field_index as isize) = id_0;
        *(*it).sources.offset((*op).field_index as isize) = EcsWildcard;
        *((*it).columns as uintptr_t as *mut int16_t)
            .offset((*op).field_index as isize) = -(1 as ::core::ffi::c_int) as int16_t;
        (*it).set_fields
            |= ((1 as ::core::ffi::c_uint) << (*op).field_index as ::core::ffi::c_int)
                as ecs_flags32_t;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_idsall_match(
    mut cur: *mut ecs_component_record_t,
    mut want_pair: bool,
    mut collapse_first: bool,
    mut collapse_second: bool,
) -> bool {
    let mut id: ecs_id_t = (*cur).id;
    if !flecs_query_ids_in_use(cur) {
        return false_0 != 0;
    }
    if (id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong) as ::core::ffi::c_int
        != want_pair as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if !want_pair {
        return !ecs_id_is_wildcard(id);
    }
    if id
        == ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(0 as ::core::ffi::c_int as uint32_t as ecs_id_t)
    {
        return false_0 != 0;
    }
    let mut first_wildcard: bool = ((id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard;
    let mut second_wildcard: bool = id as uint32_t as ecs_entity_t == EcsWildcard;
    if collapse_first as ::core::ffi::c_int != first_wildcard as ::core::ffi::c_int {
        return false_0 != 0;
    }
    if collapse_second as ::core::ffi::c_int != second_wildcard as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_idsall(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_ids_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .ids;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut cur: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    let mut want_pair: bool = flecs_query_op_get_id(op, ctx) as ::core::ffi::c_ulonglong
        & ECS_ID_FLAGS_MASK == ECS_PAIR as ::core::ffi::c_ulonglong
        || flecs_query_op_get_id(op, ctx) as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong;
    let mut collapse_first: bool = false_0 != 0;
    let mut collapse_second: bool = false_0 != 0;
    if want_pair {
        let mut term: *const ecs_term_t = (*(*ctx).query)
            .pub_0
            .terms
            .offset((*op).term_index as isize) as *mut ecs_term_t;
        collapse_first = (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsAny as ::core::ffi::c_ulonglong;
        collapse_second = (*term).second.id as ::core::ffi::c_ulonglong
            & !EcsTermRefFlags == EcsAny as ::core::ffi::c_ulonglong;
    }
    if !redo {
        (*op_ctx).components_it = ecs_components_iter_t {
            lo: 0 as int32_t,
            hi: false,
            map_it: ecs_map_iter_t {
                map: ::core::ptr::null::<ecs_map_t>(),
                bucket: ::core::ptr::null_mut::<ecs_bucket_t>(),
                entry: ::core::ptr::null_mut::<ecs_bucket_entry_t>(),
                res: ::core::ptr::null_mut::<ecs_map_data_t>(),
                change_count: 0,
            },
        };
    }
    loop {
        cur = flecs_components_next((*ctx).world, &raw mut (*op_ctx).components_it);
        if cur.is_null() {
            return false_0 != 0;
        }
        if flecs_query_idsall_match(cur, want_pair, collapse_first, collapse_second) {
            break;
        }
    }
    flecs_query_set_vars(op, (*cur).id, ctx);
    if (*op).field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
        *(*it).ids.offset((*op).field_index as isize) = (*cur).id;
        *(*it).sources.offset((*op).field_index as isize) = EcsWildcard;
        *((*it).columns as uintptr_t as *mut int16_t)
            .offset((*op).field_index as isize) = -(1 as ::core::ffi::c_int) as int16_t;
        (*it).set_fields
            |= ((1 as ::core::ffi::c_uint) << (*op).field_index as ::core::ffi::c_int)
                as ecs_flags32_t;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_each(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_each_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .each;
    let mut row: int32_t = 0;
    let mut range: ecs_table_range_t = flecs_query_var_get_range(
        (*op).first.var as int32_t,
        ctx,
    );
    let mut table: *mut ecs_table_t = range.table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1038 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1038 as ::core::ffi::c_uint,
                b"_Bool flecs_query_each(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !redo {
        if ecs_table_count(table) == 0 {
            return false_0 != 0;
        }
        (*op_ctx).row = range.offset;
        row = (*op_ctx).row;
    } else {
        let mut end: int32_t = range.count;
        if end != 0 {
            end += range.offset;
        } else {
            end = ecs_table_count(table);
        }
        (*op_ctx).row += 1;
        row = (*op_ctx).row;
        if (*op_ctx).row >= end {
            return false_0 != 0;
        }
    }
    if !(row < ecs_table_count(table)) {
        ecs_assert_log_(
            7 as int32_t,
            b"row < ecs_table_count(table)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1060 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if row < ecs_table_count(table) {} else {
            __assert_fail(
                b"row < ecs_table_count(table)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1060 as ::core::ffi::c_uint,
                b"_Bool flecs_query_each(const ecs_query_op_t *, _Bool, const ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entities: *const ecs_entity_t = ecs_table_entities(table);
    flecs_query_var_set_entity(op, (*op).src.var, *entities.offset(row as isize), ctx);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_reset(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *const ecs_query_run_ctx_t,
) -> bool {
    if !redo {
        return true_0 != 0
    } else {
        flecs_query_var_reset((*op).src.var, ctx);
        return false_0 != 0;
    };
}
unsafe extern "C" fn flecs_query_lookup(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    if redo {
        return false_0 != 0;
    }
    let mut query: *const ecs_query_impl_t = (*ctx).query;
    let mut first: ecs_entity_t = flecs_query_var_get_entity((*op).first.var, ctx);
    let mut var: *mut ecs_query_var_t = (*query).vars.offset((*op).src.var as isize)
        as *mut ecs_query_var_t;
    let mut result: ecs_entity_t = ecs_lookup_path_w_sep(
        (*ctx).world,
        first,
        (*var).lookup,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        false_0 != 0,
    );
    if result == 0 {
        flecs_query_var_set_entity(op, (*op).src.var, EcsWildcard, ctx);
        return false_0 != 0;
    }
    flecs_query_var_set_entity(op, (*op).src.var, result, ctx);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_setvars(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut query: *const ecs_query_impl_t = (*ctx).query;
    let mut q: *const ecs_query_t = &raw const (*query).pub_0;
    let mut src_vars: *mut ecs_var_id_t = (*query).src_vars;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    if redo {
        return false_0 != 0;
    }
    let mut i: int32_t = 0;
    let mut up_fields: ecs_flags32_t = (*it).up_fields;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*q).field_count as int32_t {
        let mut var_id: ecs_var_id_t = *src_vars.offset(i as isize);
        if !(var_id == 0) {
            if !(up_fields & (1 as ecs_flags32_t) << i != 0) {
                *(*it).sources.offset(i as isize) = flecs_query_var_get_entity(
                    var_id,
                    ctx,
                );
                *((*it).columns as uintptr_t as *mut int16_t).offset(i as isize) = -(1
                    as ::core::ffi::c_int) as int16_t;
            }
        }
        i += 1;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_setthis(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_setthis_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .setthis;
    let mut vars: *mut ecs_var_t = (*ctx).vars;
    let mut this_var: *mut ecs_var_t = vars.offset((*op).first.var as isize)
        as *mut ecs_var_t;
    if !redo {
        (*op_ctx).range = (*vars.offset(0 as ::core::ffi::c_int as isize)).range;
        (*vars.offset(0 as ::core::ffi::c_int as isize)).range = flecs_range_from_entity(
            (*ctx).world,
            (*this_var).entity,
        );
        (*vars.offset(0 as ::core::ffi::c_int as isize)).entity = (*this_var).entity;
        return true_0 != 0;
    } else {
        (*vars.offset(0 as ::core::ffi::c_int as isize)).range = (*op_ctx).range;
        (*vars.offset(0 as ::core::ffi::c_int as isize)).entity = 0 as ecs_entity_t;
        return false_0 != 0;
    };
}
unsafe extern "C" fn flecs_query_setfixed(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut query: *const ecs_query_impl_t = (*ctx).query;
    let mut q: *const ecs_query_t = &raw const (*query).pub_0;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    if redo {
        return false_0 != 0;
    }
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*q).term_count as int32_t {
        let mut term: *const ecs_term_t = (*q).terms.offset(i as isize)
            as *mut ecs_term_t;
        let mut src: *const ecs_term_ref_t = &raw const (*term).src;
        if (*src).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
            *(*it).sources.offset((*term).field_index as isize) = ((*src).id
                as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_entity_t;
            *((*it).columns as uintptr_t as *mut int16_t)
                .offset((*term).field_index as isize) = -(1 as ::core::ffi::c_int)
                as int16_t;
        }
        i += 1;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_setids(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut query: *const ecs_query_impl_t = (*ctx).query;
    let mut q: *const ecs_query_t = &raw const (*query).pub_0;
    let mut it: *mut ecs_iter_t = (*ctx).it;
    if redo {
        return false_0 != 0;
    }
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*q).term_count as int32_t {
        let mut term: *const ecs_term_t = (*q).terms.offset(i as isize)
            as *mut ecs_term_t;
        *(*it).ids.offset((*term).field_index as isize) = (*term).id;
        i += 1;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_setid(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    if redo {
        return false_0 != 0;
    }
    if !((*op).field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)) {
        ecs_assert_log_(
            7 as int32_t,
            b"op->field_index != -1\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1225 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*op).field_index as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)
        {} else {
            __assert_fail(
                b"op->field_index != -1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1225 as ::core::ffi::c_uint,
                b"_Bool flecs_query_setid(const ecs_query_op_t *, _Bool, ecs_query_run_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *(*(*ctx).it).ids.offset((*op).field_index as isize) = (*op).first.entity
        as ecs_id_t;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_contain(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    if redo {
        return false_0 != 0;
    }
    let mut src_id: ecs_var_id_t = (*op).src.var;
    let mut first_id: ecs_var_id_t = (*op).first.var;
    let mut table: *mut ecs_table_t = flecs_query_var_get_table(src_id as int32_t, ctx);
    let mut e: ecs_entity_t = flecs_query_var_get_entity(first_id, ctx);
    return table == ecs_get_table((*ctx).world, e);
}
unsafe extern "C" fn flecs_query_pair_eq(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    if redo {
        return false_0 != 0;
    }
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut id: ecs_id_t = *(*it).ids.offset((*op).field_index as isize);
    return ((id as ::core::ffi::c_ulonglong
        & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
        >> 32 as ::core::ffi::c_int) as uint32_t == id as uint32_t;
}
unsafe extern "C" fn flecs_query_reset_after_block(
    mut start_op: *const ecs_query_op_t,
    mut ctx: *mut ecs_query_run_ctx_t,
    mut op_ctx: *mut ecs_query_ctrl_ctx_t,
    mut result: bool,
) {
    let mut it: *mut ecs_iter_t = ::core::ptr::null_mut::<ecs_iter_t>();
    let mut written: *mut uint64_t = ::core::ptr::null_mut::<uint64_t>();
    let mut written_cur: uint64_t = 0;
    let mut flags_1st: ecs_flags16_t = 0;
    let mut flags_2nd: ecs_flags16_t = 0;
    let mut id: ecs_id_t = 0;
    let mut op_index: ecs_query_lbl_t = (*start_op).next;
    let mut op: *const ecs_query_op_t = (*(*ctx).qit).ops.offset(op_index as isize)
        as *const ecs_query_op_t;
    let mut field: int32_t = (*op).field_index as int32_t;
    if !(field == -(1 as int32_t)) {
        it = (*ctx).it;
        if result {
            (*it).set_fields |= ((1 as ::core::ffi::c_uint) << field) as ecs_flags32_t;
            return;
        }
        *(*ctx).written.offset(op_index as isize) = *(*ctx)
            .written
            .offset((*ctx).op_index as isize);
        (*ctx).op_index = op_index;
        (*it).set_fields &= !((1 as ::core::ffi::c_uint) << field) as ecs_flags32_t;
        written = (*ctx).written;
        written_cur = *written
            .offset(
                ((*op).prev as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize,
            );
        flags_1st = flecs_query_ref_flags(
            (*op).flags as ecs_flags16_t,
            EcsQueryFirst as ecs_flags16_t,
        );
        flags_2nd = flecs_query_ref_flags(
            (*op).flags as ecs_flags16_t,
            EcsQuerySecond as ecs_flags16_t,
        );
        id = flecs_query_op_get_id(op, ctx);
        if id != 0 {
            *(*it).ids.offset(field as isize) = id;
        }
        flecs_query_it_set_tr(it, field, ::core::ptr::null::<ecs_table_record_t>());
        if flags_1st as ::core::ffi::c_int & EcsQueryIsVar != 0 {
            if !flecs_ref_is_written(
                op,
                &raw const (*op).first,
                EcsQueryFirst as ecs_flags16_t,
                written_cur,
            ) {
                flecs_query_var_reset((*op).first.var, ctx);
            }
        }
        if flags_2nd as ::core::ffi::c_int & EcsQueryIsVar != 0 {
            if !flecs_ref_is_written(
                op,
                &raw const (*op).second,
                EcsQuerySecond as ecs_flags16_t,
                written_cur,
            ) {
                flecs_query_var_reset((*op).second.var, ctx);
            }
        }
        if (*op).flags as ::core::ffi::c_int & EcsQueryIsEntity << EcsQuerySrc != 0 {
            *(*it).sources.offset(field as isize) = (*op).src.entity;
            *((*it).columns as uintptr_t as *mut int16_t).offset(field as isize) = -(1
                as ::core::ffi::c_int) as int16_t;
        }
    }
    (*op_ctx).op_index = op_index;
}
unsafe extern "C" fn flecs_query_run_block(
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
    mut op_ctx: *mut ecs_query_ctrl_ctx_t,
) -> bool {
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut qit: *mut ecs_query_iter_t = &raw mut (*it).priv_.iter.query;
    if !redo {
        (*op_ctx).op_index = flecs_itolbl(
            ((*ctx).op_index as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as int64_t,
        );
    } else if (*(*(*ctx).qit).ops.offset((*op_ctx).op_index as isize)).kind
        as ::core::ffi::c_int == EcsQueryEnd as ::core::ffi::c_int
    {
        return false_0 != 0
    }
    *(*ctx)
        .written
        .offset(
            ((*ctx).op_index as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize,
        ) = *(*ctx).written.offset((*ctx).op_index as isize);
    let mut op: *const ecs_query_op_t = (*(*ctx).qit)
        .ops
        .offset((*ctx).op_index as isize) as *const ecs_query_op_t;
    let mut result: bool = flecs_query_run_until(
        redo,
        ctx,
        (*qit).ops as *const ecs_query_op_t,
        (*ctx).op_index,
        (*op_ctx).op_index,
        (*op).next as int32_t,
    );
    (*op_ctx).op_index = flecs_itolbl(
        ((*ctx).op_index as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as int64_t,
    );
    return result;
}
unsafe extern "C" fn flecs_query_last_op_for_or_cond(
    mut ops: *const ecs_query_op_t,
    mut cur: ecs_query_lbl_t,
    mut last: ecs_query_lbl_t,
) -> ecs_query_lbl_t {
    let mut cur_op: *const ecs_query_op_t = ::core::ptr::null::<ecs_query_op_t>();
    let mut last_op: *const ecs_query_op_t = ops.offset(last as isize)
        as *const ecs_query_op_t;
    loop {
        cur_op = ops.offset(cur as isize) as *const ecs_query_op_t;
        cur += 1;
        if !((*cur_op).next as ::core::ffi::c_int != last as ::core::ffi::c_int
            && cur_op != last_op)
        {
            break;
        }
    }
    return cur;
}
unsafe extern "C" fn flecs_query_run_until_for_select_or(
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
    mut ops: *const ecs_query_op_t,
    mut first: ecs_query_lbl_t,
    mut cur: ecs_query_lbl_t,
    mut last: int32_t,
) -> bool {
    let mut last_for_cur: ecs_query_lbl_t = flecs_query_last_op_for_or_cond(
        ops,
        cur,
        flecs_itolbl(last as int64_t),
    );
    if redo {
        cur = flecs_itolbl(
            (last_for_cur as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as int64_t,
        );
    }
    flecs_query_run_until(redo, ctx, ops, first, cur, last_for_cur as int32_t);
    return (*ctx).op_index as int32_t == last;
}
unsafe extern "C" fn flecs_query_select_or(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut qit: *mut ecs_query_iter_t = &raw mut (*it).priv_.iter.query;
    let mut op_ctx: *mut ecs_query_ctrl_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .ctrl;
    let mut first: ecs_query_lbl_t = flecs_itolbl(
        ((*ctx).op_index as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as int64_t,
    );
    if !redo {
        (*op_ctx).op_index = first;
    }
    let mut ops: *const ecs_query_op_t = (*qit).ops as *const ecs_query_op_t;
    let mut first_op: *const ecs_query_op_t = ops
        .offset((first as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize)
        as *const ecs_query_op_t;
    let mut last: ecs_query_lbl_t = (*first_op).next;
    let mut last_op: *const ecs_query_op_t = ops.offset(last as isize)
        as *const ecs_query_op_t;
    let mut cur_op: *const ecs_query_op_t = ops.offset((*op_ctx).op_index as isize)
        as *const ecs_query_op_t;
    let mut result: bool = false_0 != 0;
    loop {
        let mut cur: ecs_query_lbl_t = (*op_ctx).op_index;
        (*ctx).op_index = cur;
        *(*ctx).written.offset(cur as isize) = *(*ctx)
            .written
            .offset((first as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize)
            | (*op).written as uint64_t;
        result = flecs_query_run_until_for_select_or(
            redo,
            ctx,
            ops,
            flecs_itolbl(
                (first as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as int64_t,
            ),
            cur,
            last as int32_t,
        );
        if result {
            if first as ::core::ffi::c_int == cur as ::core::ffi::c_int {
                break;
            }
            let mut prev: ecs_query_lbl_t = first;
            let mut dup_found: bool = false_0 != 0;
            let mut prev_op: *const ecs_query_op_t = ops
                .offset((cur as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize)
                as *const ecs_query_op_t;
            let mut old_table_var: ecs_var_t = ecs_var_t {
                range: ecs_table_range_t {
                    table: ::core::ptr::null_mut::<ecs_table_t>(),
                    offset: 0,
                    count: 0,
                },
                entity: 0,
            };
            memset(
                &raw mut old_table_var as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<ecs_var_t>() as ecs_size_t as size_t,
            );
            let mut restore_table_var: bool = false_0 != 0;
            if (*prev_op).flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0
            {
                if (*first_op).src.var as ::core::ffi::c_int
                    != (*prev_op).src.var as ::core::ffi::c_int
                {
                    restore_table_var = true_0 != 0;
                    old_table_var = *(*ctx).vars.offset((*first_op).src.var as isize);
                    *(*ctx).vars.offset((*first_op).src.var as isize) = *(*ctx)
                        .vars
                        .offset((*prev_op).src.var as isize);
                }
            }
            let mut field_index: int16_t = (*op).field_index as int16_t;
            let mut prev_id: ecs_id_t = *(*it).ids.offset(field_index as isize);
            let mut prev_tr: *const ecs_table_record_t = *(*it)
                .trs
                .offset(field_index as isize);
            let mut prev_column: int16_t = *(*it).columns.offset(field_index as isize);
            *(*ctx).written.offset(prev as isize) = *(*ctx)
                .written
                .offset(last as isize);
            let mut op_ctx_ptr: *mut ecs_query_op_ctx_t = (*ctx)
                .op_ctx
                .offset(first as isize) as *mut ecs_query_op_ctx_t;
            let mut tmp_op_ctx: ecs_query_op_ctx_t = *op_ctx_ptr;
            memset(
                op_ctx_ptr as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<ecs_query_op_ctx_t>() as ecs_size_t as size_t,
            );
            flecs_query_run_until(
                false_0 != 0,
                ctx,
                ops,
                flecs_itolbl(
                    (first as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as int64_t,
                ),
                prev,
                cur as int32_t,
            );
            flecs_query_op_ctx_fini(
                (*ctx).it,
                ops.offset(first as isize) as *const ecs_query_op_t,
                op_ctx_ptr,
            );
            memcpy(
                op_ctx_ptr as *mut ::core::ffi::c_void,
                &raw mut tmp_op_ctx as *const ::core::ffi::c_void,
                ::core::mem::size_of::<ecs_query_op_ctx_t>() as ecs_size_t as size_t,
            );
            if (*ctx).op_index as ::core::ffi::c_int == last as ::core::ffi::c_int {
                redo = true_0 != 0;
                dup_found = true_0 != 0;
            }
            if restore_table_var {
                *(*ctx).vars.offset((*first_op).src.var as isize) = old_table_var;
            }
            if !dup_found {
                *(*it).ids.offset(field_index as isize) = prev_id;
                let ref mut fresh1 = *(*it).trs.offset(field_index as isize);
                *fresh1 = prev_tr;
                *((*it).columns as uintptr_t as *mut int16_t)
                    .offset(field_index as isize) = prev_column;
                break;
            }
        } else {
            (*op_ctx).op_index = flecs_query_last_op_for_or_cond(
                ops,
                (*op_ctx).op_index,
                last,
            );
            cur_op = (*qit).ops.offset((*op_ctx).op_index as isize)
                as *const ecs_query_op_t as *const ecs_query_op_t;
            redo = false_0 != 0;
        }
        if !(cur_op != last_op) {
            break;
        }
    }
    return result;
}
unsafe extern "C" fn flecs_query_with_or(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_ctrl_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .ctrl;
    let mut result: bool = flecs_query_run_block(redo, ctx, op_ctx);
    if result {
        (*op_ctx).op_index = (*op).next;
    }
    return result;
}
unsafe extern "C" fn flecs_query_or(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    if (*op).flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0 {
        let mut written: uint64_t = *(*ctx).written.offset((*ctx).op_index as isize);
        if written as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << (*op).src.var as ::core::ffi::c_int == 0
        {
            return flecs_query_select_or(op, redo, ctx);
        }
    }
    return flecs_query_with_or(op, redo, ctx);
}
unsafe extern "C" fn flecs_query_run_block_w_reset(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut op_ctx: *mut ecs_query_ctrl_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .ctrl;
    let mut result: bool = flecs_query_run_block(redo, ctx, op_ctx);
    flecs_query_reset_after_block(op, ctx, op_ctx, result);
    return result;
}
unsafe extern "C" fn flecs_query_not(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    if redo {
        return false_0 != 0;
    }
    return !flecs_query_run_block_w_reset(op, redo, ctx);
}
unsafe extern "C" fn flecs_query_optional(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut result: bool = flecs_query_run_block_w_reset(op, redo, ctx);
    let mut op_ctx: *mut ecs_query_optional_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .optional;
    if !redo {
        (*op_ctx).range = flecs_query_get_range(
            op,
            &raw const (*op).src,
            EcsQuerySrc as ecs_flags16_t,
            ctx,
        );
        return true_0 != 0;
    } else {
        if !result {
            let mut range: ecs_table_range_t = flecs_query_get_range(
                op,
                &raw const (*op).src,
                EcsQuerySrc as ecs_flags16_t,
                ctx,
            );
            if range.offset != (*op_ctx).range.offset {
                result = true_0 != 0;
                (*op_ctx).range = range;
            }
        }
        return result;
    };
}
unsafe extern "C" fn flecs_query_eval_if(
    mut op: *const ecs_query_op_t,
    mut ctx: *mut ecs_query_run_ctx_t,
    mut ref_0: *const ecs_query_ref_t,
    mut ref_kind: ecs_flags16_t,
) -> bool {
    let mut result: bool = true_0 != 0;
    if flecs_query_ref_flags((*op).flags as ecs_flags16_t, ref_kind)
        as ::core::ffi::c_int == EcsQueryIsVar
    {
        result = (*(*ctx).vars.offset((*ref_0).var as isize)).entity != EcsWildcard;
        let mut op_ctx: *mut ecs_query_ctrl_ctx_t = &raw mut (*(flecs_op_ctx_
            as unsafe extern "C" fn(
                *const ecs_query_run_ctx_t,
            ) -> *mut ecs_query_op_ctx_t)(ctx))
            .is
            .ctrl;
        flecs_query_reset_after_block(op, ctx, op_ctx, result);
        return result;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_if_var(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    if !redo {
        if !flecs_query_eval_if(
            op,
            ctx,
            &raw const (*op).src,
            EcsQuerySrc as ecs_flags16_t,
        )
            || !flecs_query_eval_if(
                op,
                ctx,
                &raw const (*op).first,
                EcsQueryFirst as ecs_flags16_t,
            )
            || !flecs_query_eval_if(
                op,
                ctx,
                &raw const (*op).second,
                EcsQuerySecond as ecs_flags16_t,
            )
        {
            return true_0 != 0;
        }
    }
    let mut op_ctx: *mut ecs_query_ctrl_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .ctrl;
    return flecs_query_run_block(redo, ctx, op_ctx);
}
unsafe extern "C" fn flecs_query_if_set(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    let mut it: *mut ecs_iter_t = (*ctx).it;
    let mut field_index: int8_t = flecs_ito_(
        ::core::mem::size_of::<int8_t>() as size_t,
        flecs_signed_int8_t__ != 0,
        ((*op).other as ::core::ffi::c_int) < 0 as ::core::ffi::c_int,
        (*op).other as uint64_t,
        b"illegal conversion from value (op->other) to type int8_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int8_t;
    let mut op_ctx: *mut ecs_query_ctrl_ctx_t = &raw mut (*(flecs_op_ctx_
        as unsafe extern "C" fn(
            *const ecs_query_run_ctx_t,
        ) -> *mut ecs_query_op_ctx_t)(ctx))
        .is
        .ctrl;
    if !redo {
        (*op_ctx).is_set = ecs_field_is_set(it, field_index);
    }
    if !(*op_ctx).is_set {
        return !redo;
    }
    return flecs_query_run_block(redo, ctx, op_ctx);
}
unsafe extern "C" fn flecs_query_end(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    return !redo;
}
unsafe extern "C" fn flecs_query_dispatch(
    mut op: *const ecs_query_op_t,
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
) -> bool {
    match (*op).kind as ::core::ffi::c_int {
        0 => return flecs_query_all(op, redo, ctx),
        1 => return flecs_query_and(op, redo, ctx),
        2 => return flecs_query_and_any(op, redo, ctx),
        3 => return flecs_query_and_wctgt(op, redo, ctx),
        4 => return flecs_query_triv(op, redo, ctx),
        5 => return flecs_query_cache(op, redo, ctx),
        6 => return flecs_query_is_cache(op, redo, ctx),
        7 => return flecs_query_up(op, redo, ctx),
        8 => return flecs_query_self_up(op, redo, ctx),
        9 => return flecs_query_with(op, redo, ctx),
        10 => return flecs_query_with_wctgt(op, redo, ctx),
        11 => return flecs_query_trav(op, redo, ctx),
        12 => return flecs_query_and_from(op, redo, ctx),
        14 => return flecs_query_not_from(op, redo, ctx),
        13 => return flecs_query_or_from(op, redo, ctx),
        15 => return flecs_query_ids(op, redo, ctx),
        16 => return flecs_query_idsright(op, redo, ctx),
        17 => return flecs_query_idsleft(op, redo, ctx),
        18 => return flecs_query_idsall(op, redo, ctx),
        19 => return flecs_query_each(op, redo, ctx),
        20 => return flecs_query_reset(op, redo, ctx),
        21 => return flecs_query_or(op, redo, ctx),
        22 => return flecs_query_optional(op, redo, ctx),
        23 => return flecs_query_if_var(op, redo, ctx),
        24 => return flecs_query_if_set(op, redo, ctx),
        26 => return flecs_query_end(op, redo, ctx),
        25 => return flecs_query_not(op, redo, ctx),
        27 => return flecs_query_pred_eq(op, redo, ctx),
        28 => return flecs_query_pred_neq(op, redo, ctx),
        29 => return flecs_query_pred_eq_name(op, redo, ctx),
        30 => return flecs_query_pred_neq_name(op, redo, ctx),
        31 => return flecs_query_pred_eq_match(op, redo, ctx),
        32 => return flecs_query_pred_neq_match(op, redo, ctx),
        33 => return flecs_query_member_eq(op, redo, ctx),
        34 => return flecs_query_member_neq(op, redo, ctx),
        35 => return flecs_query_toggle(op, redo, ctx),
        36 => return flecs_query_toggle_option(op, redo, ctx),
        37 => return flecs_query_sparse(op, redo, ctx),
        41 => return flecs_query_sparse_with(op, redo, ctx, false_0 != 0),
        38 => return flecs_query_sparse_with(op, redo, ctx, true_0 != 0),
        39 => return flecs_query_sparse_self_up(op, redo, ctx),
        40 => return flecs_query_sparse_up(op, redo, ctx),
        42 => return flecs_query_tree_and(op, redo, ctx),
        43 => return flecs_query_tree_and_wildcard(op, redo, ctx, false_0 != 0),
        45 => return flecs_query_tree_pre(op, redo, ctx),
        46 => return flecs_query_tree_post(op, redo, ctx),
        47 => return flecs_query_tree_up_pre(op, redo, ctx, false_0 != 0),
        48 => return flecs_query_tree_up_pre(op, redo, ctx, true_0 != 0),
        49 => return flecs_query_tree_up_post(op, redo, ctx, false_0 != 0),
        50 => return flecs_query_tree_up_post(op, redo, ctx, true_0 != 0),
        51 => return flecs_query_tree_up_not(op, redo, ctx, false_0 != 0),
        52 => return flecs_query_tree_up_not(op, redo, ctx, true_0 != 0),
        54 => return flecs_query_tree_and_wildcard(op, redo, ctx, true_0 != 0),
        44 => return flecs_query_tree_with(op, redo, ctx),
        53 => return flecs_query_children(op, redo, ctx),
        55 => return flecs_query_lookup(op, redo, ctx),
        56 => return flecs_query_setvars(op, redo, ctx),
        57 => return flecs_query_setthis(op, redo, ctx),
        58 => return flecs_query_setfixed(op, redo, ctx),
        59 => return flecs_query_setids(op, redo, ctx),
        60 => return flecs_query_setid(op, redo, ctx),
        61 => return flecs_query_contain(op, redo, ctx),
        62 => return flecs_query_pair_eq(op, redo, ctx),
        63 => return false_0 != 0,
        64 => return false_0 != 0,
        _ => {}
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_run_until(
    mut redo: bool,
    mut ctx: *mut ecs_query_run_ctx_t,
    mut ops: *const ecs_query_op_t,
    mut first: ecs_query_lbl_t,
    mut cur: ecs_query_lbl_t,
    mut last: int32_t,
) -> bool {
    if !(first as ::core::ffi::c_int >= -(1 as ::core::ffi::c_int)) {
        ecs_assert_log_(
            7 as int32_t,
            b"first >= -1\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1741 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if first as ::core::ffi::c_int >= -(1 as ::core::ffi::c_int) {} else {
            __assert_fail(
                b"first >= -1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1741 as ::core::ffi::c_uint,
                b"_Bool flecs_query_run_until(_Bool, ecs_query_run_ctx_t *, const ecs_query_op_t *, ecs_query_lbl_t, ecs_query_lbl_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(cur as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"cur >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1742 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if cur as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"cur >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1742 as ::core::ffi::c_uint,
                b"_Bool flecs_query_run_until(_Bool, ecs_query_run_ctx_t *, const ecs_query_op_t *, ecs_query_lbl_t, ecs_query_lbl_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(cur as ::core::ffi::c_int > first as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"cur > first\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1743 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if cur as ::core::ffi::c_int > first as ::core::ffi::c_int {} else {
            __assert_fail(
                b"cur > first\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1743 as ::core::ffi::c_uint,
                b"_Bool flecs_query_run_until(_Bool, ecs_query_run_ctx_t *, const ecs_query_op_t *, ecs_query_lbl_t, ecs_query_lbl_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*ctx).op_index = cur;
    let mut op: *const ecs_query_op_t = ops.offset((*ctx).op_index as isize)
        as *const ecs_query_op_t;
    let mut last_op: *const ecs_query_op_t = ops.offset(last as isize)
        as *const ecs_query_op_t;
    if !(last > first as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"last > first\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1748 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if last > first as int32_t {} else {
            __assert_fail(
                b"last > first\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/engine/eval.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1748 as ::core::ffi::c_uint,
                b"_Bool flecs_query_run_until(_Bool, ecs_query_run_ctx_t *, const ecs_query_op_t *, ecs_query_lbl_t, ecs_query_lbl_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    loop {
        let ref mut fresh0 = (*(*(*ctx).qit).profile.offset((*ctx).op_index as isize))
            .count[redo as usize];
        *fresh0 += 1;
        let mut result: bool = flecs_query_dispatch(op, redo, ctx);
        cur = *(&raw const (*op).prev).offset(result as isize);
        redo = (cur as ::core::ffi::c_int) < (*ctx).op_index as ::core::ffi::c_int;
        if !redo {
            *(*ctx).written.offset(cur as isize)
                |= *(*ctx).written.offset((*ctx).op_index as isize)
                    | (*op).written as uint64_t;
        }
        (*ctx).op_index = cur;
        op = ops.offset((*ctx).op_index as isize) as *const ecs_query_op_t;
        if cur as ::core::ffi::c_int <= first as ::core::ffi::c_int {
            return false_0 != 0;
        }
        if !(op < last_op) {
            break;
        }
    }
    return true_0 != 0;
}

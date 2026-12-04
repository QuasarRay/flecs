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
    fn ecs_vec_init_w_dbg_info(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
        type_name: *const ::core::ffi::c_char,
    );
    fn ecs_vec_fini(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    );
    fn ecs_vec_clear(vec: *mut ecs_vec_t);
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_grow(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_init(
        result: *mut ecs_sparse_t,
        allocator: *mut ecs_allocator_t,
        page_allocator: *mut ecs_block_allocator_t,
        size: ecs_size_t,
    );
    fn flecs_sparse_fini(sparse: *mut ecs_sparse_t);
    fn flecs_sparse_clear(sparse: *mut ecs_sparse_t);
    fn flecs_sparse_get(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_ensure_fast(
        sparse: *mut ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_init(stack: *mut ecs_stack_t);
    fn flecs_stack_fini(stack: *mut ecs_stack_t);
    fn flecs_stack_alloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_free(ptr: *mut ::core::ffi::c_void, size: ecs_size_t);
    fn flecs_stack_reset(stack: *mut ecs_stack_t);
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_type_info_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_type_info_dtor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_type_info_copy(
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_move(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_copy_ctor(
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_move_ctor(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_check_exclusive_world_access_write(world: *const ecs_world_t);
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_components_ensure(
        world: *mut ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_flags(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> ecs_flags32_t;
    fn flecs_component_get_table(
        cr: *const ecs_component_record_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_record_t;
    static ECS_PAIR: ecs_id_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsRemove: ecs_entity_t;
    static EcsDelete: ecs_entity_t;
    static EcsPanic: ecs_entity_t;
    fn ecs_new(world: *mut ecs_world_t) -> ecs_entity_t;
    fn ecs_clone(
        world: *mut ecs_world_t,
        dst: ecs_entity_t,
        src: ecs_entity_t,
        copy_value: bool,
    ) -> ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_clear(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_enable_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        enable: bool,
    );
    fn ecs_ref_get_id(
        world: *const ecs_world_t,
        ref_0: *mut ecs_ref_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_emplace_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
        is_new: *mut bool,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_make_alive(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_get_parent(world: *const ecs_world_t, entity: ecs_entity_t) -> ecs_entity_t;
    fn ecs_set_name(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn ecs_id_match(component: ecs_id_t, pattern: ecs_id_t) -> bool;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_emit(world: *mut ecs_world_t, desc: *mut ecs_event_desc_t);
    fn ecs_table_lock(world: *mut ecs_world_t, table: *mut ecs_table_t);
    fn ecs_table_unlock(world: *mut ecs_world_t, table: *mut ecs_table_t);
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_entity_index_ensure(
        index: *mut ecs_entity_index_t,
        entity: uint64_t,
    ) -> *mut ecs_record_t;
    fn flecs_entity_index_is_alive(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> bool;
    fn flecs_entity_index_is_valid(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> bool;
    fn flecs_table_traverse_remove(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        id_ptr: *mut ecs_id_t,
        diff: *mut ecs_table_diff_t,
    ) -> *mut ecs_table_t;
    fn flecs_table_diff_builder_init(
        world: *mut ecs_world_t,
        builder: *mut ecs_table_diff_builder_t,
    );
    fn flecs_table_diff_builder_fini(
        world: *mut ecs_world_t,
        builder: *mut ecs_table_diff_builder_t,
    );
    fn flecs_table_diff_builder_clear(builder: *mut ecs_table_diff_builder_t);
    fn flecs_table_diff_build_append_table(
        world: *mut ecs_world_t,
        dst: *mut ecs_table_diff_builder_t,
        src: *mut ecs_table_diff_t,
    );
    fn flecs_table_diff_build_noalloc(
        builder: *mut ecs_table_diff_builder_t,
        diff: *mut ecs_table_diff_t,
    );
    fn flecs_find_table_add(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        id: ecs_id_t,
        diff: *mut ecs_table_diff_builder_t,
    ) -> *mut ecs_table_t;
    fn flecs_table_get_override(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        id: ecs_id_t,
        cr: *const ecs_component_record_t,
        storage: *mut ecs_ref_t,
    ) -> *const ecs_ref_t;
    fn flecs_invoke_replace_hook(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
        old_ptr: *const ::core::ffi::c_void,
        new_ptr: *const ::core::ffi::c_void,
        ti: *const ecs_type_info_t,
    );
    fn flecs_sparse_on_add(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        added: *const ecs_type_t,
        emplace_id: ecs_id_t,
    ) -> bool;
    fn flecs_actions_move_add(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        other_table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        diff: *const ecs_table_diff_t,
        flags: ecs_flags32_t,
        sparse: bool,
        emplace_id: ecs_id_t,
    );
    fn flecs_get_mut(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        id: ecs_entity_t,
        r: *mut ecs_record_t,
        size: ecs_size_t,
    ) -> flecs_component_ptr_t;
    fn flecs_add_to_root_table(world: *mut ecs_world_t, e: ecs_entity_t);
    fn flecs_get_base_component(
        world: *const ecs_world_t,
        table: *mut ecs_table_t,
        id: ecs_id_t,
        table_index: *mut ecs_component_record_t,
        recur_depth: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_commit(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        record: *mut ecs_record_t,
        dst_table: *mut ecs_table_t,
        diff: *mut ecs_table_diff_t,
        emplace_id: ecs_id_t,
        evt_flags: ecs_flags32_t,
    );
    fn flecs_modified_id_if(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
        invoke_hook: bool,
    );
    fn flecs_set_id_move(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
        size: size_t,
        ptr: *mut ::core::ffi::c_void,
        cmd_kind: ecs_cmd_kind_t,
    );
    fn flecs_add_id_now(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    );
    fn flecs_remove_id_now(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    );
    fn flecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, id: ecs_id_t);
    fn flecs_on_delete(
        world: *mut ecs_world_t,
        id: ecs_id_t,
        action: ecs_entity_t,
        delete_id: bool,
        force_delete: bool,
    );
    fn flecs_stage_from_readonly_world(world: *const ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_throw_invalid_delete(world: *mut ecs_world_t, id: ecs_id_t);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_diff_builder_t {
    pub added: ecs_vec_t,
    pub removed: ecs_vec_t,
    pub added_flags: ecs_flags32_t,
    pub removed_flags: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_1_t {
    pub value: *mut ::core::ffi::c_void,
    pub size: ecs_size_t,
    pub clone_value: bool,
    pub force_delete: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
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
pub struct ecs_cmd_t {
    pub kind: ecs_cmd_kind_t,
    pub next_for_entity: int32_t,
    pub id: ecs_id_t,
    pub entry: *mut ecs_cmd_entry_t,
    pub entity: ecs_entity_t,
    pub is: C2RustUnnamed_6,
    pub system: ecs_entity_t,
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
pub struct ecs_event_desc_t {
    pub event: ecs_entity_t,
    pub ids: *const ecs_type_t,
    pub table: *mut ecs_table_t,
    pub other_table: *mut ecs_table_t,
    pub offset: int32_t,
    pub count: int32_t,
    pub entity: ecs_entity_t,
    pub param: *mut ::core::ffi::c_void,
    pub const_param: *const ::core::ffi::c_void,
    pub set_ptr: *mut ::core::ffi::c_void,
    pub observable: *mut ::core::ffi::c_void,
    pub flags: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_component_ptr_t {
    pub ti: *const ecs_type_info_t,
    pub ptr: *mut ::core::ffi::c_void,
}
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const EcsWorldMultiThreaded: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_int;
pub const EcsIdOnDeleteRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIdOnDeleteDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIdOnDeletePanic: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsIdOnDeleteMask: ::core::ffi::c_uint = EcsIdOnDeletePanic
    | EcsIdOnDeleteRemove | EcsIdOnDeleteDelete;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsTableHasIsA: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const EcsTableHasOnAdd: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 16 as ::core::ffi::c_uint;
pub const EcsTableHasOnRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_uint;
pub const EcsTableHasSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_uint;
pub const EcsTableHasOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_uint;
pub const EcsTableHasUpNotify: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_uint;
pub const EcsTableRemoveEdgeFlags: ::core::ffi::c_uint = EcsTableHasOnRemove
    | EcsTableHasSparse | EcsTableHasOrderedChildren | EcsTableHasUpNotify;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_COMPONENT_MASK: ::core::ffi::c_ulonglong = !ECS_ID_FLAGS_MASK;
#[inline]
unsafe extern "C" fn flecs_commands_begin(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
) -> bool {
    if (*(*stage).cmd).next.is_null() {
        flecs_commands_grow(stage);
    }
    (*stage).cmd = (*(*stage).cmd).next as *mut ecs_commands_t;
    return true_0 != 0;
}
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
pub const FLECS_CMD_REMOVED_MANY: ecs_id_t = -(1 as ::core::ffi::c_int) as ecs_id_t;
unsafe extern "C" fn flecs_find_table_remove(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
    mut diff: *mut ecs_table_diff_builder_t,
) -> *mut ecs_table_t {
    let mut temp_diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    table = flecs_table_traverse_remove(world, table, &raw mut id, &raw mut temp_diff);
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            18 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                18 as ::core::ffi::c_uint,
                b"ecs_table_t *flecs_find_table_remove(ecs_world_t *, ecs_table_t *, ecs_id_t, ecs_table_diff_builder_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_table_diff_build_append_table(world, diff, &raw mut temp_diff);
    return table;
}
unsafe extern "C" fn flecs_cmd_new(mut stage: *mut ecs_stage_t) -> *mut ecs_cmd_t {
    let mut cmd: *mut ecs_cmd_t = ecs_vec_append(
        &raw mut (*stage).allocator,
        &raw mut (*(*stage).cmd).queue,
        ::core::mem::size_of::<ecs_cmd_t>() as ecs_size_t,
    ) as *mut ecs_cmd_t;
    (*cmd).is._1.value = NULL;
    (*cmd).id = 0 as ecs_id_t;
    (*cmd).next_for_entity = 0 as ::core::ffi::c_int as int32_t;
    (*cmd).entry = ::core::ptr::null_mut::<ecs_cmd_entry_t>();
    (*cmd).system = (*stage).system;
    return cmd;
}
unsafe extern "C" fn flecs_cmd_new_batched(
    mut stage: *mut ecs_stage_t,
    mut e: ecs_entity_t,
    mut entry_out: *mut *mut ecs_cmd_entry_t,
) -> *mut ecs_cmd_t {
    let mut commands: *mut ecs_commands_t = (*stage).cmd;
    let mut cmds: *mut ecs_vec_t = &raw mut (*commands).queue;
    let mut cur: int32_t = ecs_vec_count(cmds);
    if cur == 0 {
        (*commands).entity = e;
        (*commands).entry.first = -(1 as ::core::ffi::c_int) as int32_t;
        (*commands).second_entity = 0 as ecs_entity_t;
        (*commands).last_entity = 0 as ecs_entity_t;
    }
    let mut entry: *mut ecs_cmd_entry_t = ::core::ptr::null_mut::<ecs_cmd_entry_t>();
    if e == (*commands).last_entity {
        entry = (*commands).last_entry;
    } else if e == (*commands).entity {
        entry = &raw mut (*commands).entry;
    } else if e == (*commands).second_entity {
        entry = &raw mut (*commands).second_entry;
    } else if cur == 1 as int32_t {
        (*commands).second_entity = e;
        (*commands).second_entry.first = -(1 as ::core::ffi::c_int) as int32_t;
        entry = &raw mut (*commands).second_entry;
    } else {
        entry = flecs_sparse_get(
            &raw mut (*commands).entries,
            ::core::mem::size_of::<ecs_cmd_entry_t>() as ecs_size_t,
            e as uint64_t,
        ) as *mut ecs_cmd_entry_t;
    }
    let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
    let mut is_new: bool = false_0 != 0;
    if !entry.is_null() {
        if (*entry).first == -(1 as int32_t) {
            (*entry).first = cur;
            (*entry).removed = 0 as ecs_id_t;
            (*cmd).entry = entry;
        } else {
            let mut last: int32_t = (*entry).last;
            let mut arr: *mut ecs_cmd_t = ecs_vec_first(cmds) as *mut ecs_cmd_t;
            if (*arr.offset(last as isize)).entity == e {
                let mut last_op: *mut ecs_cmd_t = arr.offset(last as isize)
                    as *mut ecs_cmd_t;
                (*last_op).next_for_entity = cur;
                if last == (*entry).first {
                    (*last_op).next_for_entity = ((*last_op).next_for_entity
                        as ::core::ffi::c_int * -(1 as ::core::ffi::c_int)) as int32_t;
                }
            } else {
                is_new = true_0 != 0;
            }
        }
    } else {
        is_new = true_0 != 0;
    }
    if is_new {
        entry = flecs_sparse_ensure_fast(
            &raw mut (*(*stage).cmd).entries,
            ::core::mem::size_of::<ecs_cmd_entry_t>() as ecs_size_t,
            e as uint64_t,
        ) as *mut ecs_cmd_entry_t;
        (*cmd).entry = entry;
        (*entry).first = cur;
        (*entry).removed = 0 as ecs_id_t;
    }
    (*entry).last = cur;
    (*commands).last_entity = e;
    (*commands).last_entry = entry;
    if !entry_out.is_null() {
        *entry_out = entry;
    }
    return cmd;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_commands_grow(mut stage: *mut ecs_stage_t) {
    let mut cmd: *mut ecs_commands_t = (*stage).cmd;
    if !(*cmd).next.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cmd->next == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            117 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*cmd).next.is_null() {} else {
            __assert_fail(
                b"cmd->next == ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                117 as ::core::ffi::c_uint,
                b"void flecs_commands_grow(ecs_stage_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*cmd).next = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_commands_t>() as ecs_size_t) as *mut ecs_commands_t
        as *mut ecs_commands_t;
    flecs_commands_init(stage, (*cmd).next as *mut ecs_commands_t);
    (*(*cmd).next).prev = cmd as *mut ecs_commands_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_cmd(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
) -> bool {
    if deferred {
        return true_0 != 0;
    }
    flecs_check_exclusive_world_access_write((*stage).world);
    flecs_commands_begin((*stage).world, stage);
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_modified(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
        if !cmd.is_null() {
            (*cmd).kind = EcsCmdModified;
            (*cmd).id = id;
            (*cmd).entity = entity;
        }
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_clone(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut entity: ecs_entity_t,
    mut src: ecs_entity_t,
    mut clone_value: bool,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
        (*cmd).kind = EcsCmdClone;
        (*cmd).id = src as ecs_id_t;
        (*cmd).entity = entity;
        (*cmd).is._1.clone_value = clone_value;
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_path(
    mut stage: *mut ecs_stage_t,
    mut parent: ecs_entity_t,
    mut entity: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
    (*cmd).kind = EcsCmdPath;
    (*cmd).entity = entity;
    (*cmd).id = parent as ecs_id_t;
    (*cmd).is._1.value = ecs_os_strdup_(name) as *mut ::core::ffi::c_void;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_delete(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut entity: ecs_entity_t,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new_batched(
            stage,
            entity,
            ::core::ptr::null_mut::<*mut ecs_cmd_entry_t>(),
        );
        (*cmd).kind = EcsCmdDelete;
        (*cmd).entity = entity;
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_clear(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut entity: ecs_entity_t,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        let mut entry: *mut ecs_cmd_entry_t = ::core::ptr::null_mut::<ecs_cmd_entry_t>();
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new_batched(
            stage,
            entity,
            &raw mut entry,
        );
        (*cmd).kind = EcsCmdClear;
        (*cmd).entity = entity;
        (*entry).removed = FLECS_CMD_REMOVED_MANY;
        (*(*stage).cmd).has_remove = true_0 != 0;
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_on_delete_action(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut id: ecs_id_t,
    mut action: ecs_entity_t,
    mut force_delete: bool,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
        (*cmd).kind = EcsCmdOnDeleteAction;
        (*cmd).id = id;
        (*cmd).entity = action;
        (*cmd).is._1.force_delete = force_delete;
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_enable(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
    mut enable: bool,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
        (*cmd).kind = (if enable as ::core::ffi::c_int != 0 {
            EcsCmdEnable as ::core::ffi::c_int
        } else {
            EcsCmdDisable as ::core::ffi::c_int
        }) as ecs_cmd_kind_t;
        (*cmd).entity = entity;
        (*cmd).id = id;
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_bulk_new(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut count: int32_t,
    mut id: ecs_id_t,
    mut ids_out: *mut *const ecs_entity_t,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        let mut ids: *mut ecs_entity_t = ecs_os_api
            .malloc_
            .expect(
                "non-null function pointer",
            )(count as ecs_size_t * ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t)
            as *mut ecs_entity_t;
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while (i as int32_t) < count {
            *ids.offset(i as isize) = ecs_new(world);
            i += 1;
        }
        *ids_out = ids;
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
        (*cmd).kind = EcsCmdBulkNew;
        (*cmd).id = id;
        (*cmd).is._n.entities = ids;
        (*cmd).is._n.count = count;
        (*cmd).entity = 0 as ecs_entity_t;
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_add(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        if !(id != 0 as ecs_id_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                297 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if id != 0 as ecs_id_t {} else {
                __assert_fail(
                    b"id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    297 as ::core::ffi::c_uint,
                    b"_Bool flecs_defer_add(ecs_stage_t *, _Bool, ecs_entity_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new_batched(
            stage,
            entity,
            ::core::ptr::null_mut::<*mut ecs_cmd_entry_t>(),
        );
        (*cmd).kind = EcsCmdAdd;
        (*cmd).id = id;
        (*cmd).entity = entity;
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_remove(
    mut stage: *mut ecs_stage_t,
    mut deferred: bool,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
) -> bool {
    if flecs_defer_cmd(stage, deferred) {
        if !(id != 0 as ecs_id_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                315 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if id != 0 as ecs_id_t {} else {
                __assert_fail(
                    b"id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    315 as ::core::ffi::c_uint,
                    b"_Bool flecs_defer_remove(ecs_stage_t *, _Bool, ecs_entity_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut entry: *mut ecs_cmd_entry_t = ::core::ptr::null_mut::<ecs_cmd_entry_t>();
        let mut cmd: *mut ecs_cmd_t = flecs_cmd_new_batched(
            stage,
            entity,
            &raw mut entry,
        );
        (*cmd).kind = EcsCmdRemove;
        (*cmd).id = id;
        (*cmd).entity = entity;
        if ((*entry).removed == 0 || (*entry).removed == id) && !ecs_id_is_wildcard(id) {
            (*entry).removed = id;
        } else {
            (*entry).removed = FLECS_CMD_REMOVED_MANY;
        }
        (*(*stage).cmd).has_remove = true_0 != 0;
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_cmd_entry_get(
    mut commands: *mut ecs_commands_t,
    mut entity: ecs_entity_t,
) -> *mut ecs_cmd_entry_t {
    let mut entry: *mut ecs_cmd_entry_t = if entity == (*commands).last_entity {
        (*commands).last_entry
    } else if entity == (*commands).entity {
        &raw mut (*commands).entry
    } else if entity == (*commands).second_entity {
        &raw mut (*commands).second_entry
    } else {
        flecs_sparse_get(
            &raw mut (*commands).entries,
            ::core::mem::size_of::<ecs_cmd_entry_t>() as ecs_size_t,
            entity as uint64_t,
        ) as *mut ecs_cmd_entry_t
    };
    if entry.is_null() || (*entry).first == -(1 as int32_t) {
        return ::core::ptr::null_mut::<ecs_cmd_entry_t>();
    }
    let mut cmds: *mut ecs_cmd_t = ecs_vec_first(&raw mut (*commands).queue)
        as *mut ecs_cmd_t;
    if (*cmds.offset((*entry).last as isize)).entity != entity {
        return ::core::ptr::null_mut::<ecs_cmd_entry_t>();
    }
    return entry;
}
unsafe extern "C" fn flecs_defer_has_remove(
    mut commands: *mut ecs_commands_t,
    mut entry: *const ecs_cmd_entry_t,
    mut id: ecs_id_t,
) -> bool {
    let mut cmds: *mut ecs_cmd_t = ecs_vec_first(&raw mut (*commands).queue)
        as *mut ecs_cmd_t;
    let mut cur: int32_t = (*entry).first;
    loop {
        let mut cmd: *mut ecs_cmd_t = cmds.offset(cur as isize) as *mut ecs_cmd_t;
        if (*cmd).kind as ::core::ffi::c_uint
            == EcsCmdClear as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return true_0 != 0;
        }
        if (*cmd).kind as ::core::ffi::c_uint
            == EcsCmdRemove as ::core::ffi::c_int as ::core::ffi::c_uint
            && ecs_id_match(id, (*cmd).id) as ::core::ffi::c_int != 0
        {
            return true_0 != 0;
        }
        let mut next: int32_t = (*cmd).next_for_entity;
        cur = if next < 0 as int32_t { -next } else { next };
        if !(cur != 0) {
            break;
        }
    }
    return false_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn flecs_defer_skip_removed(
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
    mut ptr: *mut flecs_component_ptr_t,
) -> bool {
    let mut commands: *mut ecs_commands_t = (*stage).cmd;
    if (*ptr).ptr.is_null() || !(*commands).has_remove {
        return false_0 != 0;
    }
    let mut entry: *const ecs_cmd_entry_t = flecs_cmd_entry_get(commands, entity);
    if entry.is_null() || (*entry).removed == 0 {
        return false_0 != 0;
    }
    let mut removed: ecs_id_t = (*entry).removed;
    if removed != FLECS_CMD_REMOVED_MANY {
        if id != removed {
            return false_0 != 0;
        }
    } else if !flecs_defer_has_remove(commands, entry, id) {
        return false_0 != 0
    }
    (*ptr).ptr = NULL;
    return true_0 != 0;
}
unsafe extern "C" fn flecs_defer_get_existing(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut r: *mut ecs_record_t,
    mut id: ecs_id_t,
    mut size: ecs_size_t,
) -> flecs_component_ptr_t {
    let mut ptr: flecs_component_ptr_t = flecs_get_mut(
        world,
        entity,
        id as ecs_entity_t,
        r,
        size,
    );
    if ptr.ti.is_null() {
        let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
        if cr.is_null() {
            if (*world).flags & EcsWorldMultiThreaded as ecs_flags32_t != 0 {
                ptr.ti = ecs_get_type_info(world, id);
            } else {
                cr = flecs_components_ensure(world, id);
                if cr.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        430 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if !cr.is_null() {} else {
                        __assert_fail(
                            b"cr != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/commands.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            430 as ::core::ffi::c_uint,
                            b"flecs_component_ptr_t flecs_defer_get_existing(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_id_t, ecs_size_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                ptr.ti = (*cr).type_info;
            }
        } else {
            ptr.ti = (*cr).type_info;
        }
    }
    return ptr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_emplace(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
    mut size: ecs_size_t,
    mut is_new: *mut bool,
) -> *mut ::core::ffi::c_void {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut ptr: flecs_component_ptr_t = flecs_defer_get_existing(
        world,
        entity,
        r,
        id,
        size,
    );
    flecs_defer_skip_removed(stage, entity, id, &raw mut ptr);
    let mut cmd: *mut ecs_cmd_t = flecs_cmd_new_batched(
        stage,
        entity,
        ::core::ptr::null_mut::<*mut ecs_cmd_entry_t>(),
    );
    (*cmd).entity = entity;
    (*cmd).id = id;
    let mut ti: *const ecs_type_info_t = ptr.ti;
    if ti.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            465 as int32_t,
            b"provided component is not a type\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                465 as ::core::ffi::c_uint,
                b"void *flecs_defer_emplace(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == 0 || size == (*ti).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"!size || size == ti->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            467 as int32_t,
            b"mismatching size specified for component in ensure/emplace/set\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if size == 0 || size == (*ti).size {} else {
            __assert_fail(
                b"!size || size == ti->size\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                467 as ::core::ffi::c_uint,
                b"void *flecs_defer_emplace(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    size = (*ti).size;
    let mut cmd_value: *mut ::core::ffi::c_void = ptr.ptr;
    if ptr.ptr.is_null() {
        let mut stack: *mut ecs_stack_t = &raw mut (*(*stage).cmd).stack;
        cmd_value = flecs_stack_alloc(stack, size, (*ti).alignment);
        (*cmd).kind = EcsCmdEmplace;
        (*cmd).is._1.size = size;
        (*cmd).is._1.value = cmd_value;
        if !is_new.is_null() {
            *is_new = true_0 != 0;
        }
    } else {
        (*cmd).kind = EcsCmdAdd;
        if !is_new.is_null() {
            *is_new = false_0 != 0;
        }
    }
    return cmd_value;
}
unsafe extern "C" fn flecs_defer_find_cmd_value(
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
) -> *mut ::core::ffi::c_void {
    let mut commands: *mut ecs_commands_t = (*stage).cmd;
    let mut entry: *mut ecs_cmd_entry_t = flecs_cmd_entry_get(commands, entity);
    if entry.is_null() {
        return NULL;
    }
    let mut cmds: *mut ecs_cmd_t = ecs_vec_first(&raw mut (*commands).queue)
        as *mut ecs_cmd_t;
    let mut result: *mut ::core::ffi::c_void = NULL;
    let mut cur: int32_t = (*entry).first;
    loop {
        let mut cmd: *mut ecs_cmd_t = cmds.offset(cur as isize) as *mut ecs_cmd_t;
        match (*cmd).kind as ::core::ffi::c_uint {
            4 | 5 | 6 | 7 | 8 => {
                if (*cmd).id == id {
                    result = (*cmd).is._1.value;
                }
            }
            3 => {
                if ecs_id_match(id, (*cmd).id) {
                    result = NULL;
                }
            }
            0 | 14 | 13 => {
                result = NULL;
            }
            1 | 2 | 9 | 10 | 11 | 12 | 15 | 16 | 17 | 18 | 19 | _ => {}
        }
        let mut next: int32_t = (*cmd).next_for_entity;
        cur = if next < 0 as int32_t { -next } else { next };
        if !(cur != 0) {
            break;
        }
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_ensure(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
    mut size: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    if !(size != 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            554 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if size != 0 as ecs_size_t {} else {
            __assert_fail(
                b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                554 as ::core::ffi::c_uint,
                b"void *flecs_defer_ensure(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut ptr: flecs_component_ptr_t = flecs_defer_get_existing(
        world,
        entity,
        r,
        id,
        size,
    );
    let mut removed: bool = flecs_defer_skip_removed(stage, entity, id, &raw mut ptr);
    let mut ti: *const ecs_type_info_t = ptr.ti;
    if ti.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            563 as int32_t,
            b"provided component is not a type\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                563 as ::core::ffi::c_uint,
                b"void *flecs_defer_ensure(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == (*ti).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"size == ti->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            565 as int32_t,
            b"bad size for component in ensure\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if size == (*ti).size {} else {
            __assert_fail(
                b"size == ti->size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                565 as ::core::ffi::c_uint,
                b"void *flecs_defer_ensure(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut use_cmd_storage: bool = ptr.ptr.is_null()
        || (*ti).hooks.on_replace.is_some();
    if use_cmd_storage {
        let mut existing: *mut ::core::ffi::c_void = flecs_defer_find_cmd_value(
            stage,
            entity,
            id,
        );
        if !existing.is_null() {
            return existing;
        }
    }
    let mut cmd: *mut ecs_cmd_t = flecs_cmd_new_batched(
        stage,
        entity,
        ::core::ptr::null_mut::<*mut ecs_cmd_entry_t>(),
    );
    (*cmd).entity = entity;
    (*cmd).id = id;
    let mut table: *mut ecs_table_t = (*r).table;
    if use_cmd_storage {
        let mut stack: *mut ecs_stack_t = &raw mut (*(*stage).cmd).stack;
        let mut value: *mut ::core::ffi::c_void = flecs_stack_alloc(
            stack,
            size,
            (*ti).alignment,
        );
        (*cmd).kind = EcsCmdEnsure;
        (*cmd).is._1.size = size;
        (*cmd).is._1.value = value;
        if !ptr.ptr.is_null() {
            flecs_type_info_copy_ctor(value, ptr.ptr, 1 as int32_t, ti);
        } else {
            let mut base: *mut ::core::ffi::c_void = NULL;
            if !table.is_null() && (*table).flags & EcsTableHasIsA as ecs_flags32_t != 0
            {
                let mut cr: *mut ecs_component_record_t = flecs_components_get(
                    world,
                    id,
                );
                if removed {
                    let mut storage: ecs_ref_t = ecs_ref_t {
                        entity: 0,
                        table_id: 0,
                        table_version_fast: 0,
                        table_version: 0,
                        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        id: 0,
                    };
                    let mut o: *const ecs_ref_t = flecs_table_get_override(
                        world,
                        table,
                        id,
                        cr,
                        &raw mut storage,
                    );
                    if !o.is_null() {
                        base = ecs_ref_get_id(
                            world,
                            o as uintptr_t as *mut ecs_ref_t,
                            id,
                        );
                    }
                }
                if base.is_null() {
                    base = flecs_get_base_component(world, table, id, cr, 0 as int32_t);
                }
            }
            if base.is_null() {
                flecs_type_info_ctor(value, 1 as int32_t, ti);
            } else {
                flecs_type_info_copy_ctor(value, base, 1 as int32_t, ti);
            }
        }
        ptr.ptr = value;
    } else {
        (*cmd).kind = EcsCmdAdd;
    }
    return ptr.ptr;
}
#[inline(always)]
unsafe extern "C" fn flecs_defer_set_impl(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
    mut size: ecs_size_t,
    mut value: *const ::core::ffi::c_void,
    mut copy: bool,
) -> *mut ::core::ffi::c_void {
    if value.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            638 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !value.is_null() {} else {
            __assert_fail(
                b"value != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                638 as ::core::ffi::c_uint,
                b"void *flecs_defer_set_impl(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, const void *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size != 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            639 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if size != 0 as ecs_size_t {} else {
            __assert_fail(
                b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                639 as ::core::ffi::c_uint,
                b"void *flecs_defer_set_impl(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, const void *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut ptr: flecs_component_ptr_t = flecs_defer_get_existing(
        world,
        entity,
        r,
        id,
        size,
    );
    flecs_defer_skip_removed(stage, entity, id, &raw mut ptr);
    let mut cmd: *mut ecs_cmd_t = flecs_cmd_new_batched(
        stage,
        entity,
        ::core::ptr::null_mut::<*mut ecs_cmd_entry_t>(),
    );
    if cmd.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cmd != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            647 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !cmd.is_null() {} else {
            __assert_fail(
                b"cmd != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                647 as ::core::ffi::c_uint,
                b"void *flecs_defer_set_impl(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, const void *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*cmd).entity = entity;
    (*cmd).id = id;
    if copy as ::core::ffi::c_int != 0 && (*world).stage_count != 1 as int32_t {
        ptr.ptr = NULL;
    }
    let mut ti: *const ecs_type_info_t = ptr.ti;
    if ti.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            658 as int32_t,
            b"provided component is not a type\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                658 as ::core::ffi::c_uint,
                b"void *flecs_defer_set_impl(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, const void *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == (*ti).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"size == ti->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            661 as int32_t,
            b"mismatching size specified for component in ensure/emplace/set (%u vs %u)\0"
                as *const u8 as *const ::core::ffi::c_char,
            size,
            (*ti).size,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if size == (*ti).size {} else {
            __assert_fail(
                b"size == ti->size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                661 as ::core::ffi::c_uint,
                b"void *flecs_defer_set_impl(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, const void *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
        if (*world).non_trivial_set[id as usize] == 0 {
            if ptr.ptr.is_null() {
                ptr.ptr = flecs_stack_alloc(
                    &raw mut (*(*stage).cmd).stack,
                    size,
                    (*ti).alignment,
                );
                (*cmd).kind = EcsCmdEnsure;
                (*cmd).is._1.size = size;
                (*cmd).is._1.value = ptr.ptr;
            } else {
                (*cmd).kind = EcsCmdAdd;
            }
            memcpy(ptr.ptr, value, size as size_t);
            return ptr.ptr;
        }
    }
    if ptr.ptr.is_null() {
        let mut is_dont_fragment: bool = flecs_component_get_flags(world, id)
            & EcsIdDontFragment as ecs_flags32_t != 0;
        (*cmd).kind = (if is_dont_fragment as ::core::ffi::c_int != 0 {
            EcsCmdSetDontFragment as ::core::ffi::c_int
        } else {
            EcsCmdSet as ::core::ffi::c_int
        }) as ecs_cmd_kind_t;
        (*cmd).is._1.size = size;
        (*cmd).is._1.value = flecs_stack_alloc(
            &raw mut (*(*stage).cmd).stack,
            size,
            (*ti).alignment,
        );
        ptr.ptr = (*cmd).is._1.value;
        if copy {
            flecs_type_info_copy_ctor(ptr.ptr, value, 1 as int32_t, ti);
        } else {
            flecs_type_info_ctor(ptr.ptr, 1 as int32_t, ti);
        }
    } else {
        (*cmd).kind = EcsCmdAddModified;
        if (*ti).hooks.on_replace.is_some() {
            flecs_invoke_replace_hook(world, (*r).table, entity, id, ptr.ptr, value, ti);
        }
        if copy {
            ecs_table_lock(world, (*r).table);
            flecs_type_info_copy(ptr.ptr, value, 1 as int32_t, ti);
            ecs_table_unlock(world, (*r).table);
        }
    }
    return ptr.ptr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_set(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
    mut size: ecs_size_t,
    mut value: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return flecs_defer_set_impl(world, stage, entity, id, size, value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_cpp_set(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
    mut size: ecs_size_t,
    mut value: *const ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return flecs_defer_set_impl(world, stage, entity, id, size, value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_cpp_assign(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut id: ecs_id_t,
    mut size: ecs_size_t,
    mut value: *const ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            746 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !r.is_null() {} else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                746 as ::core::ffi::c_uint,
                b"void *flecs_defer_cpp_assign(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ptr: flecs_component_ptr_t = flecs_get_mut(
        world,
        entity,
        id as ecs_entity_t,
        r,
        size,
    );
    if ptr.ptr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ptr.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            750 as int32_t,
            b"entity does not have component, use set() instead\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !ptr.ptr.is_null() {} else {
            __assert_fail(
                b"ptr.ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                750 as ::core::ffi::c_uint,
                b"void *flecs_defer_cpp_assign(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_id_t, ecs_size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
        if (*world).non_trivial_set[id as usize] == 0 {
            return ptr.ptr;
        }
    }
    let mut on_replace: ecs_iter_action_t = (*ptr.ti).hooks.on_replace;
    if on_replace.is_some() {
        flecs_invoke_replace_hook(world, (*r).table, entity, id, ptr.ptr, value, ptr.ti);
    }
    let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
    (*cmd).kind = EcsCmdModified;
    (*cmd).entity = entity;
    (*cmd).id = id;
    return ptr.ptr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_enqueue(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut desc: *mut ecs_event_desc_t,
) {
    let mut cmd: *mut ecs_cmd_t = flecs_cmd_new(stage);
    (*cmd).kind = EcsCmdEvent;
    (*cmd).entity = (*desc).entity;
    let mut stack: *mut ecs_stack_t = &raw mut (*(*stage).cmd).stack;
    let mut desc_cmd: *mut ecs_event_desc_t = flecs_stack_alloc(
        stack,
        ::core::mem::size_of::<ecs_event_desc_t>() as ecs_size_t,
        ::core::mem::align_of::<ecs_event_desc_t>() as int64_t as ecs_size_t,
    ) as *mut ecs_event_desc_t;
    memcpy(
        desc_cmd as *mut ::core::ffi::c_void,
        desc as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ecs_event_desc_t>() as ecs_size_t as size_t,
    );
    if !(*desc).ids.is_null() && (*(*desc).ids).count != 0 as int32_t {
        let mut type_cmd: *mut ecs_type_t = flecs_stack_alloc(
            stack,
            ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
            ::core::mem::align_of::<ecs_type_t>() as int64_t as ecs_size_t,
        ) as *mut ecs_type_t;
        let mut id_count: int32_t = (*(*desc).ids).count;
        (*type_cmd).count = id_count;
        (*type_cmd).array = flecs_stack_alloc(
            stack,
            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t * id_count as ecs_size_t,
            ::core::mem::align_of::<ecs_id_t>() as int64_t as ecs_size_t,
        ) as *mut ecs_id_t;
        memcpy(
            (*type_cmd).array as *mut ::core::ffi::c_void,
            (*(*desc).ids).array as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                .wrapping_mul(id_count as size_t),
        );
        (*desc_cmd).ids = type_cmd;
    } else {
        (*desc_cmd).ids = ::core::ptr::null::<ecs_type_t>();
    }
    (*cmd).is._1.value = desc_cmd as *mut ::core::ffi::c_void;
    (*cmd).is._1.size = ::core::mem::size_of::<ecs_event_desc_t>() as ecs_size_t;
    if !(*desc).param.is_null() || !(*desc).const_param.is_null() {
        if !(*desc).const_param.is_null() && !(*desc).param.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"!(desc->const_param && desc->param)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                802 as int32_t,
                b"cannot set param and const_param at the same time\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !(!(*desc).const_param.is_null() && !(*desc).param.is_null()) {} else {
                __assert_fail(
                    b"!(desc->const_param && desc->param)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    802 as ::core::ffi::c_uint,
                    b"void flecs_enqueue(ecs_world_t *, ecs_stage_t *, ecs_event_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut ti: *const ecs_type_info_t = ecs_get_type_info(
            world,
            (*desc).event as ecs_id_t,
        );
        if ti.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                806 as int32_t,
                b"can only enqueue events with data for events that are components\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !ti.is_null() {} else {
                __assert_fail(
                    b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    806 as ::core::ffi::c_uint,
                    b"void flecs_enqueue(ecs_world_t *, ecs_stage_t *, ecs_event_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut param_cmd: *mut ::core::ffi::c_void = flecs_stack_alloc(
            stack,
            (*ti).size,
            (*ti).alignment,
        );
        if param_cmd.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"param_cmd != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                809 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !param_cmd.is_null() {} else {
                __assert_fail(
                    b"param_cmd != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    809 as ::core::ffi::c_uint,
                    b"void flecs_enqueue(ecs_world_t *, ecs_stage_t *, ecs_event_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(*desc).param.is_null() {
            flecs_type_info_move_ctor(param_cmd, (*desc).param, 1 as int32_t, ti);
        } else {
            flecs_type_info_copy_ctor(param_cmd, (*desc).const_param, 1 as int32_t, ti);
        }
        (*desc_cmd).param = param_cmd;
        (*desc_cmd).const_param = ::core::ptr::null::<::core::ffi::c_void>();
    }
}
unsafe extern "C" fn flecs_flush_bulk_new(
    mut world: *mut ecs_world_t,
    mut cmd: *mut ecs_cmd_t,
) {
    let mut entities: *mut ecs_entity_t = (*cmd).is._n.entities;
    if (*cmd).id != 0 {
        let mut i: ::core::ffi::c_int = 0;
        let mut count: ::core::ffi::c_int = (*cmd).is._n.count as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < count {
            let mut r: *mut ecs_record_t = flecs_entity_index_ensure(
                &raw mut (*world).store.entity_index,
                *entities.offset(i as isize) as uint64_t,
            );
            if (*r).table.is_null() {
                flecs_add_to_root_table(world, *entities.offset(i as isize));
            }
            flecs_add_id(world, *entities.offset(i as isize), (*cmd).id);
            i += 1;
        }
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(entities as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_dtor_value(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
    mut value: *mut ::core::ffi::c_void,
) {
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, id);
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            848 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                848 as ::core::ffi::c_uint,
                b"void flecs_dtor_value(ecs_world_t *, ecs_id_t, void *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_type_info_dtor(value, 1 as int32_t, ti);
}
unsafe extern "C" fn flecs_free_cmd_event(
    mut world: *mut ecs_world_t,
    mut desc: *mut ecs_event_desc_t,
) {
    if !(*desc).ids.is_null() {
        flecs_stack_free(
            (*(*desc).ids).array as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                * (*(*desc).ids).count as ecs_size_t,
        );
    }
    flecs_stack_free(
        (*desc).ids as uintptr_t as *mut ecs_type_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
    );
    if !(*desc).param.is_null() {
        let mut ti: *const ecs_type_info_t = ecs_get_type_info(
            world,
            (*desc).event as ecs_id_t,
        );
        if ti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                866 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !ti.is_null() {} else {
                __assert_fail(
                    b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    866 as ::core::ffi::c_uint,
                    b"void flecs_free_cmd_event(ecs_world_t *, ecs_event_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut param: *mut ::core::ffi::c_void = (*desc).param as uintptr_t
            as *mut ::core::ffi::c_void;
        flecs_type_info_dtor(param, 1 as int32_t, ti);
        flecs_stack_free(param, (*ti).size);
    }
}
unsafe extern "C" fn flecs_discard_cmd(
    mut world: *mut ecs_world_t,
    mut cmd: *mut ecs_cmd_t,
) {
    if (*cmd).kind as ::core::ffi::c_uint
        == EcsCmdBulkNew as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*cmd).is._n.entities as *mut ::core::ffi::c_void);
    } else if (*cmd).kind as ::core::ffi::c_uint
        == EcsCmdEvent as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_free_cmd_event(world, (*cmd).is._1.value as *mut ecs_event_desc_t);
    } else {
        if !((*cmd).kind as ::core::ffi::c_uint
            != EcsCmdEvent as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"cmd->kind != EcsCmdEvent\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                884 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*cmd).kind as ::core::ffi::c_uint
                != EcsCmdEvent as ::core::ffi::c_int as ::core::ffi::c_uint
            {} else {
                __assert_fail(
                    b"cmd->kind != EcsCmdEvent\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    884 as ::core::ffi::c_uint,
                    b"void flecs_discard_cmd(ecs_world_t *, ecs_cmd_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        let mut value: *mut ::core::ffi::c_void = (*cmd).is._1.value;
        if !value.is_null() {
            flecs_dtor_value(world, (*cmd).id, value);
            flecs_stack_free(value, (*cmd).is._1.size);
        }
    };
}
unsafe extern "C" fn flecs_remove_invalid(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
    mut id_out: *mut ecs_id_t,
) -> bool {
    if id & ECS_PAIR != 0 {
        let mut rel: ecs_entity_t = ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
        if !flecs_entity_index_is_valid(
            &raw mut (*world).store.entity_index,
            rel as uint64_t,
        ) {
            *id_out = 0 as ecs_id_t;
            return true_0 != 0;
        } else {
            let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
            if !flecs_entity_index_is_valid(
                &raw mut (*world).store.entity_index,
                tgt as uint64_t,
            ) {
                let mut cr: *mut ecs_component_record_t = flecs_components_get(
                    world,
                    ECS_PAIR
                        | (rel << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                );
                if !cr.is_null() {
                    let mut action: ecs_entity_t = [
                        0 as ::core::ffi::c_int as ecs_entity_t,
                        EcsRemove,
                        EcsDelete,
                        0 as ::core::ffi::c_int as ecs_entity_t,
                        EcsPanic,
                    ][((*cr).flags >> 3 as ::core::ffi::c_int
                        & EcsIdOnDeleteMask as ecs_flags32_t) as usize];
                    if action == EcsDelete {
                        return false_0 != 0
                    } else if action == EcsPanic {
                        flecs_throw_invalid_delete(world, id);
                    } else {
                        *id_out = 0 as ecs_id_t;
                        return true_0 != 0;
                    }
                } else {
                    *id_out = 0 as ecs_id_t;
                    return true_0 != 0;
                }
            }
        }
    } else {
        id = (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_id_t;
        if !flecs_entity_index_is_valid(
            &raw mut (*world).store.entity_index,
            id as uint64_t,
        ) {
            *id_out = 0 as ecs_id_t;
            return true_0 != 0;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_cmd_parent_is_alive(
    mut world: *mut ecs_world_t,
    mut cmd: *const ecs_cmd_t,
) -> bool {
    if (*cmd).id != FLECS_IDEcsParentID_ || (*cmd).is._1.value.is_null() {
        return true_0 != 0;
    }
    let mut p: *const EcsParent = (*cmd).is._1.value as *const EcsParent;
    return flecs_entity_index_is_alive(
        &raw mut (*world).store.entity_index,
        (*p).value as uint64_t,
    );
}
unsafe extern "C" fn flecs_cmd_table_has_id(
    mut table: *const ecs_table_t,
    mut id: ecs_id_t,
    mut cr: *mut ecs_component_record_t,
) -> bool {
    if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
        return *(*table).component_map.offset(id as isize) as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int;
    }
    return !cr.is_null() && !flecs_component_get_table(cr, table).is_null();
}
unsafe extern "C" fn flecs_cmd_batch_for_entity(
    mut world: *mut ecs_world_t,
    mut diff: *mut ecs_table_diff_builder_t,
    mut set_ids: *mut ecs_vec_t,
    mut entity: ecs_entity_t,
    mut cmds: *mut ecs_cmd_t,
    mut start: int32_t,
) {
    let mut current_block: u64;
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            977 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !r.is_null() {} else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                977 as ::core::ffi::c_uint,
                b"void flecs_cmd_batch_for_entity(ecs_world_t *, ecs_table_diff_builder_t *, ecs_vec_t *, ecs_entity_t, ecs_cmd_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            979 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                979 as ::core::ffi::c_uint,
                b"void flecs_cmd_batch_for_entity(ecs_world_t *, ecs_table_diff_builder_t *, ecs_vec_t *, ecs_entity_t, ecs_cmd_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*world).info.cmd.batched_entity_count += 1;
    ecs_vec_clear(set_ids);
    let mut has_set: bool = false_0 != 0;
    let mut start_table: *mut ecs_table_t = table;
    let mut table_diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    let mut cur: int32_t = start;
    let mut next_for_entity: int32_t = 0;
    let mut split: int32_t = 0 as int32_t;
    let mut current_block_80: u64;
    loop {
        let mut cmd: *mut ecs_cmd_t = cmds.offset(cur as isize) as *mut ecs_cmd_t;
        let mut id: ecs_id_t = (*cmd).id;
        next_for_entity = (*cmd).next_for_entity;
        if next_for_entity < 0 as int32_t {
            next_for_entity = (next_for_entity as ::core::ffi::c_int
                * -(1 as ::core::ffi::c_int)) as int32_t;
        }
        let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
            ecs_component_record_t,
        >();
        if id != 0 {
            if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
                if (*world).non_trivial_lookup[id as usize] != 0 {
                    cr = flecs_components_get(world, id);
                }
            } else {
                cr = flecs_components_get(world, id);
            }
            if !cr.is_null() && (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
                if (*cmd).kind as ::core::ffi::c_uint
                    == EcsCmdSet as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*cmd).kind = EcsCmdSetDontFragment;
                } else if (*cmd).kind as ::core::ffi::c_uint
                    == EcsCmdEnsure as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*cmd).kind = EcsCmdEnsureDontFragment;
                }
                current_block_80 = 12209867499936983673;
            } else {
                if !flecs_cmd_parent_is_alive(world, cmd) {
                    (*cmd).kind = EcsCmdSkip;
                    ecs_delete(world, entity);
                    flecs_table_diff_builder_clear(diff);
                    return;
                }
                if flecs_remove_invalid(world, id, &raw mut id) {
                    if id == 0 {
                        (*cmd).kind = EcsCmdSkip;
                        current_block_80 = 12209867499936983673;
                    } else {
                        current_block_80 = 6450597802325118133;
                    }
                } else {
                    (*cmd).kind = EcsCmdSkip;
                    ecs_delete(world, entity);
                    flecs_table_diff_builder_clear(diff);
                    return;
                }
            }
        } else {
            current_block_80 = 6450597802325118133;
        }
        match current_block_80 {
            6450597802325118133 => {
                let mut kind: ecs_cmd_kind_t = (*cmd).kind;
                let mut in_table: bool = false_0 != 0;
                if kind as ::core::ffi::c_uint
                    == EcsCmdAdd as ::core::ffi::c_int as ::core::ffi::c_uint
                    || kind as ::core::ffi::c_uint
                        == EcsCmdAddModified as ::core::ffi::c_int as ::core::ffi::c_uint
                    || kind as ::core::ffi::c_uint
                        == EcsCmdSet as ::core::ffi::c_int as ::core::ffi::c_uint
                    || kind as ::core::ffi::c_uint
                        == EcsCmdEnsure as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
                        in_table = *(*table).component_map.offset(id as isize)
                            as ::core::ffi::c_int != 0 as ::core::ffi::c_int;
                    } else if (*diff).removed.count != 0 {
                        in_table = flecs_cmd_table_has_id(table, id, cr);
                    }
                    if !in_table && (*diff).removed.count != 0
                        && flecs_cmd_table_has_id(start_table, id, cr)
                            as ::core::ffi::c_int != 0
                    {
                        split = cur;
                        break;
                    }
                }
                match kind as ::core::ffi::c_uint {
                    11 => {
                        (*cmd).kind = EcsCmdModified;
                        if !in_table {
                            table = flecs_find_table_add(world, table, id, diff);
                        }
                        (*world).info.cmd.batched_command_count += 1;
                    }
                    2 => {
                        if !in_table {
                            table = flecs_find_table_add(world, table, id, diff);
                        }
                        (*world).info.cmd.batched_command_count += 1;
                        (*cmd).kind = EcsCmdSkip;
                    }
                    4 | 7 => {
                        if !in_table {
                            table = flecs_find_table_add(world, table, id, diff);
                        }
                        (*world).info.cmd.batched_command_count += 1;
                        *(ecs_vec_append(
                            &raw mut (*world).allocator,
                            set_ids,
                            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
                        ) as *mut ecs_id_t)
                            .offset(0 as ::core::ffi::c_int as isize) = id;
                        has_set = true_0 != 0;
                    }
                    3 => {
                        table = flecs_find_table_remove(world, table, id, diff);
                        (*world).info.cmd.batched_command_count += 1;
                        (*cmd).kind = EcsCmdSkip;
                    }
                    14 => {
                        if table.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"table != NULL\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/commands.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                1103 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_1: {
                            if !table.is_null() {} else {
                                __assert_fail(
                                    b"table != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/commands.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    1103 as ::core::ffi::c_uint,
                                    b"void flecs_cmd_batch_for_entity(ecs_world_t *, ecs_table_diff_builder_t *, ecs_vec_t *, ecs_entity_t, ecs_cmd_t *, int32_t)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        if (*table).type_0.count != 0 {
                            let mut ids: *mut ecs_id_t = ecs_vec_grow(
                                &raw mut (*world).allocator,
                                &raw mut (*diff).removed,
                                ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
                                (*table).type_0.count,
                            ) as *mut ecs_id_t;
                            memcpy(
                                ids as *mut ::core::ffi::c_void,
                                (*table).type_0.array as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                                    .wrapping_mul((*table).type_0.count as size_t),
                            );
                            (*diff).removed_flags = ((*diff).removed_flags
                                as ::core::ffi::c_uint
                                | ((*table).flags
                                    & EcsTableRemoveEdgeFlags as ecs_flags32_t)
                                    as ::core::ffi::c_uint) as ecs_flags32_t;
                        }
                        table = &raw mut (*world).store.root;
                        (*world).info.cmd.batched_command_count += 1;
                        (*cmd).kind = EcsCmdSkip;
                    }
                    13 => {
                        next_for_entity = 0 as ::core::ffi::c_int as int32_t;
                    }
                    6 | 0 | 1 | 12 | 15 | 16 | 17 | 18 | 19 | 10 | 9 | 5 | 8 | _ => {}
                }
            }
            _ => {}
        }
        cur = next_for_entity;
        if !(cur != 0) {
            break;
        }
    }
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1136 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1136 as ::core::ffi::c_uint,
                b"void flecs_cmd_batch_for_entity(ecs_world_t *, ecs_table_diff_builder_t *, ecs_vec_t *, ecs_entity_t, ecs_cmd_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut added: ecs_type_t = ecs_type_t {
        array: (*diff).added.array as *mut ecs_id_t,
        count: (*diff).added.count,
    };
    (*diff).added.array = NULL;
    (*diff).added.count = 0 as ::core::ffi::c_int as int32_t;
    flecs_table_diff_build_noalloc(diff, &raw mut table_diff);
    let mut stage: *mut ecs_stage_t = *(*world)
        .stages
        .offset(0 as ::core::ffi::c_int as isize);
    let mut prev_ensure_add: *const ecs_stage_ensure_t = (*stage).ensure_add;
    let mut ensure_add_type: ecs_stage_ensure_t = ecs_stage_ensure_t {
        entity: entity,
        ids: ecs_type_t {
            array: ecs_vec_first(set_ids) as *mut ecs_id_t,
            count: ecs_vec_count(set_ids),
        },
    };
    if ensure_add_type.ids.count != 0 {
        (*stage).ensure_add = &raw mut ensure_add_type;
    }
    flecs_commands_begin(world, stage);
    flecs_commit(
        world,
        entity,
        r,
        table,
        &raw mut table_diff,
        0 as ecs_id_t,
        0 as ecs_flags32_t,
    );
    flecs_commands_end(world, stage);
    (*stage).ensure_add = prev_ensure_add;
    if table_diff.added_flags & EcsTableHasSparse as ecs_flags32_t != 0
        && added.count != 0
    {
        if flecs_sparse_on_add(
            world,
            table,
            ((*r).row & 0x7ffffff as uint32_t) as int32_t,
            1 as int32_t,
            &raw mut added,
            0 as ecs_id_t,
        ) {
            table_diff.added_flags = (table_diff.added_flags as ::core::ffi::c_uint
                | EcsTableHasOnAdd) as ecs_flags32_t;
        }
    }
    if has_set {
        cur = start;
        loop {
            let mut cmd_0: *mut ecs_cmd_t = cmds.offset(cur as isize) as *mut ecs_cmd_t;
            next_for_entity = (*cmd_0).next_for_entity;
            if next_for_entity < 0 as int32_t {
                next_for_entity = (next_for_entity as ::core::ffi::c_int
                    * -(1 as ::core::ffi::c_int)) as int32_t;
            }
            match (*cmd_0).kind as ::core::ffi::c_uint {
                4 | 7 => {
                    let mut dst: flecs_component_ptr_t = flecs_get_mut(
                        world,
                        entity,
                        (*cmd_0).id as ecs_entity_t,
                        r,
                        (*cmd_0).is._1.size,
                    );
                    if !dst.ptr.is_null() {
                        let mut ptr: *mut ::core::ffi::c_void = (*cmd_0).is._1.value;
                        let mut ti: *const ecs_type_info_t = dst.ti;
                        if (*ti).hooks.on_replace.is_some() {
                            let mut prev_table: *mut ecs_table_t = (*r).table;
                            flecs_commands_begin(
                                world,
                                *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
                            );
                            flecs_invoke_replace_hook(
                                world,
                                prev_table,
                                entity,
                                (*cmd_0).id,
                                dst.ptr,
                                ptr,
                                ti,
                            );
                            flecs_commands_end(
                                world,
                                *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
                            );
                            if (*r).table.is_null() {
                                current_block = 11453113194367097210;
                                break;
                            }
                            dst = flecs_get_mut(
                                world,
                                entity,
                                (*cmd_0).id as ecs_entity_t,
                                r,
                                (*cmd_0).is._1.size,
                            );
                            if dst.ptr.is_null() {
                                (*cmd_0).kind = EcsCmdSkip;
                                current_block = 796174441944384681;
                            } else {
                                current_block = 8304106758420804164;
                            }
                        } else {
                            current_block = 8304106758420804164;
                        }
                        match current_block {
                            796174441944384681 => {}
                            _ => {
                                let mut move_hook: bool = (*ti).hooks.move_0.is_some();
                                ecs_table_lock(world, (*r).table);
                                flecs_type_info_move(dst.ptr, ptr, 1 as int32_t, ti);
                                if move_hook {
                                    flecs_type_info_dtor(ptr, 1 as int32_t, ti);
                                }
                                ecs_table_unlock(world, (*r).table);
                                flecs_stack_free(ptr, (*cmd_0).is._1.size);
                                (*cmd_0).is._1.value = NULL;
                                if (*cmd_0).kind as ::core::ffi::c_uint
                                    == EcsCmdSet as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    (*cmd_0).kind = EcsCmdModified;
                                } else {
                                    (*cmd_0).kind = EcsCmdSkip;
                                }
                            }
                        }
                    } else {
                        (*cmd_0).kind = EcsCmdSkip;
                    }
                }
                13 => {
                    next_for_entity = 0 as ::core::ffi::c_int as int32_t;
                }
                3 | 0 | 1 | 2 | 6 | 9 | 10 | 11 | 5 | 8 | 12 | 14 | 15 | 16 | 17 | 18
                | 19 | _ => {}
            }
            cur = next_for_entity;
            if !(cur != 0 && cur != split) {
                current_block = 10938659635288570931;
                break;
            }
        }
    } else {
        current_block = 10938659635288570931;
    }
    match current_block {
        10938659635288570931 => {
            if (*r).table.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"r->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1277 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if !(*r).table.is_null() {} else {
                    __assert_fail(
                        b"r->table != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1277 as ::core::ffi::c_uint,
                        b"void flecs_cmd_batch_for_entity(ecs_world_t *, ecs_table_diff_builder_t *, ecs_vec_t *, ecs_entity_t, ecs_cmd_t *, int32_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if added.count != 0 {
                let mut add_diff: ecs_table_diff_t = ecs_table_diff_t {
                    added: ecs_type_t {
                        array: ::core::ptr::null_mut::<ecs_id_t>(),
                        count: 0,
                    },
                    removed: ecs_type_t {
                        array: ::core::ptr::null_mut::<ecs_id_t>(),
                        count: 0,
                    },
                    added_flags: 0,
                    removed_flags: 0,
                };
                add_diff.added = added;
                add_diff.added_flags = table_diff.added_flags;
                flecs_commands_begin(
                    world,
                    *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
                );
                flecs_actions_move_add(
                    world,
                    (*r).table,
                    start_table,
                    ((*r).row & 0x7ffffff as uint32_t) as int32_t,
                    1 as int32_t,
                    &raw mut add_diff,
                    0 as ecs_flags32_t,
                    false_0 != 0,
                    0 as ecs_id_t,
                );
                flecs_commands_end(
                    world,
                    *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
                );
            }
        }
        _ => {}
    }
    (*diff).added.array = added.array as *mut ::core::ffi::c_void;
    (*diff).added.count = added.count;
    flecs_table_diff_builder_clear(diff);
    if split != 0 {
        let ref mut fresh0 = (*cmds.offset(split as isize)).next_for_entity;
        *fresh0 = (*fresh0 as ::core::ffi::c_int * -(1 as ::core::ffi::c_int))
            as int32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_commands_flush(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
) -> bool {
    let mut id: ecs_id_t = 0;
    let mut cmd: *mut ecs_cmd_t = ::core::ptr::null_mut::<ecs_cmd_t>();
    let mut e: ecs_entity_t = 0;
    let mut is_alive: bool = false;
    let mut kind: ecs_cmd_kind_t = EcsCmdClone;
    let mut current_block: u64;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1305 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1305 as ::core::ffi::c_uint,
                b"_Bool flecs_commands_flush(ecs_world_t *, ecs_stage_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1305 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1305 as ::core::ffi::c_uint,
                b"_Bool flecs_commands_flush(ecs_world_t *, ecs_stage_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if stage.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"stage != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1306 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !stage.is_null() {} else {
            __assert_fail(
                b"stage != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1306 as ::core::ffi::c_uint,
                b"_Bool flecs_commands_flush(ecs_world_t *, ecs_stage_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr_0: *const ecs_header_t = stage as *const ecs_header_t;
    let mut type_name_0: *const ::core::ffi::c_char = (*(*hdr_0).mixins).type_name;
    if !((*hdr_0).type_0 == 0x65637373 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_stage_t_magic\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1306 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name_0,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*hdr_0).type_0 == 0x65637373 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637373)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1306 as ::core::ffi::c_uint,
                b"_Bool flecs_commands_flush(ecs_world_t *, ecs_stage_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut commands: *mut ecs_commands_t = (*stage).cmd;
    if ecs_vec_count(&raw mut (*commands).queue) == 0 {
        return false_0 != 0;
    }
    flecs_check_exclusive_world_access_write(world);
    let mut dst_stage: *mut ecs_stage_t = *(*world)
        .stages
        .offset(0 as ::core::ffi::c_int as isize);
    let mut root: *mut ecs_commands_t = commands;
    let mut queue: *mut ecs_vec_t = ::core::ptr::null_mut::<ecs_vec_t>();
    let mut cmds: *mut ecs_cmd_t = ::core::ptr::null_mut::<ecs_cmd_t>();
    let mut i: int32_t = 0;
    let mut count: int32_t = 0;
    let mut diff: ecs_table_diff_builder_t = ecs_table_diff_builder_t {
        added: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        removed: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    let mut set_ids: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    let mut diff_builder_used: bool = false_0 != 0;
    '_enter: loop {
        queue = &raw mut (*commands).queue;
        flecs_commands_begin(world, stage);
        if dst_stage != stage {
            flecs_commands_begin(world, dst_stage);
        }
        if (*world).on_commands_active.is_some() {
            (*world)
                .on_commands_active
                .expect(
                    "non-null function pointer",
                )(stage, queue, (*world).on_commands_ctx_active);
        }
        cmds = ecs_vec_first(queue) as *mut ecs_cmd_t;
        count = ecs_vec_count(queue);
        i = 0 as ::core::ffi::c_int as int32_t;
        loop {
            if i < count {
                cmd = cmds.offset(i as isize) as *mut ecs_cmd_t;
                if (*cmd).kind as ::core::ffi::c_uint
                    == EcsCmdSkip as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*cmd).is._1.value.is_null()
                {
                    if !(*cmd).entry.is_null() {
                        (*(*cmd).entry).first = -(1 as ::core::ffi::c_int) as int32_t;
                    }
                    (*world).info.cmd.discard_count += 1;
                } else {
                    e = (*cmd).entity;
                    is_alive = flecs_entity_index_is_alive(
                        &raw mut (*world).store.entity_index,
                        e as uint64_t,
                    );
                    if (*cmd).next_for_entity < 0 as int32_t {
                        diff.added_flags = 0 as ecs_flags32_t;
                        diff.removed_flags = 0 as ecs_flags32_t;
                        if is_alive {
                            if !diff_builder_used {
                                flecs_table_diff_builder_init(world, &raw mut diff);
                                ecs_vec_init_w_dbg_info(
                                    &raw mut (*world).allocator,
                                    &raw mut set_ids,
                                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
                                    0 as int32_t,
                                    b"vec<ecs_id_t>\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                diff_builder_used = true_0 != 0;
                            }
                            flecs_cmd_batch_for_entity(
                                world,
                                &raw mut diff,
                                &raw mut set_ids,
                                e,
                                cmds,
                                i,
                            );
                            is_alive = flecs_entity_index_is_alive(
                                &raw mut (*world).store.entity_index,
                                e as uint64_t,
                            );
                        } else {
                            (*world).info.cmd.discard_count += 1;
                        }
                    }
                    if !(*cmd).entry.is_null() {
                        (*(*cmd).entry).first = -(1 as ::core::ffi::c_int) as int32_t;
                    }
                    kind = (*cmd).kind;
                    if kind as ::core::ffi::c_uint
                        != EcsCmdPath as ::core::ffi::c_int as ::core::ffi::c_uint
                        && (kind as ::core::ffi::c_uint
                            == EcsCmdSkip as ::core::ffi::c_int as ::core::ffi::c_uint
                            || e != 0 && !is_alive)
                    {
                        (*world).info.cmd.discard_count += 1;
                        flecs_discard_cmd(world, cmd);
                    } else {
                        id = (*cmd).id;
                        if (kind as ::core::ffi::c_uint
                            == EcsCmdSet as ::core::ffi::c_int as ::core::ffi::c_uint
                            || kind as ::core::ffi::c_uint
                                == EcsCmdEnsure as ::core::ffi::c_int as ::core::ffi::c_uint
                            || kind as ::core::ffi::c_uint
                                == EcsCmdEmplace as ::core::ffi::c_int
                                    as ::core::ffi::c_uint)
                            && !flecs_cmd_parent_is_alive(world, cmd)
                        {
                            (*world).info.cmd.discard_count += 1;
                            flecs_discard_cmd(world, cmd);
                            ecs_delete(world, e);
                        } else {
                            match kind as ::core::ffi::c_uint {
                                2 => {
                                    if !(id != 0 as ecs_id_t) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/commands.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1395 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_3: {
                                        if id != 0 as ecs_id_t {} else {
                                            __assert_fail(
                                                b"id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/commands.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1395 as ::core::ffi::c_uint,
                                                b"_Bool flecs_commands_flush(ecs_world_t *, ecs_stage_t *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
                                        let mut r: *mut ecs_record_t = flecs_entities_get(world, e);
                                        if *(*(*r).table).component_map.offset(id as isize) != 0 {
                                            (*world).info.cmd.add_count += 1;
                                            current_block = 355541881813056170;
                                        } else {
                                            current_block = 7330218953828964527;
                                        }
                                    } else {
                                        current_block = 7330218953828964527;
                                    }
                                    match current_block {
                                        355541881813056170 => {}
                                        _ => {
                                            if flecs_remove_invalid(world, id, &raw mut id) {
                                                if id != 0 {
                                                    (*world).info.cmd.add_count += 1;
                                                    flecs_add_id_now(world, e, id);
                                                } else {
                                                    (*world).info.cmd.discard_count += 1;
                                                }
                                            } else {
                                                (*world).info.cmd.discard_count += 1;
                                                ecs_delete(world, e);
                                            }
                                            current_block = 355541881813056170;
                                        }
                                    }
                                }
                                3 => {
                                    flecs_remove_id_now(world, e, id);
                                    (*world).info.cmd.remove_count += 1;
                                    current_block = 355541881813056170;
                                }
                                0 => {
                                    if flecs_entity_index_is_alive(
                                        &raw mut (*world).store.entity_index,
                                        id as uint64_t,
                                    ) {
                                        ecs_clone(
                                            world,
                                            e,
                                            id as ecs_entity_t,
                                            (*cmd).is._1.clone_value,
                                        );
                                        (*world).info.cmd.other_count += 1;
                                    } else {
                                        (*world).info.cmd.discard_count += 1;
                                    }
                                    current_block = 355541881813056170;
                                }
                                4 | 5 => {
                                    flecs_set_id_move(
                                        world,
                                        e,
                                        (*cmd).id,
                                        flecs_ito_(
                                            ::core::mem::size_of::<size_t>() as size_t,
                                            flecs_signed_size_t__ != 0,
                                            (*cmd).is._1.size < 0 as ecs_size_t,
                                            (*cmd).is._1.size as uint64_t,
                                            b"illegal conversion from value ((cmd->is._1.size)) to type size_t\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        ) as size_t,
                                        (*cmd).is._1.value,
                                        kind,
                                    );
                                    (*world).info.cmd.set_count += 1;
                                    current_block = 355541881813056170;
                                }
                                6 => {
                                    let mut is_new: bool = false;
                                    ecs_emplace_id(
                                        world,
                                        e,
                                        id,
                                        flecs_ito_(
                                            ::core::mem::size_of::<size_t>() as size_t,
                                            flecs_signed_size_t__ != 0,
                                            (*cmd).is._1.size < 0 as ecs_size_t,
                                            (*cmd).is._1.size as uint64_t,
                                            b"illegal conversion from value ((cmd->is._1.size)) to type size_t\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        ) as size_t,
                                        &raw mut is_new,
                                    );
                                    if !is_new {
                                        kind = EcsCmdEnsure;
                                    }
                                    flecs_set_id_move(
                                        world,
                                        e,
                                        (*cmd).id,
                                        flecs_ito_(
                                            ::core::mem::size_of::<size_t>() as size_t,
                                            flecs_signed_size_t__ != 0,
                                            (*cmd).is._1.size < 0 as ecs_size_t,
                                            (*cmd).is._1.size as uint64_t,
                                            b"illegal conversion from value ((cmd->is._1.size)) to type size_t\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        ) as size_t,
                                        (*cmd).is._1.value,
                                        kind,
                                    );
                                    (*world).info.cmd.ensure_count += 1;
                                    current_block = 355541881813056170;
                                }
                                7 | 8 => {
                                    flecs_set_id_move(
                                        world,
                                        e,
                                        (*cmd).id,
                                        flecs_ito_(
                                            ::core::mem::size_of::<size_t>() as size_t,
                                            flecs_signed_size_t__ != 0,
                                            (*cmd).is._1.size < 0 as ecs_size_t,
                                            (*cmd).is._1.size as uint64_t,
                                            b"illegal conversion from value ((cmd->is._1.size)) to type size_t\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        ) as size_t,
                                        (*cmd).is._1.value,
                                        kind,
                                    );
                                    (*world).info.cmd.ensure_count += 1;
                                    current_block = 355541881813056170;
                                }
                                9 => {
                                    flecs_modified_id_if(world, e, id, true_0 != 0);
                                    (*world).info.cmd.modified_count += 1;
                                    current_block = 355541881813056170;
                                }
                                10 => {
                                    flecs_modified_id_if(world, e, id, false_0 != 0);
                                    (*world).info.cmd.modified_count += 1;
                                    current_block = 355541881813056170;
                                }
                                11 => {
                                    flecs_add_id(world, e, id);
                                    flecs_modified_id_if(world, e, id, true_0 != 0);
                                    (*world).info.cmd.set_count += 1;
                                    current_block = 355541881813056170;
                                }
                                13 => {
                                    ecs_delete(world, e);
                                    (*world).info.cmd.delete_count += 1;
                                    current_block = 355541881813056170;
                                }
                                14 => {
                                    ecs_clear(world, e);
                                    (*world).info.cmd.clear_count += 1;
                                    current_block = 355541881813056170;
                                }
                                15 => {
                                    flecs_commands_begin(
                                        world,
                                        flecs_stage_from_readonly_world(world),
                                    );
                                    flecs_on_delete(
                                        world,
                                        id,
                                        e,
                                        false_0 != 0,
                                        (*cmd).is._1.force_delete,
                                    );
                                    flecs_commands_end(
                                        world,
                                        flecs_stage_from_readonly_world(world),
                                    );
                                    (*world).info.cmd.other_count += 1;
                                    current_block = 355541881813056170;
                                }
                                16 => {
                                    ecs_enable_id(world, e, id, true_0 != 0);
                                    (*world).info.cmd.other_count += 1;
                                    current_block = 355541881813056170;
                                }
                                17 => {
                                    ecs_enable_id(world, e, id, false_0 != 0);
                                    (*world).info.cmd.other_count += 1;
                                    current_block = 355541881813056170;
                                }
                                1 => {
                                    flecs_flush_bulk_new(world, cmd);
                                    (*world).info.cmd.other_count += 1;
                                    current_block = 1692714996949118757;
                                }
                                12 => {
                                    let mut keep_alive: bool = true_0 != 0;
                                    ecs_make_alive(world, e);
                                    if (*cmd).id != 0 {
                                        if ecs_is_alive(world, (*cmd).id as ecs_entity_t) {
                                            if ecs_get_parent(world, e) != (*cmd).id {
                                                ecs_add_id(
                                                    world,
                                                    e,
                                                    ECS_PAIR
                                                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                                                            .wrapping_add((*cmd).id as uint32_t as ecs_id_t),
                                                );
                                            }
                                        } else {
                                            ecs_delete(world, e);
                                            keep_alive = false_0 != 0;
                                        }
                                    }
                                    if keep_alive {
                                        ecs_set_name(
                                            world,
                                            e,
                                            (*cmd).is._1.value as *const ::core::ffi::c_char,
                                        );
                                    }
                                    ecs_os_api
                                        .free_
                                        .expect("non-null function pointer")((*cmd).is._1.value);
                                    (*cmd).is._1.value = NULL;
                                    (*world).info.cmd.other_count += 1;
                                    current_block = 355541881813056170;
                                }
                                18 => {
                                    let mut desc: *mut ecs_event_desc_t = (*cmd).is._1.value
                                        as *mut ecs_event_desc_t;
                                    if desc.is_null() {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"desc != NULL\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/commands.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1520 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_4: {
                                        if !desc.is_null() {} else {
                                            __assert_fail(
                                                b"desc != ((void*)0)\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/commands.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1520 as ::core::ffi::c_uint,
                                                b"_Bool flecs_commands_flush(ecs_world_t *, ecs_stage_t *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    ecs_emit(stage as *mut ecs_world_t, desc);
                                    flecs_free_cmd_event(world, desc);
                                    (*world).info.cmd.event_count += 1;
                                    current_block = 355541881813056170;
                                }
                                19 | _ => {
                                    current_block = 355541881813056170;
                                }
                            }
                            match current_block {
                                1692714996949118757 => {}
                                _ => {
                                    if !(*cmd).is._1.value.is_null() {
                                        flecs_stack_free((*cmd).is._1.value, (*cmd).is._1.size);
                                    }
                                }
                            }
                        }
                    }
                    if dst_stage != stage
                        && ecs_vec_count(&raw mut (*(*dst_stage).cmd).queue) != 0
                    {
                        flecs_commands_flush(world, dst_stage);
                    }
                    if ecs_vec_count(&raw mut (*(*stage).cmd).queue) != 0 {
                        break;
                    }
                }
                i += 1;
            } else {
                if dst_stage != stage {
                    flecs_commands_end(world, dst_stage);
                }
                (*stage).cmd = commands;
                flecs_stack_reset(&raw mut (*commands).stack);
                ecs_vec_clear(queue);
                (*commands).has_remove = false_0 != 0;
                if (*world).on_commands_active.is_some() {
                    (*world)
                        .on_commands_active
                        .expect(
                            "non-null function pointer",
                        )(
                        stage,
                        ::core::ptr::null::<ecs_vec_t>(),
                        (*world).on_commands_ctx_active,
                    );
                }
                if !(commands != root) {
                    break '_enter;
                }
                commands = (*commands).prev as *mut ecs_commands_t;
                queue = &raw mut (*commands).queue;
                cmds = ecs_vec_first(queue) as *mut ecs_cmd_t;
                count = ecs_vec_count(queue);
                i = (*commands).cursor;
            }
        }
        (*commands).cursor = i + 1 as int32_t;
        commands = (*stage).cmd;
    }
    if diff_builder_used {
        flecs_table_diff_builder_fini(world, &raw mut diff);
        ecs_vec_fini(
            &raw mut (*world).allocator,
            &raw mut set_ids,
            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        );
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_commands_end(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
) -> bool {
    let mut cmd: *mut ecs_commands_t = (*stage).cmd;
    if (*cmd).prev.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cmd->prev != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1582 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*cmd).prev.is_null() {} else {
            __assert_fail(
                b"cmd->prev != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1582 as ::core::ffi::c_uint,
                b"_Bool flecs_commands_end(ecs_world_t *, ecs_stage_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_vec_count(&raw mut (*cmd).queue) != 0 {
        flecs_commands_flush(world, stage);
    }
    (*stage).cmd = (*cmd).prev as *mut ecs_commands_t;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_defer_purge(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1595 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1595 as ::core::ffi::c_uint,
                b"_Bool flecs_defer_purge(ecs_world_t *, ecs_stage_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if stage.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"stage != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1596 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !stage.is_null() {} else {
            __assert_fail(
                b"stage != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1596 as ::core::ffi::c_uint,
                b"_Bool flecs_defer_purge(ecs_world_t *, ecs_stage_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut commands: ecs_vec_t = (*(*stage).cmd).queue;
    if ecs_vec_count(&raw mut commands) != 0 {
        let mut cmds: *mut ecs_cmd_t = ecs_vec_first(&raw mut commands)
            as *mut ecs_cmd_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw mut commands);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            flecs_discard_cmd(world, cmds.offset(i as isize) as *mut ecs_cmd_t);
            i += 1;
        }
        ecs_vec_fini(
            &raw mut (*stage).allocator,
            &raw mut (*(*stage).cmd).queue,
            ::core::mem::size_of::<ecs_cmd_t>() as ecs_size_t,
        );
        ecs_vec_clear(&raw mut commands);
        flecs_stack_reset(&raw mut (*(*stage).cmd).stack);
        flecs_sparse_clear(&raw mut (*(*stage).cmd).entries);
        (*(*stage).cmd).entry.first = -(1 as ::core::ffi::c_int) as int32_t;
        (*(*stage).cmd).second_entry.first = -(1 as ::core::ffi::c_int) as int32_t;
        (*(*stage).cmd).last_entity = 0 as ecs_entity_t;
        (*(*stage).cmd).has_remove = false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_commands_init(
    mut stage: *mut ecs_stage_t,
    mut cmd: *mut ecs_commands_t,
) {
    (*cmd).entity = 0 as ecs_entity_t;
    (*cmd).entry.first = -(1 as ::core::ffi::c_int) as int32_t;
    (*cmd).second_entity = 0 as ecs_entity_t;
    (*cmd).second_entry.first = -(1 as ::core::ffi::c_int) as int32_t;
    (*cmd).last_entity = 0 as ecs_entity_t;
    (*cmd).has_remove = false_0 != 0;
    flecs_stack_init(&raw mut (*cmd).stack);
    ecs_vec_init_w_dbg_info(
        &raw mut (*stage).allocator,
        &raw mut (*cmd).queue,
        ::core::mem::size_of::<ecs_cmd_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_cmd_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_sparse_init(
        &raw mut (*cmd).entries,
        &raw mut (*stage).allocator,
        &raw mut (*stage).allocators.cmd_entry_chunk,
        ::core::mem::size_of::<ecs_cmd_entry_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_commands_fini(
    mut stage: *mut ecs_stage_t,
    mut cmd: *mut ecs_commands_t,
) {
    if !(ecs_vec_count(&raw mut (*cmd).queue) == 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_vec_count(&cmd->queue) == 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1645 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_vec_count(&raw mut (*cmd).queue) == 0 as int32_t {} else {
            __assert_fail(
                b"ecs_vec_count(&cmd->queue) == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1645 as ::core::ffi::c_uint,
                b"void flecs_commands_fini(ecs_stage_t *, ecs_commands_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_stack_fini(&raw mut (*cmd).stack);
    ecs_vec_fini(
        &raw mut (*stage).allocator,
        &raw mut (*cmd).queue,
        ::core::mem::size_of::<ecs_cmd_t>() as ecs_size_t,
    );
    flecs_sparse_fini(&raw mut (*cmd).entries);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_commands_reset_entries(
    mut stage: *mut ecs_stage_t,
    mut cmd: *mut ecs_commands_t,
) {
    if !(ecs_vec_count(&raw mut (*cmd).queue) == 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_vec_count(&cmd->queue) == 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1656 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_vec_count(&raw mut (*cmd).queue) == 0 as int32_t {} else {
            __assert_fail(
                b"ecs_vec_count(&cmd->queue) == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/commands.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1656 as ::core::ffi::c_uint,
                b"void flecs_commands_reset_entries(ecs_stage_t *, ecs_commands_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_sparse_fini(&raw mut (*cmd).entries);
    flecs_sparse_init(
        &raw mut (*cmd).entries,
        &raw mut (*stage).allocator,
        &raw mut (*stage).allocators.cmd_entry_chunk,
        ::core::mem::size_of::<ecs_cmd_entry_t>() as ecs_size_t,
    );
    (*cmd).entry.first = -(1 as ::core::ffi::c_int) as int32_t;
    (*cmd).second_entry.first = -(1 as ::core::ffi::c_int) as int32_t;
    (*cmd).last_entity = 0 as ecs_entity_t;
}

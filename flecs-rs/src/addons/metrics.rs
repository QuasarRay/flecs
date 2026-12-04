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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_ensure(map: *mut ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_default_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_to_snake_case(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_ensure(
        world: *mut ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsOnAdd: ecs_entity_t;
    static EcsOnRemove: ecs_entity_t;
    static EcsOnSet: ecs_entity_t;
    static EcsMonitor: ecs_entity_t;
    static EcsPreStore: ecs_entity_t;
    fn ecs_new(world: *mut ecs_world_t) -> ecs_entity_t;
    fn ecs_new_w_id(world: *mut ecs_world_t, component: ecs_id_t) -> ecs_entity_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_ensure_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_ref_init_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> ecs_ref_t;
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
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_parent(world: *const ecs_world_t, entity: ecs_entity_t) -> ecs_entity_t;
    fn ecs_count_id(world: *const ecs_world_t, entity: ecs_id_t) -> int32_t;
    fn ecs_get_name(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_set_name(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_set_scope(world: *mut ecs_world_t, scope: ecs_entity_t) -> ecs_entity_t;
    fn ecs_set_name_prefix(
        world: *mut ecs_world_t,
        prefix: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn ecs_component_init(
        world: *mut ecs_world_t,
        desc: *const ecs_component_desc_t,
    ) -> ecs_entity_t;
    fn ecs_set_hooks_id(
        world: *mut ecs_world_t,
        component: ecs_entity_t,
        hooks: *const ecs_type_hooks_t,
    );
    fn ecs_get_typeid(world: *const ecs_world_t, component: ecs_id_t) -> ecs_entity_t;
    fn ecs_id_is_pair(component: ecs_id_t) -> bool;
    fn ecs_children(world: *const ecs_world_t, parent: ecs_entity_t) -> ecs_iter_t;
    fn ecs_children_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_observer_init(
        world: *mut ecs_world_t,
        desc: *const ecs_observer_desc_t,
    ) -> ecs_entity_t;
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_field_id(it: *const ecs_iter_t, index: int8_t) -> ecs_id_t;
    fn ecs_table_get_column(
        table: *const ecs_table_t,
        index: int32_t,
        offset: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_search(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
        component_out: *mut ecs_id_t,
    ) -> int32_t;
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
    static EcsOneOf: ecs_entity_t;
    fn FlecsPipelineImport(world: *mut ecs_world_t);
    fn ecs_system_init(
        world: *mut ecs_world_t,
        desc: *const ecs_system_desc_t,
    ) -> ecs_entity_t;
    static mut EcsSeconds: ecs_entity_t;
    fn FlecsUnitsImport(world: *mut ecs_world_t);
    fn ecs_doc_set_name(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    );
    fn ecs_doc_set_brief(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        description: *const ::core::ffi::c_char,
    );
    static FLECS_IDEcsTypeID_: ecs_entity_t;
    static FLECS_IDEcsPrimitiveID_: ecs_entity_t;
    static FLECS_IDEcsMemberID_: ecs_entity_t;
    static FLECS_IDecs_f64_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    fn ecs_meta_cursor(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ecs_meta_cursor_t;
    fn ecs_meta_get_ptr(cursor: *mut ecs_meta_cursor_t) -> *mut ::core::ffi::c_void;
    fn ecs_meta_dotmember(
        cursor: *mut ecs_meta_cursor_t,
        name: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ecs_meta_push(cursor: *mut ecs_meta_cursor_t) -> ::core::ffi::c_int;
    fn ecs_meta_get_type(cursor: *const ecs_meta_cursor_t) -> ecs_entity_t;
    fn ecs_meta_get_member_id(cursor: *const ecs_meta_cursor_t) -> ecs_entity_t;
    fn ecs_meta_ptr_to_float(
        type_kind: ecs_primitive_kind_t,
        ptr: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_double;
    fn ecs_struct_init(
        world: *mut ecs_world_t,
        desc: *const ecs_struct_desc_t,
    ) -> ecs_entity_t;
    fn FlecsMetaImport(world: *mut ecs_world_t);
    fn ecs_import_c(
        world: *mut ecs_world_t,
        module: ecs_module_action_t,
        module_name_c: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_module_init(
        world: *mut ecs_world_t,
        c_name: *const ::core::ffi::c_char,
        desc: *const ecs_component_desc_t,
    ) -> ecs_entity_t;
    fn flecs_component_first_next(
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_get_oneof(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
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
pub type ecs_run_action_t = Option<unsafe extern "C" fn(*mut ecs_iter_t) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_record_t {
    pub table: *mut ecs_table_t,
    pub row: uint32_t,
    pub dense: int32_t,
}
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
pub type ecs_module_action_t = Option<unsafe extern "C" fn(*mut ecs_world_t) -> ()>;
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
pub struct EcsMetricValue {
    pub value: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricSource {
    pub entity: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_metric_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub member: ecs_entity_t,
    pub dotmember: *const ::core::ffi::c_char,
    pub id: ecs_id_t,
    pub targets: bool,
    pub kind: ecs_entity_t,
    pub brief: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricId {
    pub ctx: *mut ecs_id_metric_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_id_metric_ctx_t {
    pub metric: ecs_metric_ctx_t,
    pub cr: *mut ecs_component_record_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_metric_ctx_t {
    pub metric: ecs_entity_t,
    pub kind: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricIdInstance {
    pub r: *mut ecs_record_t,
    pub ctx: *mut ecs_id_metric_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricCountIds {
    pub id: ecs_id_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricOneOf {
    pub ctx: *mut ecs_oneof_metric_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_oneof_metric_ctx_t {
    pub metric: ecs_metric_ctx_t,
    pub cr: *mut ecs_component_record_t,
    pub size: ecs_size_t,
    pub target_offset: ecs_map_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricOneOfInstance {
    pub r: *mut ecs_record_t,
    pub ctx: *mut ecs_oneof_metric_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMember {
    pub type_0: ecs_entity_t,
    pub count: int32_t,
    pub unit: ecs_entity_t,
    pub offset: int32_t,
    pub use_offset: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricCountTargets {
    pub ctx: *mut ecs_count_targets_metric_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_count_targets_metric_ctx_t {
    pub metric: ecs_metric_ctx_t,
    pub cr: *mut ecs_component_record_t,
    pub targets: ecs_map_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricMember {
    pub ctx: *mut ecs_member_metric_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_member_metric_ctx_t {
    pub metric: ecs_metric_ctx_t,
    pub type_kind: ecs_primitive_kind_t,
    pub offset: uint16_t,
}
pub type ecs_primitive_kind_t = ::core::ffi::c_uint;
pub const EcsPrimitiveKindLast: ecs_primitive_kind_t = 18;
pub const EcsId: ecs_primitive_kind_t = 18;
pub const EcsEntity: ecs_primitive_kind_t = 17;
pub const EcsString: ecs_primitive_kind_t = 16;
pub const EcsIPtr: ecs_primitive_kind_t = 15;
pub const EcsUPtr: ecs_primitive_kind_t = 14;
pub const EcsF64: ecs_primitive_kind_t = 13;
pub const EcsF32: ecs_primitive_kind_t = 12;
pub const EcsI64: ecs_primitive_kind_t = 11;
pub const EcsI32: ecs_primitive_kind_t = 10;
pub const EcsI16: ecs_primitive_kind_t = 9;
pub const EcsI8: ecs_primitive_kind_t = 8;
pub const EcsU64: ecs_primitive_kind_t = 7;
pub const EcsU32: ecs_primitive_kind_t = 6;
pub const EcsU16: ecs_primitive_kind_t = 5;
pub const EcsU8: ecs_primitive_kind_t = 4;
pub const EcsByte: ecs_primitive_kind_t = 3;
pub const EcsChar: ecs_primitive_kind_t = 2;
pub const EcsBool: ecs_primitive_kind_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsMetricMemberInstance {
    pub ref_0: ecs_ref_t,
    pub id: ecs_id_t,
    pub ctx: *mut ecs_member_metric_ctx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPrimitive {
    pub kind: ecs_primitive_kind_t,
}
pub const EcsStructType: ecs_type_kind_t = 3;
pub type ecs_type_kind_t = ::core::ffi::c_uint;
pub const EcsTypeKindLast: ecs_type_kind_t = 8;
pub const EcsValueType: ecs_type_kind_t = 8;
pub const EcsMapType: ecs_type_kind_t = 7;
pub const EcsOpaqueType: ecs_type_kind_t = 6;
pub const EcsVectorType: ecs_type_kind_t = 5;
pub const EcsArrayType: ecs_type_kind_t = 4;
pub const EcsEnumType: ecs_type_kind_t = 2;
pub const EcsBitmaskType: ecs_type_kind_t = 1;
pub const EcsPrimitiveType: ecs_type_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsType {
    pub kind: ecs_type_kind_t,
    pub existing: bool,
    pub partial: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_meta_cursor_t {
    pub world: *const ecs_world_t,
    pub scope: [ecs_meta_scope_t; 32],
    pub depth: int16_t,
    pub valid: bool,
    pub is_primitive_scope: bool,
    pub lookup_action: Option<
        unsafe extern "C" fn(
            *mut ecs_world_t,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_void,
        ) -> ecs_entity_t,
    >,
    pub lookup_ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_meta_scope_t {
    pub type_0: ecs_entity_t,
    pub ops: *mut ecs_meta_op_t,
    pub ops_count: int16_t,
    pub ops_cur: int16_t,
    pub prev_depth: int16_t,
    pub ptr: *mut ::core::ffi::c_void,
    pub opaque: *const EcsOpaque,
    pub members: *mut ecs_hashmap_t,
    pub is_collection: bool,
    pub is_map: bool,
    pub is_value: bool,
    pub is_empty_scope: bool,
    pub is_moved_scope: bool,
    pub elem: int32_t,
    pub elem_count: int32_t,
}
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
pub type ecs_meta_serialize_element_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
        size_t,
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
pub type ecs_meta_serialize_member_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_meta_serialize_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
    pub is: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub members: *mut ecs_hashmap_t,
    pub constants: *mut ecs_map_t,
    pub opaque: ecs_meta_serialize_t,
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
pub struct ecs_struct_desc_t {
    pub entity: ecs_entity_t,
    pub members: [ecs_member_t; 32],
    pub create_member_entities: bool,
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const flecs_signed_uint16_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_uintptr_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_ecs_size_t__: ::core::ffi::c_int = true_0;
#[no_mangle]
pub static mut FLECS_IDFlecsMetricsID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsMetricInstance: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsMetricInstanceID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsMetricValueID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsMetricSourceID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsMetricID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsMetric: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsCounter: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsCounterID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsCounterIncrementID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsCounterIncrement: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsCounterId: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsCounterIdID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsGaugeID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsGauge: ecs_entity_t = 0;
static mut FLECS_IDEcsMetricMemberID_: ecs_entity_t = 0;
static mut FLECS_IDEcsMetricIdID_: ecs_entity_t = 0;
static mut FLECS_IDEcsMetricOneOfID_: ecs_entity_t = 0;
static mut FLECS_IDEcsMetricCountIdsID_: ecs_entity_t = 0;
static mut FLECS_IDEcsMetricCountTargetsID_: ecs_entity_t = 0;
static mut FLECS_IDEcsMetricMemberInstanceID_: ecs_entity_t = 0;
static mut FLECS_IDEcsMetricIdInstanceID_: ecs_entity_t = 0;
static mut FLECS_IDEcsMetricOneOfInstanceID_: ecs_entity_t = 0;
unsafe extern "C" fn EcsMetricMember_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsMetricMember = (_ptr as *mut EcsMetricMember)
            .offset(i as isize) as *mut EcsMetricMember;
        ecs_os_api
            .free_
            .expect("non-null function pointer")((*ptr).ctx as *mut ::core::ffi::c_void);
        i += 1;
    }
}
unsafe extern "C" fn EcsMetricMember_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsMetricMember = (_dst_ptr as *mut EcsMetricMember)
            .offset(i as isize) as *mut EcsMetricMember;
        let mut src: *mut EcsMetricMember = (_src_ptr as *mut EcsMetricMember)
            .offset(i as isize) as *mut EcsMetricMember;
        *dst = *src;
        (*src).ctx = ::core::ptr::null_mut::<ecs_member_metric_ctx_t>();
        i += 1;
    }
}
unsafe extern "C" fn EcsMetricId_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsMetricId = (_ptr as *mut EcsMetricId).offset(i as isize)
            as *mut EcsMetricId;
        ecs_os_api
            .free_
            .expect("non-null function pointer")((*ptr).ctx as *mut ::core::ffi::c_void);
        i += 1;
    }
}
unsafe extern "C" fn EcsMetricId_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsMetricId = (_dst_ptr as *mut EcsMetricId).offset(i as isize)
            as *mut EcsMetricId;
        let mut src: *mut EcsMetricId = (_src_ptr as *mut EcsMetricId).offset(i as isize)
            as *mut EcsMetricId;
        *dst = *src;
        (*src).ctx = ::core::ptr::null_mut::<ecs_id_metric_ctx_t>();
        i += 1;
    }
}
unsafe extern "C" fn EcsMetricOneOf_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsMetricOneOf = (_ptr as *mut EcsMetricOneOf)
            .offset(i as isize) as *mut EcsMetricOneOf;
        if !(*ptr).ctx.is_null() {
            ecs_map_fini(&raw mut (*(*ptr).ctx).target_offset);
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )((*ptr).ctx as *mut ::core::ffi::c_void);
        }
        i += 1;
    }
}
unsafe extern "C" fn EcsMetricOneOf_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsMetricOneOf = (_dst_ptr as *mut EcsMetricOneOf)
            .offset(i as isize) as *mut EcsMetricOneOf;
        let mut src: *mut EcsMetricOneOf = (_src_ptr as *mut EcsMetricOneOf)
            .offset(i as isize) as *mut EcsMetricOneOf;
        *dst = *src;
        (*src).ctx = ::core::ptr::null_mut::<ecs_oneof_metric_ctx_t>();
        i += 1;
    }
}
unsafe extern "C" fn EcsMetricCountTargets_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsMetricCountTargets = (_ptr as *mut EcsMetricCountTargets)
            .offset(i as isize) as *mut EcsMetricCountTargets;
        if !(*ptr).ctx.is_null() {
            ecs_map_fini(&raw mut (*(*ptr).ctx).targets);
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )((*ptr).ctx as *mut ::core::ffi::c_void);
        }
        i += 1;
    }
}
unsafe extern "C" fn EcsMetricCountTargets_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsMetricCountTargets = (_dst_ptr
            as *mut EcsMetricCountTargets)
            .offset(i as isize) as *mut EcsMetricCountTargets;
        let mut src: *mut EcsMetricCountTargets = (_src_ptr
            as *mut EcsMetricCountTargets)
            .offset(i as isize) as *mut EcsMetricCountTargets;
        *dst = *src;
        (*src).ctx = ::core::ptr::null_mut::<ecs_count_targets_metric_ctx_t>();
        i += 1;
    }
}
unsafe extern "C" fn flecs_metrics_on_member_metric(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut ctx: *mut ecs_member_metric_ctx_t = (*it).ctx
        as *mut ecs_member_metric_ctx_t;
    let mut id: ecs_id_t = ecs_field_id(it, 0 as int8_t);
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut e: ecs_entity_t = *(*it).entities.offset(i as isize);
        let mut m: ecs_entity_t = ecs_new_w_id(
            world,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add((*ctx).metric.metric as uint32_t as ecs_id_t),
        );
        let mut src: *mut EcsMetricMemberInstance = ecs_emplace_id(
            world,
            m,
            FLECS_IDEcsMetricMemberInstanceID_ as ecs_id_t,
            ::core::mem::size_of::<EcsMetricMemberInstance>() as size_t,
            ::core::ptr::null_mut::<bool>(),
        ) as *mut EcsMetricMemberInstance;
        (*src).ref_0 = ecs_ref_init_id(world, e, id);
        (*src).id = id;
        (*src).ctx = ctx;
        ecs_modified_id(world, m, FLECS_IDEcsMetricMemberInstanceID_ as ecs_id_t);
        let mut fresh14: EcsMetricValue = EcsMetricValue {
            value: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
        };
        ecs_set_id(
            world,
            m,
            FLECS_IDEcsMetricValueID_ as ecs_id_t,
            ::core::mem::size_of::<EcsMetricValue>() as size_t,
            &raw mut fresh14 as *const ::core::ffi::c_void,
        );
        let mut fresh15: EcsMetricSource = EcsMetricSource { entity: e };
        ecs_set_id(
            world,
            m,
            FLECS_IDEcsMetricSourceID_ as ecs_id_t,
            ::core::mem::size_of::<EcsMetricSource>() as size_t,
            &raw mut fresh15 as *const ::core::ffi::c_void,
        );
        ecs_add_id(world, m, FLECS_IDEcsMetricInstanceID_ as ecs_id_t);
        ecs_add_id(
            world,
            m,
            ECS_PAIR
                | (EcsMetric << 32 as ::core::ffi::c_int)
                    .wrapping_add((*ctx).metric.kind as uint32_t as ecs_id_t),
        );
        i += 1;
    }
}
unsafe extern "C" fn flecs_metrics_on_id_metric(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut ctx: *mut ecs_id_metric_ctx_t = (*it).ctx as *mut ecs_id_metric_ctx_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut e: ecs_entity_t = *(*it).entities.offset(i as isize);
        let mut m: ecs_entity_t = ecs_new_w_id(
            world,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add((*ctx).metric.metric as uint32_t as ecs_id_t),
        );
        let mut src: *mut EcsMetricIdInstance = ecs_emplace_id(
            world,
            m,
            FLECS_IDEcsMetricIdInstanceID_ as ecs_id_t,
            ::core::mem::size_of::<EcsMetricIdInstance>() as size_t,
            ::core::ptr::null_mut::<bool>(),
        ) as *mut EcsMetricIdInstance;
        (*src).r = flecs_entities_get((*it).world, e);
        (*src).ctx = ctx;
        ecs_modified_id(world, m, FLECS_IDEcsMetricIdInstanceID_ as ecs_id_t);
        let mut fresh2: EcsMetricValue = EcsMetricValue {
            value: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
        };
        ecs_set_id(
            world,
            m,
            FLECS_IDEcsMetricValueID_ as ecs_id_t,
            ::core::mem::size_of::<EcsMetricValue>() as size_t,
            &raw mut fresh2 as *const ::core::ffi::c_void,
        );
        let mut fresh3: EcsMetricSource = EcsMetricSource { entity: e };
        ecs_set_id(
            world,
            m,
            FLECS_IDEcsMetricSourceID_ as ecs_id_t,
            ::core::mem::size_of::<EcsMetricSource>() as size_t,
            &raw mut fresh3 as *const ::core::ffi::c_void,
        );
        ecs_add_id(world, m, FLECS_IDEcsMetricInstanceID_ as ecs_id_t);
        ecs_add_id(
            world,
            m,
            ECS_PAIR
                | (EcsMetric << 32 as ::core::ffi::c_int)
                    .wrapping_add((*ctx).metric.kind as uint32_t as ecs_id_t),
        );
        i += 1;
    }
}
unsafe extern "C" fn flecs_metrics_on_oneof_metric(mut it: *mut ecs_iter_t) {
    if (*it).event == EcsOnRemove {
        return;
    }
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut ctx: *mut ecs_oneof_metric_ctx_t = (*it).ctx as *mut ecs_oneof_metric_ctx_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut e: ecs_entity_t = *(*it).entities.offset(i as isize);
        let mut m: ecs_entity_t = ecs_new_w_id(
            world,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add((*ctx).metric.metric as uint32_t as ecs_id_t),
        );
        let mut src: *mut EcsMetricOneOfInstance = ecs_emplace_id(
            world,
            m,
            FLECS_IDEcsMetricOneOfInstanceID_ as ecs_id_t,
            ::core::mem::size_of::<EcsMetricOneOfInstance>() as size_t,
            ::core::ptr::null_mut::<bool>(),
        ) as *mut EcsMetricOneOfInstance;
        (*src).r = flecs_entities_get((*it).world, e);
        (*src).ctx = ctx;
        ecs_modified_id(world, m, FLECS_IDEcsMetricOneOfInstanceID_ as ecs_id_t);
        ecs_add_id(
            world,
            m,
            ECS_PAIR
                | ((*ctx).metric.metric << 32 as ::core::ffi::c_int)
                    .wrapping_add(FLECS_IDEcsMetricValueID_ as uint32_t as ecs_id_t),
        );
        let mut fresh10: EcsMetricSource = EcsMetricSource { entity: e };
        ecs_set_id(
            world,
            m,
            FLECS_IDEcsMetricSourceID_ as ecs_id_t,
            ::core::mem::size_of::<EcsMetricSource>() as size_t,
            &raw mut fresh10 as *const ::core::ffi::c_void,
        );
        ecs_add_id(world, m, FLECS_IDEcsMetricInstanceID_ as ecs_id_t);
        ecs_add_id(
            world,
            m,
            ECS_PAIR
                | (EcsMetric << 32 as ::core::ffi::c_int)
                    .wrapping_add((*ctx).metric.kind as uint32_t as ecs_id_t),
        );
        i += 1;
    }
}
unsafe extern "C" fn SetMetricDocName(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut src: *mut EcsMetricSource = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricSource>() as size_t,
        0 as int8_t,
    ) as *mut EcsMetricSource;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut src_e: ecs_entity_t = (*src.offset(i as isize)).entity;
        let mut name: *const ::core::ffi::c_char = ecs_get_name(world, src_e);
        if !name.is_null() {
            ecs_doc_set_name(world, *(*it).entities.offset(i as isize), name);
        }
        i += 1;
    }
}
unsafe extern "C" fn ClearMetricInstance(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut src: *mut EcsMetricSource = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricSource>() as size_t,
        0 as int8_t,
    ) as *mut EcsMetricSource;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut src_e: ecs_entity_t = (*src.offset(i as isize)).entity;
        if !ecs_is_alive(world, src_e) {
            ecs_delete(world, *(*it).entities.offset(i as isize));
        }
        i += 1;
    }
}
unsafe extern "C" fn UpdateMemberInstance(mut it: *mut ecs_iter_t, mut counter: bool) {
    let mut m: *mut EcsMetricValue = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricValue>() as size_t,
        0 as int8_t,
    ) as *mut EcsMetricValue;
    let mut mi: *mut EcsMetricMemberInstance = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricMemberInstance>() as size_t,
        1 as int8_t,
    ) as *mut EcsMetricMemberInstance;
    let mut dt: ::core::ffi::c_float = (*it).delta_time;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut ctx: *mut ecs_member_metric_ctx_t = (*mi.offset(i as isize)).ctx;
        let mut ref_0: *mut ecs_ref_t = &raw mut (*mi.offset(i as isize)).ref_0;
        if !((*ref_0).entity == 0) {
            let mut ptr: *const ::core::ffi::c_void = ecs_ref_get_id(
                (*it).world,
                ref_0,
                (*mi.offset(i as isize)).id,
            );
            if !ptr.is_null() {
                ptr = (ptr as uintptr_t).wrapping_add((*ctx).offset as uintptr_t)
                    as *mut ::core::ffi::c_void;
                if !counter {
                    (*m.offset(i as isize)).value = ecs_meta_ptr_to_float(
                        (*ctx).type_kind,
                        ptr,
                    );
                } else {
                    (*m.offset(i as isize)).value
                        += ecs_meta_ptr_to_float((*ctx).type_kind, ptr)
                            * dt as ::core::ffi::c_double;
                }
            } else {
                ecs_delete((*it).stage, *(*it).entities.offset(i as isize));
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn UpdateGaugeMemberInstance(mut it: *mut ecs_iter_t) {
    UpdateMemberInstance(it, false_0 != 0);
}
unsafe extern "C" fn UpdateCounterMemberInstance(mut it: *mut ecs_iter_t) {
    UpdateMemberInstance(it, false_0 != 0);
}
unsafe extern "C" fn UpdateCounterIncrementMemberInstance(mut it: *mut ecs_iter_t) {
    UpdateMemberInstance(it, true_0 != 0);
}
unsafe extern "C" fn UpdateIdInstance(mut it: *mut ecs_iter_t, mut counter: bool) {
    let mut m: *mut EcsMetricValue = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricValue>() as size_t,
        0 as int8_t,
    ) as *mut EcsMetricValue;
    let mut mi: *mut EcsMetricIdInstance = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricIdInstance>() as size_t,
        1 as int8_t,
    ) as *mut EcsMetricIdInstance;
    let mut dt: ::core::ffi::c_float = (*it).delta_time;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut r: *mut ecs_record_t = (*mi.offset(i as isize)).r;
        if !r.is_null() {
            let mut table: *mut ecs_table_t = (*r).table;
            if table.is_null() {
                ecs_delete((*it).stage, *(*it).entities.offset(i as isize));
            } else {
                let mut ctx: *mut ecs_id_metric_ctx_t = (*mi.offset(i as isize)).ctx;
                let mut cr: *mut ecs_component_record_t = (*ctx).cr;
                if ecs_search(
                    (*it).world,
                    table,
                    (*cr).id,
                    ::core::ptr::null_mut::<ecs_id_t>(),
                ) != -(1 as int32_t)
                {
                    if !counter {
                        (*m.offset(i as isize)).value = 1.0f64;
                    } else {
                        (*m.offset(i as isize)).value
                            += 1.0f64 * dt as ::core::ffi::c_double;
                    }
                } else {
                    ecs_delete((*it).stage, *(*it).entities.offset(i as isize));
                }
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn UpdateGaugeIdInstance(mut it: *mut ecs_iter_t) {
    UpdateIdInstance(it, false_0 != 0);
}
unsafe extern "C" fn UpdateCounterIdInstance(mut it: *mut ecs_iter_t) {
    UpdateIdInstance(it, true_0 != 0);
}
unsafe extern "C" fn UpdateOneOfInstance(mut it: *mut ecs_iter_t, mut counter: bool) {
    let mut table: *mut ecs_table_t = (*it).table;
    let mut m: *mut ::core::ffi::c_void = ecs_table_get_column(
        table,
        (**(*it).trs.offset(0 as ::core::ffi::c_int as isize)).column as int32_t,
        (*it).offset,
    );
    let mut mi: *mut EcsMetricOneOfInstance = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricOneOfInstance>() as size_t,
        1 as int8_t,
    ) as *mut EcsMetricOneOfInstance;
    let mut dt: ::core::ffi::c_float = (*it).delta_time;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut ctx: *mut ecs_oneof_metric_ctx_t = (*mi.offset(i as isize)).ctx;
        let mut r: *mut ecs_record_t = (*mi.offset(i as isize)).r;
        if !r.is_null() {
            let mut mtable: *mut ecs_table_t = (*r).table;
            let mut value: *mut ::core::ffi::c_double = (m as uintptr_t)
                .wrapping_add(((*ctx).size * i as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void as *mut ::core::ffi::c_double;
            if !counter {
                memset(
                    value as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    (*ctx).size as size_t,
                );
            }
            if mtable.is_null() {
                ecs_delete((*it).stage, *(*it).entities.offset(i as isize));
            } else {
                let mut cr: *mut ecs_component_record_t = (*ctx).cr;
                let mut id: ecs_id_t = 0;
                if ecs_search((*it).world, mtable, (*cr).id, &raw mut id)
                    == -(1 as int32_t)
                {
                    ecs_delete((*it).stage, *(*it).entities.offset(i as isize));
                } else {
                    let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
                    let mut offset: *mut uint64_t = ecs_map_get(
                        &raw mut (*ctx).target_offset,
                        tgt as ecs_map_key_t,
                    ) as *mut uint64_t;
                    if offset.is_null() {
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            375 as int32_t,
                            b"unexpected relationship target for metric\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    } else {
                        value = (value as uintptr_t).wrapping_add(*offset as uintptr_t)
                            as *mut ::core::ffi::c_void as *mut ::core::ffi::c_double;
                        if !counter {
                            *value = 1.0f64;
                        } else {
                            *value += 1.0f64 * dt as ::core::ffi::c_double;
                        }
                    }
                }
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn UpdateGaugeOneOfInstance(mut it: *mut ecs_iter_t) {
    UpdateOneOfInstance(it, false_0 != 0);
}
unsafe extern "C" fn UpdateCounterOneOfInstance(mut it: *mut ecs_iter_t) {
    UpdateOneOfInstance(it, true_0 != 0);
}
unsafe extern "C" fn UpdateCountTargets(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut m: *mut EcsMetricCountTargets = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricCountTargets>() as size_t,
        0 as int8_t,
    ) as *mut EcsMetricCountTargets;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut ctx: *mut ecs_count_targets_metric_ctx_t = (*m.offset(i as isize)).ctx;
        let mut cur: *mut ecs_component_record_t = (*ctx).cr;
        loop {
            cur = flecs_component_first_next(cur);
            if cur.is_null() {
                break;
            }
            let mut id: ecs_id_t = (*cur).id;
            let mut mi: *mut ecs_entity_t = ecs_map_ensure(
                &raw mut (*ctx).targets,
                id as ecs_map_key_t,
            ) as *mut ecs_entity_t;
            if *mi.offset(0 as ::core::ffi::c_int as isize) == 0 {
                *mi.offset(0 as ::core::ffi::c_int as isize) = ecs_new_w_id(
                    world,
                    ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add((*ctx).metric.metric as uint32_t as ecs_id_t),
                );
                let mut tgt: ecs_entity_t = ecs_get_alive(
                    world,
                    (*cur).id as uint32_t as ecs_entity_t,
                );
                let mut name: *const ::core::ffi::c_char = ecs_get_name(world, tgt);
                if !name.is_null() {
                    ecs_set_name(
                        world,
                        *mi.offset(0 as ::core::ffi::c_int as isize),
                        name,
                    );
                }
                let mut source: *mut EcsMetricSource = ecs_ensure_id(
                    world,
                    *mi.offset(0 as ::core::ffi::c_int as isize),
                    FLECS_IDEcsMetricSourceID_ as ecs_id_t,
                    ::core::mem::size_of::<EcsMetricSource>() as size_t,
                ) as *mut EcsMetricSource;
                (*source).entity = tgt;
            }
            let mut value: *mut EcsMetricValue = ecs_ensure_id(
                world,
                *mi.offset(0 as ::core::ffi::c_int as isize),
                FLECS_IDEcsMetricValueID_ as ecs_id_t,
                ::core::mem::size_of::<EcsMetricValue>() as size_t,
            ) as *mut EcsMetricValue;
            (*value).value
                += ecs_count_id(world, (*cur).id) as ::core::ffi::c_double
                    * (*it).delta_system_time as ::core::ffi::c_double;
        }
        i += 1;
    }
}
unsafe extern "C" fn UpdateCountIds(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut m: *mut EcsMetricCountIds = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricCountIds>() as size_t,
        0 as int8_t,
    ) as *mut EcsMetricCountIds;
    let mut v: *mut EcsMetricValue = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsMetricValue>() as size_t,
        1 as int8_t,
    ) as *mut EcsMetricValue;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*it).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        (*v.offset(i as isize)).value
            += ecs_count_id(world, (*m.offset(i as isize)).id) as ::core::ffi::c_double
                * (*it).delta_system_time as ::core::ffi::c_double;
        i += 1;
    }
}
unsafe extern "C" fn flecs_member_metric_init(
    mut world: *mut ecs_world_t,
    mut metric: ecs_entity_t,
    mut desc: *const ecs_metric_desc_t,
) -> ::core::ffi::c_int {
    let mut p: *const EcsPrimitive = ::core::ptr::null::<EcsPrimitive>();
    let mut mt: *const EcsType = ::core::ptr::null::<EcsType>();
    let mut ctx: *mut ecs_member_metric_ctx_t = ::core::ptr::null_mut::<
        ecs_member_metric_ctx_t,
    >();
    let mut current_block: u64;
    let mut type_0: ecs_entity_t = 0 as ecs_entity_t;
    let mut member_type: ecs_entity_t = 0 as ecs_entity_t;
    let mut member: ecs_entity_t = 0 as ecs_entity_t;
    let mut id: ecs_entity_t = 0 as ecs_entity_t;
    let mut offset: uintptr_t = 0 as uintptr_t;
    if !(*desc).dotmember.is_null() {
        if (*desc).id == 0 {
            let mut metric_name: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                metric,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                453 as int32_t,
                b"missing id for metric '%s' with member '%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                metric_name,
                (*desc).dotmember,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(metric_name as *mut ::core::ffi::c_void);
            current_block = 8334498156215750558;
        } else if (*desc).member != 0 {
            let mut metric_name_0: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                metric,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                461 as int32_t,
                b"cannot set both member and dotmember for metric '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                metric_name_0,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(metric_name_0 as *mut ::core::ffi::c_void);
            current_block = 8334498156215750558;
        } else {
            type_0 = ecs_get_typeid(world, (*desc).id);
            let mut cur: ecs_meta_cursor_t = ecs_meta_cursor(world, type_0, NULL);
            if ecs_meta_push(&raw mut cur) != 0 {
                let mut metric_name_1: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    metric,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    471 as int32_t,
                    b"invalid type for metric '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    metric_name_1,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(metric_name_1 as *mut ::core::ffi::c_void);
                current_block = 8334498156215750558;
            } else if ecs_meta_dotmember(&raw mut cur, (*desc).dotmember) != 0 {
                let mut metric_name_2: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    metric,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    479 as int32_t,
                    b"invalid dotmember '%s' for metric '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*desc).dotmember,
                    metric_name_2,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(metric_name_2 as *mut ::core::ffi::c_void);
                current_block = 8334498156215750558;
            } else {
                id = (*desc).id as ecs_entity_t;
                member_type = ecs_meta_get_type(&raw mut cur);
                offset = ecs_meta_get_ptr(&raw mut cur) as uintptr_t;
                member = ecs_meta_get_member_id(&raw mut cur);
                current_block = 6450636197030046351;
            }
        }
    } else {
        let mut m: *const EcsMember = ecs_get_id(
            world,
            (*desc).member,
            FLECS_IDEcsMemberID_ as ecs_id_t,
        ) as *const EcsMember;
        if m.is_null() {
            let mut metric_name_3: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                metric,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            let mut member_name: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                (*desc).member,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                494 as int32_t,
                b"entity '%s' provided for metric '%s' is not a member\0" as *const u8
                    as *const ::core::ffi::c_char,
                member_name,
                metric_name_3,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(member_name as *mut ::core::ffi::c_void);
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(metric_name_3 as *mut ::core::ffi::c_void);
            current_block = 8334498156215750558;
        } else {
            type_0 = ecs_get_parent(world, (*desc).member);
            if type_0 == 0 {
                let mut metric_name_4: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    metric,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                let mut member_name_0: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    (*desc).member,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    505 as int32_t,
                    b"member '%s' provided for metric '%s' is not part of a type\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    member_name_0,
                    metric_name_4,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(member_name_0 as *mut ::core::ffi::c_void);
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(metric_name_4 as *mut ::core::ffi::c_void);
                current_block = 8334498156215750558;
            } else {
                id = type_0;
                if (*desc).id != 0 {
                    if type_0 != ecs_get_typeid(world, (*desc).id) {
                        let mut metric_name_5: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                            world,
                            0 as ecs_entity_t,
                            metric,
                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        let mut member_name_1: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                            world,
                            0 as ecs_entity_t,
                            (*desc).member,
                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        let mut id_name: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                            world,
                            0 as ecs_entity_t,
                            (*desc).id as ecs_entity_t,
                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            518 as int32_t,
                            b"member '%s' for metric '%s' is not of type '%s'\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            member_name_1,
                            metric_name_5,
                            id_name,
                        );
                        ecs_os_api
                            .free_
                            .expect(
                                "non-null function pointer",
                            )(id_name as *mut ::core::ffi::c_void);
                        ecs_os_api
                            .free_
                            .expect(
                                "non-null function pointer",
                            )(member_name_1 as *mut ::core::ffi::c_void);
                        ecs_os_api
                            .free_
                            .expect(
                                "non-null function pointer",
                            )(metric_name_5 as *mut ::core::ffi::c_void);
                        current_block = 8334498156215750558;
                    } else {
                        id = (*desc).id as ecs_entity_t;
                        current_block = 14434620278749266018;
                    }
                } else {
                    current_block = 14434620278749266018;
                }
                match current_block {
                    8334498156215750558 => {}
                    _ => {
                        member = (*desc).member;
                        member_type = (*m).type_0;
                        offset = flecs_ito_(
                            ::core::mem::size_of::<uintptr_t>() as size_t,
                            flecs_signed_uintptr_t__ != 0,
                            (*m).offset < 0 as int32_t,
                            (*m).offset as uint64_t,
                            b"illegal conversion from value (m->offset) to type uintptr_t\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        ) as uintptr_t;
                        current_block = 6450636197030046351;
                    }
                }
            }
        }
    }
    match current_block {
        6450636197030046351 => {
            p = ecs_get_id(world, member_type, FLECS_IDEcsPrimitiveID_ as ecs_id_t)
                as *const EcsPrimitive;
            if p.is_null() {
                let mut metric_name_6: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    metric,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                let mut member_name_2: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    (*desc).member,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    538 as int32_t,
                    b"member '%s' provided for metric '%s' must have primitive type\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    member_name_2,
                    metric_name_6,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(member_name_2 as *mut ::core::ffi::c_void);
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(metric_name_6 as *mut ::core::ffi::c_void);
            } else {
                mt = ecs_get_id(world, type_0, FLECS_IDEcsTypeID_ as ecs_id_t)
                    as *const EcsType;
                if mt.is_null() {
                    let mut metric_name_7: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        metric,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    let mut member_name_3: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        (*desc).member,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        549 as int32_t,
                        b"parent of member '%s' for metric '%s' is not a type\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        member_name_3,
                        metric_name_7,
                    );
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(member_name_3 as *mut ::core::ffi::c_void);
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(metric_name_7 as *mut ::core::ffi::c_void);
                } else if (*mt).kind as ::core::ffi::c_uint
                    != EcsStructType as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let mut metric_name_8: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        metric,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    let mut member_name_4: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        (*desc).member,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        559 as int32_t,
                        b"parent of member '%s' for metric '%s' is not a struct\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        member_name_4,
                        metric_name_8,
                    );
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(member_name_4 as *mut ::core::ffi::c_void);
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(metric_name_8 as *mut ::core::ffi::c_void);
                } else {
                    ctx = ecs_os_api
                        .calloc_
                        .expect(
                            "non-null function pointer",
                        )(
                        ::core::mem::size_of::<ecs_member_metric_ctx_t>() as ecs_size_t,
                    ) as *mut ecs_member_metric_ctx_t;
                    (*ctx).metric.metric = metric;
                    (*ctx).metric.kind = (*desc).kind;
                    (*ctx).type_kind = (*p).kind;
                    (*ctx).offset = flecs_ito_(
                        ::core::mem::size_of::<uint16_t>() as size_t,
                        flecs_signed_uint16_t__ != 0,
                        false_0 != 0,
                        offset as uint64_t,
                        b"illegal conversion from value (offset) to type uint16_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as uint16_t;
                    let mut fresh12: ecs_observer_desc_t = ecs_observer_desc_t {
                        _canary: 0,
                        entity: metric,
                        query: ecs_query_desc_t {
                            _canary: 0,
                            terms: [
                                ecs_term_t {
                                    id: id as ecs_id_t,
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
                        events: [EcsOnAdd, 0, 0, 0, 0, 0, 0, 0],
                        yield_existing: 1 as ::core::ffi::c_int != 0,
                        global_observer: false,
                        callback: Some(
                            flecs_metrics_on_member_metric
                                as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
                        ),
                        run: None,
                        ctx: ctx as *mut ::core::ffi::c_void,
                        ctx_free: None,
                        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        callback_ctx_free: None,
                        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        run_ctx_free: None,
                        last_event_id: ::core::ptr::null_mut::<int32_t>(),
                        term_index_: 0,
                        flags_: 0,
                    };
                    ecs_observer_init(world, &raw mut fresh12);
                    let mut fresh13: EcsMetricMember = EcsMetricMember { ctx: ctx };
                    ecs_set_id(
                        world,
                        metric,
                        ECS_PAIR
                            | (FLECS_IDEcsMetricMemberID_ << 32 as ::core::ffi::c_int)
                                .wrapping_add(member as uint32_t as ecs_id_t),
                        ::core::mem::size_of::<EcsMetricMember>() as size_t,
                        &raw mut fresh13 as *const ::core::ffi::c_void,
                    );
                    ecs_add_id(
                        world,
                        metric,
                        ECS_PAIR
                            | (EcsMetric << 32 as ::core::ffi::c_int)
                                .wrapping_add((*desc).kind as uint32_t as ecs_id_t),
                    );
                    ecs_add_id(world, metric, EcsMetric as ecs_id_t);
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_id_metric_init(
    mut world: *mut ecs_world_t,
    mut metric: ecs_entity_t,
    mut desc: *const ecs_metric_desc_t,
) -> ::core::ffi::c_int {
    let mut ctx: *mut ecs_id_metric_ctx_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_id_metric_ctx_t>() as ecs_size_t)
        as *mut ecs_id_metric_ctx_t;
    (*ctx).metric.metric = metric;
    (*ctx).metric.kind = (*desc).kind;
    (*ctx).cr = flecs_components_ensure(world, (*desc).id);
    if (*ctx).cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ctx->cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            599 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*ctx).cr.is_null() {} else {
            __assert_fail(
                b"ctx->cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                599 as ::core::ffi::c_uint,
                b"int flecs_id_metric_init(ecs_world_t *, ecs_entity_t, const ecs_metric_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh0: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: metric,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: (*desc).id,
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
        events: [EcsOnAdd, 0, 0, 0, 0, 0, 0, 0],
        yield_existing: 1 as ::core::ffi::c_int != 0,
        global_observer: false,
        callback: Some(
            flecs_metrics_on_id_metric as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ),
        run: None,
        ctx: ctx as *mut ::core::ffi::c_void,
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        last_event_id: ::core::ptr::null_mut::<int32_t>(),
        term_index_: 0,
        flags_: 0,
    };
    ecs_observer_init(world, &raw mut fresh0);
    let mut fresh1: EcsMetricId = EcsMetricId { ctx: ctx };
    ecs_set_id(
        world,
        metric,
        FLECS_IDEcsMetricIdID_ as ecs_id_t,
        ::core::mem::size_of::<EcsMetricId>() as size_t,
        &raw mut fresh1 as *const ::core::ffi::c_void,
    );
    ecs_add_id(
        world,
        metric,
        ECS_PAIR
            | (EcsMetric << 32 as ::core::ffi::c_int)
                .wrapping_add((*desc).kind as uint32_t as ecs_id_t),
    );
    ecs_add_id(world, metric, EcsMetric as ecs_id_t);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_oneof_metric_init(
    mut world: *mut ecs_world_t,
    mut metric: ecs_entity_t,
    mut scope: ecs_entity_t,
    mut desc: *const ecs_metric_desc_t,
) -> ::core::ffi::c_int {
    let mut ctx: *mut ecs_oneof_metric_ctx_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_oneof_metric_ctx_t>() as ecs_size_t)
        as *mut ecs_oneof_metric_ctx_t;
    (*ctx).metric.metric = metric;
    (*ctx).metric.kind = (*desc).kind;
    (*ctx).cr = flecs_components_ensure(world, (*desc).id);
    if (*ctx).cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ctx->cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            630 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*ctx).cr.is_null() {} else {
            __assert_fail(
                b"ctx->cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                630 as ::core::ffi::c_uint,
                b"int flecs_oneof_metric_init(ecs_world_t *, ecs_entity_t, ecs_entity_t, const ecs_metric_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_map_init(
        &raw mut (*ctx).target_offset,
        ::core::ptr::null_mut::<ecs_allocator_t>(),
    );
    let mut it: ecs_iter_t = ecs_children(world, scope);
    let mut offset: uint64_t = 0 as uint64_t;
    while ecs_children_next(&raw mut it) {
        let mut i: int32_t = 0;
        let mut count: int32_t = it.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut tgt: ecs_entity_t = *it.entities.offset(i as isize);
            let mut name: *const ::core::ffi::c_char = ecs_get_name(world, tgt);
            if !name.is_null() {
                let mut to_snake_case: *mut ::core::ffi::c_char = flecs_to_snake_case(
                    name,
                );
                let mut fresh6: ecs_entity_desc_t = ecs_entity_desc_t {
                    _canary: 0,
                    id: 0,
                    parent: metric,
                    name: to_snake_case,
                    sep: ::core::ptr::null::<::core::ffi::c_char>(),
                    root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
                    symbol: ::core::ptr::null::<::core::ffi::c_char>(),
                    use_low_id: false,
                };
                let mut mbr: ecs_entity_t = ecs_entity_init(world, &raw mut fresh6);
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(to_snake_case as *mut ::core::ffi::c_void);
                let mut fresh7: EcsMember = EcsMember {
                    type_0: FLECS_IDecs_f64_tID_,
                    count: 0,
                    unit: EcsSeconds,
                    offset: 0,
                    use_offset: false,
                };
                ecs_set_id(
                    world,
                    mbr,
                    FLECS_IDEcsMemberID_ as ecs_id_t,
                    ::core::mem::size_of::<EcsMember>() as size_t,
                    &raw mut fresh7 as *const ::core::ffi::c_void,
                );
                *ecs_map_ensure(
                        &raw mut (*ctx).target_offset,
                        tgt as uint32_t as ecs_map_key_t,
                    )
                    .offset(0 as ::core::ffi::c_int as isize) = offset as ecs_map_val_t;
                offset = (offset as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize
                            as ::core::ffi::c_ulong,
                    ) as uint64_t as uint64_t;
            }
            i += 1;
        }
    }
    (*ctx).size = flecs_ito_(
        ::core::mem::size_of::<ecs_size_t>() as size_t,
        flecs_signed_ecs_size_t__ != 0,
        false_0 != 0,
        offset,
        b"illegal conversion from value (offset) to type ecs_size_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as ecs_size_t;
    let mut fresh8: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: metric,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: (*desc).id,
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
        events: [EcsMonitor, 0, 0, 0, 0, 0, 0, 0],
        yield_existing: 1 as ::core::ffi::c_int != 0,
        global_observer: false,
        callback: Some(
            flecs_metrics_on_oneof_metric as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ),
        run: None,
        ctx: ctx as *mut ::core::ffi::c_void,
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        last_event_id: ::core::ptr::null_mut::<int32_t>(),
        term_index_: 0,
        flags_: 0,
    };
    ecs_observer_init(world, &raw mut fresh8);
    let mut fresh9: EcsMetricOneOf = EcsMetricOneOf { ctx: ctx };
    ecs_set_id(
        world,
        metric,
        FLECS_IDEcsMetricOneOfID_ as ecs_id_t,
        ::core::mem::size_of::<EcsMetricOneOf>() as size_t,
        &raw mut fresh9 as *const ::core::ffi::c_void,
    );
    ecs_add_id(
        world,
        metric,
        ECS_PAIR
            | (EcsMetric << 32 as ::core::ffi::c_int)
                .wrapping_add((*desc).kind as uint32_t as ecs_id_t),
    );
    ecs_add_id(world, metric, EcsMetric as ecs_id_t);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_count_id_targets_metric_init(
    mut world: *mut ecs_world_t,
    mut metric: ecs_entity_t,
    mut desc: *const ecs_metric_desc_t,
) -> ::core::ffi::c_int {
    let mut ctx: *mut ecs_count_targets_metric_ctx_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_count_targets_metric_ctx_t>() as ecs_size_t)
        as *mut ecs_count_targets_metric_ctx_t;
    (*ctx).metric.metric = metric;
    (*ctx).metric.kind = (*desc).kind;
    (*ctx).cr = flecs_components_ensure(world, (*desc).id);
    if (*ctx).cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ctx->cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            698 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*ctx).cr.is_null() {} else {
            __assert_fail(
                b"ctx->cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                698 as ::core::ffi::c_uint,
                b"int flecs_count_id_targets_metric_init(ecs_world_t *, ecs_entity_t, const ecs_metric_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_map_init(&raw mut (*ctx).targets, ::core::ptr::null_mut::<ecs_allocator_t>());
    let mut fresh11: EcsMetricCountTargets = EcsMetricCountTargets { ctx: ctx };
    ecs_set_id(
        world,
        metric,
        FLECS_IDEcsMetricCountTargetsID_ as ecs_id_t,
        ::core::mem::size_of::<EcsMetricCountTargets>() as size_t,
        &raw mut fresh11 as *const ::core::ffi::c_void,
    );
    ecs_add_id(
        world,
        metric,
        ECS_PAIR
            | (EcsMetric << 32 as ::core::ffi::c_int)
                .wrapping_add((*desc).kind as uint32_t as ecs_id_t),
    );
    ecs_add_id(world, metric, EcsMetric as ecs_id_t);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_count_ids_metric_init(
    mut world: *mut ecs_world_t,
    mut metric: ecs_entity_t,
    mut desc: *const ecs_metric_desc_t,
) -> ::core::ffi::c_int {
    let mut fresh4: EcsMetricCountIds = EcsMetricCountIds {
        id: (*desc).id,
    };
    ecs_set_id(
        world,
        metric,
        FLECS_IDEcsMetricCountIdsID_ as ecs_id_t,
        ::core::mem::size_of::<EcsMetricCountIds>() as size_t,
        &raw mut fresh4 as *const ::core::ffi::c_void,
    );
    let mut fresh5: EcsMetricValue = EcsMetricValue {
        value: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
    };
    ecs_set_id(
        world,
        metric,
        FLECS_IDEcsMetricValueID_ as ecs_id_t,
        ::core::mem::size_of::<EcsMetricValue>() as size_t,
        &raw mut fresh5 as *const ::core::ffi::c_void,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_metric_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_metric_desc_t,
) -> ecs_entity_t {
    let mut current_block: u64;
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            724 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                724 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_metric_init(ecs_world_t *, const ecs_metric_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc)._canary == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            726 as int32_t,
            b"ecs_metric_desc_t was not initialized to zero\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*desc)._canary == 0 as int32_t {} else {
            __assert_fail(
                b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                726 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_metric_init(ecs_world_t *, const ecs_metric_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            727 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                727 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_metric_init(ecs_world_t *, const ecs_metric_desc_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            727 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*hdr).type_0 == 0x65637377 as int32_t {} else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                727 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_metric_init(ecs_world_t *, const ecs_metric_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_entity_t = (*desc).entity;
    if result == 0 {
        result = ecs_new(world);
    }
    let mut kind: ecs_entity_t = (*desc).kind;
    if kind == 0 {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            736 as int32_t,
            b"missing metric kind\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if kind != EcsGauge && kind != EcsCounter && kind != EcsCounterId
        && kind != EcsCounterIncrement
    {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            745 as int32_t,
            b"invalid metric kind %s\0" as *const u8 as *const ::core::ffi::c_char,
            ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                kind,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ),
        );
    } else if kind == EcsCounterIncrement && (*desc).member == 0
        && (*desc).dotmember.is_null()
    {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            750 as int32_t,
            b"CounterIncrement can only be used in combination with member\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    } else if kind == EcsCounterId
        && ((*desc).member != 0 || !(*desc).dotmember.is_null())
    {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            755 as int32_t,
            b"CounterId cannot be used in combination with member\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        if !(*desc).brief.is_null() {
            ecs_doc_set_brief(world, result, (*desc).brief);
        }
        if (*desc).member != 0 || !(*desc).dotmember.is_null() {
            if flecs_member_metric_init(world, result, desc) != 0 {
                current_block = 2787595484678332335;
            } else {
                current_block = 16203797167131938757;
            }
        } else if (*desc).id != 0 {
            if (*desc).targets {
                if !ecs_id_is_pair((*desc).id) {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        774 as int32_t,
                        b"cannot specify targets for id that is not a pair\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    current_block = 2787595484678332335;
                } else if (((*desc).id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                    == EcsWildcard
                {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        780 as int32_t,
                        b"first element of pair cannot be wildcard with  targets enabled\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    current_block = 2787595484678332335;
                } else if (*desc).id as uint32_t as ecs_entity_t != EcsWildcard {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        786 as int32_t,
                        b"second element of pair must be wildcard with  targets enabled\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    current_block = 2787595484678332335;
                } else if kind == EcsCounterId {
                    if flecs_count_id_targets_metric_init(world, result, desc) != 0 {
                        current_block = 2787595484678332335;
                    } else {
                        current_block = 16203797167131938757;
                    }
                } else {
                    let mut first: ecs_entity_t = ecs_get_alive(
                        world,
                        (((*desc).id as ::core::ffi::c_ulonglong
                            & !((0xff as ::core::ffi::c_ulonglong)
                                << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                            as uint32_t as ecs_entity_t,
                    );
                    let mut scope: ecs_entity_t = flecs_get_oneof(world, first);
                    if scope == 0 {
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            799 as int32_t,
                            b"first element of pair must have OneOf with  targets enabled\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        current_block = 2787595484678332335;
                    } else if flecs_oneof_metric_init(world, result, scope, desc) != 0 {
                        current_block = 2787595484678332335;
                    } else {
                        current_block = 16203797167131938757;
                    }
                }
            } else if kind == EcsCounterId {
                if flecs_count_ids_metric_init(world, result, desc) != 0 {
                    current_block = 2787595484678332335;
                } else {
                    current_block = 16203797167131938757;
                }
            } else if flecs_id_metric_init(world, result, desc) != 0 {
                current_block = 2787595484678332335;
            } else {
                current_block = 16203797167131938757;
            }
        } else {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                819 as int32_t,
                b"missing source specified for metric\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            current_block = 2787595484678332335;
        }
        match current_block {
            2787595484678332335 => {}
            _ => return result,
        }
    }
    if result != 0 && result != (*desc).entity {
        ecs_delete(world, result);
    }
    return 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn FlecsMetricsImport(mut world: *mut ecs_world_t) {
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
    desc.entity = FLECS_IDFlecsMetricsID_;
    FLECS_IDFlecsMetricsID_ = ecs_module_init(
        world,
        b"FlecsMetrics\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut desc,
    );
    ecs_set_scope(world, FLECS_IDFlecsMetricsID_);
    ecs_import_c(
        world,
        Some(FlecsPipelineImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsPipeline\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_import_c(
        world,
        Some(FlecsMetaImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsMeta\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_import_c(
        world,
        Some(FlecsUnitsImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsUnits\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_set_name_prefix(world, b"Ecs\0" as *const u8 as *const ::core::ffi::c_char);
    let mut desc_0: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_0.id = EcsMetric;
    desc_0.name = b"EcsMetric\0" as *const u8 as *const ::core::ffi::c_char;
    EcsMetric = ecs_entity_init(world, &raw mut desc_0);
    FLECS_IDEcsMetricID_ = EcsMetric;
    if !(EcsMetric != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsMetric != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            839 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsMetric\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if EcsMetric != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsMetric != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                839 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut old_scope: ecs_entity_t = ecs_set_scope(world, EcsMetric);
    let mut desc_1: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_1.id = EcsCounter;
    desc_1.name = b"EcsCounter\0" as *const u8 as *const ::core::ffi::c_char;
    EcsCounter = ecs_entity_init(world, &raw mut desc_1);
    FLECS_IDEcsCounterID_ = EcsCounter;
    if !(EcsCounter != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsCounter != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            841 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsCounter\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if EcsCounter != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsCounter != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                841 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_2: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_2.id = EcsCounterIncrement;
    desc_2.name = b"EcsCounterIncrement\0" as *const u8 as *const ::core::ffi::c_char;
    EcsCounterIncrement = ecs_entity_init(world, &raw mut desc_2);
    FLECS_IDEcsCounterIncrementID_ = EcsCounterIncrement;
    if !(EcsCounterIncrement != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsCounterIncrement != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            842 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsCounterIncrement\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if EcsCounterIncrement != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsCounterIncrement != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                842 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_3: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_3.id = EcsCounterId;
    desc_3.name = b"EcsCounterId\0" as *const u8 as *const ::core::ffi::c_char;
    EcsCounterId = ecs_entity_init(world, &raw mut desc_3);
    FLECS_IDEcsCounterIdID_ = EcsCounterId;
    if !(EcsCounterId != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsCounterId != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            843 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsCounterId\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if EcsCounterId != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsCounterId != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                843 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_4: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_4.id = EcsGauge;
    desc_4.name = b"EcsGauge\0" as *const u8 as *const ::core::ffi::c_char;
    EcsGauge = ecs_entity_init(world, &raw mut desc_4);
    FLECS_IDEcsGaugeID_ = EcsGauge;
    if !(EcsGauge != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsGauge != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            844 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsGauge\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if EcsGauge != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsGauge != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                844 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_set_scope(world, old_scope);
    ecs_set_name_prefix(
        world,
        b"EcsMetric\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut desc_5: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_5.id = EcsMetricInstance;
    desc_5.name = b"EcsMetricInstance\0" as *const u8 as *const ::core::ffi::c_char;
    EcsMetricInstance = ecs_entity_init(world, &raw mut desc_5);
    FLECS_IDEcsMetricInstanceID_ = EcsMetricInstance;
    if !(EcsMetricInstance != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsMetricInstance != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            848 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsMetricInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if EcsMetricInstance != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsMetricInstance != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                848 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_6: ecs_component_desc_t = ecs_component_desc_t {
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
    edesc.id = FLECS_IDEcsMetricValueID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsMetricValue\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsMetricValue\0" as *const u8 as *const ::core::ffi::c_char;
    desc_6.entity = ecs_entity_init(world, &raw mut edesc);
    desc_6.type_0.size = ::core::mem::size_of::<EcsMetricValue>() as ecs_size_t;
    desc_6.type_0.alignment = ::core::mem::align_of::<EcsMetricValue>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsMetricValueID_ = ecs_component_init(world, &raw mut desc_6);
    if !(FLECS_IDEcsMetricValueID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricValue) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            849 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricValue\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if FLECS_IDEcsMetricValueID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricValueID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                849 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_7: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_0: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_0.id = FLECS_IDEcsMetricSourceID_;
    edesc_0.use_low_id = true_0 != 0;
    edesc_0.name = b"EcsMetricSource\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_0.symbol = b"EcsMetricSource\0" as *const u8 as *const ::core::ffi::c_char;
    desc_7.entity = ecs_entity_init(world, &raw mut edesc_0);
    desc_7.type_0.size = ::core::mem::size_of::<EcsMetricSource>() as ecs_size_t;
    desc_7.type_0.alignment = ::core::mem::align_of::<EcsMetricSource>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsMetricSourceID_ = ecs_component_init(world, &raw mut desc_7);
    if !(FLECS_IDEcsMetricSourceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricSource) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            850 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricSource\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_6: {
        if FLECS_IDEcsMetricSourceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricSourceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                850 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_8: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_1: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_1.id = FLECS_IDEcsMetricMemberInstanceID_;
    edesc_1.use_low_id = true_0 != 0;
    edesc_1.name = b"EcsMetricMemberInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    edesc_1.symbol = b"EcsMetricMemberInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_8.entity = ecs_entity_init(world, &raw mut edesc_1);
    desc_8.type_0.size = ::core::mem::size_of::<EcsMetricMemberInstance>() as ecs_size_t;
    desc_8.type_0.alignment = ::core::mem::align_of::<EcsMetricMemberInstance>()
        as int64_t as ecs_size_t;
    FLECS_IDEcsMetricMemberInstanceID_ = ecs_component_init(world, &raw mut desc_8);
    if !(FLECS_IDEcsMetricMemberInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricMemberInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            851 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricMemberInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_7: {
        if FLECS_IDEcsMetricMemberInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricMemberInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                851 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_9: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_2: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_2.id = FLECS_IDEcsMetricIdInstanceID_;
    edesc_2.use_low_id = true_0 != 0;
    edesc_2.name = b"EcsMetricIdInstance\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_2.symbol = b"EcsMetricIdInstance\0" as *const u8 as *const ::core::ffi::c_char;
    desc_9.entity = ecs_entity_init(world, &raw mut edesc_2);
    desc_9.type_0.size = ::core::mem::size_of::<EcsMetricIdInstance>() as ecs_size_t;
    desc_9.type_0.alignment = ::core::mem::align_of::<EcsMetricIdInstance>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsMetricIdInstanceID_ = ecs_component_init(world, &raw mut desc_9);
    if !(FLECS_IDEcsMetricIdInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricIdInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            852 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricIdInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_8: {
        if FLECS_IDEcsMetricIdInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricIdInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                852 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_10: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_3: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_3.id = FLECS_IDEcsMetricOneOfInstanceID_;
    edesc_3.use_low_id = true_0 != 0;
    edesc_3.name = b"EcsMetricOneOfInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    edesc_3.symbol = b"EcsMetricOneOfInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_10.entity = ecs_entity_init(world, &raw mut edesc_3);
    desc_10.type_0.size = ::core::mem::size_of::<EcsMetricOneOfInstance>() as ecs_size_t;
    desc_10.type_0.alignment = ::core::mem::align_of::<EcsMetricOneOfInstance>()
        as int64_t as ecs_size_t;
    FLECS_IDEcsMetricOneOfInstanceID_ = ecs_component_init(world, &raw mut desc_10);
    if !(FLECS_IDEcsMetricOneOfInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricOneOfInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            853 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricOneOfInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_9: {
        if FLECS_IDEcsMetricOneOfInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricOneOfInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                853 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_11: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_4: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_4.id = FLECS_IDEcsMetricMemberID_;
    edesc_4.use_low_id = true_0 != 0;
    edesc_4.name = b"EcsMetricMember\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_4.symbol = b"EcsMetricMember\0" as *const u8 as *const ::core::ffi::c_char;
    desc_11.entity = ecs_entity_init(world, &raw mut edesc_4);
    desc_11.type_0.size = ::core::mem::size_of::<EcsMetricMember>() as ecs_size_t;
    desc_11.type_0.alignment = ::core::mem::align_of::<EcsMetricMember>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsMetricMemberID_ = ecs_component_init(world, &raw mut desc_11);
    if !(FLECS_IDEcsMetricMemberID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricMember) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            854 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricMember\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_10: {
        if FLECS_IDEcsMetricMemberID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricMemberID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                854 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_12: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_5: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_5.id = FLECS_IDEcsMetricIdID_;
    edesc_5.use_low_id = true_0 != 0;
    edesc_5.name = b"EcsMetricId\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_5.symbol = b"EcsMetricId\0" as *const u8 as *const ::core::ffi::c_char;
    desc_12.entity = ecs_entity_init(world, &raw mut edesc_5);
    desc_12.type_0.size = ::core::mem::size_of::<EcsMetricId>() as ecs_size_t;
    desc_12.type_0.alignment = ::core::mem::align_of::<EcsMetricId>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsMetricIdID_ = ecs_component_init(world, &raw mut desc_12);
    if !(FLECS_IDEcsMetricIdID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricId) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            855 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricId\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_11: {
        if FLECS_IDEcsMetricIdID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricIdID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                855 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_13: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_6: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_6.id = FLECS_IDEcsMetricOneOfID_;
    edesc_6.use_low_id = true_0 != 0;
    edesc_6.name = b"EcsMetricOneOf\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_6.symbol = b"EcsMetricOneOf\0" as *const u8 as *const ::core::ffi::c_char;
    desc_13.entity = ecs_entity_init(world, &raw mut edesc_6);
    desc_13.type_0.size = ::core::mem::size_of::<EcsMetricOneOf>() as ecs_size_t;
    desc_13.type_0.alignment = ::core::mem::align_of::<EcsMetricOneOf>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsMetricOneOfID_ = ecs_component_init(world, &raw mut desc_13);
    if !(FLECS_IDEcsMetricOneOfID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricOneOf) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            856 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricOneOf\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_12: {
        if FLECS_IDEcsMetricOneOfID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricOneOfID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                856 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_14: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_7: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_7.id = FLECS_IDEcsMetricCountIdsID_;
    edesc_7.use_low_id = true_0 != 0;
    edesc_7.name = b"EcsMetricCountIds\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_7.symbol = b"EcsMetricCountIds\0" as *const u8 as *const ::core::ffi::c_char;
    desc_14.entity = ecs_entity_init(world, &raw mut edesc_7);
    desc_14.type_0.size = ::core::mem::size_of::<EcsMetricCountIds>() as ecs_size_t;
    desc_14.type_0.alignment = ::core::mem::align_of::<EcsMetricCountIds>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsMetricCountIdsID_ = ecs_component_init(world, &raw mut desc_14);
    if !(FLECS_IDEcsMetricCountIdsID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricCountIds) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            857 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricCountIds\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_13: {
        if FLECS_IDEcsMetricCountIdsID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricCountIdsID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                857 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_15: ecs_component_desc_t = ecs_component_desc_t {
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
    let mut edesc_8: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_8.id = FLECS_IDEcsMetricCountTargetsID_;
    edesc_8.use_low_id = true_0 != 0;
    edesc_8.name = b"EcsMetricCountTargets\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_8.symbol = b"EcsMetricCountTargets\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_15.entity = ecs_entity_init(world, &raw mut edesc_8);
    desc_15.type_0.size = ::core::mem::size_of::<EcsMetricCountTargets>() as ecs_size_t;
    desc_15.type_0.alignment = ::core::mem::align_of::<EcsMetricCountTargets>()
        as int64_t as ecs_size_t;
    FLECS_IDEcsMetricCountTargetsID_ = ecs_component_init(world, &raw mut desc_15);
    if !(FLECS_IDEcsMetricCountTargetsID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsMetricCountTargets) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            858 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsMetricCountTargets\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_14: {
        if FLECS_IDEcsMetricCountTargetsID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsMetricCountTargetsID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                858 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh16: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsMetricValueID_,
        members: [
            ecs_member_t {
                name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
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
    ecs_struct_init(world, &raw mut fresh16);
    let mut fresh17: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: FLECS_IDEcsMetricSourceID_,
        members: [
            ecs_member_t {
                name: b"entity\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entity_tID_,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
                },
                error_range: ecs_member_value_range_t {
                    min: 0.,
                    max: 0.,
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
    ecs_struct_init(world, &raw mut fresh17);
    let mut fresh18: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsMetricMember_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsMetricMember_move
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsMetricMemberID_, &raw mut fresh18);
    let mut fresh19: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsMetricId_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsMetricId_move
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsMetricIdID_, &raw mut fresh19);
    let mut fresh20: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsMetricOneOf_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsMetricOneOf_move
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsMetricOneOfID_, &raw mut fresh20);
    let mut fresh21: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsMetricCountTargets_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsMetricCountTargets_move
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsMetricCountTargetsID_, &raw mut fresh21);
    ecs_add_id(world, EcsMetric, EcsOneOf as ecs_id_t);
    let mut FLECS_IDSetMetricDocNameID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_16: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        events: [0; 8],
        yield_existing: false,
        global_observer: false,
        callback: None,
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
    let mut edesc_9: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_9.id = FLECS_IDSetMetricDocNameID_;
    edesc_9.name = b"SetMetricDocName\0" as *const u8 as *const ::core::ffi::c_char;
    desc_16.entity = ecs_entity_init(world, &raw mut edesc_9);
    desc_16.callback = Some(
        SetMetricDocName as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    desc_16.query.expr = b"Source\0" as *const u8 as *const ::core::ffi::c_char;
    desc_16.events[0 as ::core::ffi::c_int as usize] = EcsOnSet;
    FLECS_IDSetMetricDocNameID_ = ecs_observer_init(world, &raw mut desc_16);
    if !(FLECS_IDSetMetricDocNameID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(SetMetricDocName) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            904 as int32_t,
            b"failed to create observer %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"SetMetricDocName\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_15: {
        if FLECS_IDSetMetricDocNameID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDSetMetricDocNameID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                904 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut SetMetricDocName_0: ecs_entity_t = FLECS_IDSetMetricDocNameID_;
    let mut FLECS_IDClearMetricInstanceID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_17: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_10: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_10.id = FLECS_IDClearMetricInstanceID_;
    edesc_10.name = b"ClearMetricInstance\0" as *const u8 as *const ::core::ffi::c_char;
    desc_17.entity = ecs_entity_init(world, &raw mut edesc_10);
    desc_17.query.expr = b"[in] Source\0" as *const u8 as *const ::core::ffi::c_char;
    desc_17.phase = EcsPreStore;
    desc_17.callback = Some(
        ClearMetricInstance as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDClearMetricInstanceID_ = ecs_system_init(world, &raw mut desc_17);
    if !(FLECS_IDClearMetricInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(ClearMetricInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            908 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"ClearMetricInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_16: {
        if FLECS_IDClearMetricInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDClearMetricInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                908 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ClearMetricInstance_0: ecs_entity_t = FLECS_IDClearMetricInstanceID_;
    let mut FLECS_IDUpdateGaugeMemberInstanceID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_18: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_11: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_11.id = FLECS_IDUpdateGaugeMemberInstanceID_;
    edesc_11.name = b"UpdateGaugeMemberInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_18.entity = ecs_entity_init(world, &raw mut edesc_11);
    desc_18.query.expr = b"[out] Value, [in] MemberInstance, [none] (Metric, Metric.Gauge)\0"
        as *const u8 as *const ::core::ffi::c_char;
    desc_18.phase = EcsPreStore;
    desc_18.callback = Some(
        UpdateGaugeMemberInstance as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateGaugeMemberInstanceID_ = ecs_system_init(world, &raw mut desc_18);
    if !(FLECS_IDUpdateGaugeMemberInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateGaugeMemberInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            913 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateGaugeMemberInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_17: {
        if FLECS_IDUpdateGaugeMemberInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateGaugeMemberInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                913 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateGaugeMemberInstance_0: ecs_entity_t = FLECS_IDUpdateGaugeMemberInstanceID_;
    let mut FLECS_IDUpdateCounterMemberInstanceID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_19: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_12: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_12.id = FLECS_IDUpdateCounterMemberInstanceID_;
    edesc_12.name = b"UpdateCounterMemberInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_19.entity = ecs_entity_init(world, &raw mut edesc_12);
    desc_19.query.expr = b"[out] Value, [in] MemberInstance, [none] (Metric, Metric.Counter)\0"
        as *const u8 as *const ::core::ffi::c_char;
    desc_19.phase = EcsPreStore;
    desc_19.callback = Some(
        UpdateCounterMemberInstance as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateCounterMemberInstanceID_ = ecs_system_init(world, &raw mut desc_19);
    if !(FLECS_IDUpdateCounterMemberInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateCounterMemberInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            918 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateCounterMemberInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_18: {
        if FLECS_IDUpdateCounterMemberInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateCounterMemberInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                918 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateCounterMemberInstance_0: ecs_entity_t = FLECS_IDUpdateCounterMemberInstanceID_;
    let mut FLECS_IDUpdateCounterIncrementMemberInstanceID_: ecs_entity_t = 0
        as ecs_entity_t;
    let mut desc_20: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_13: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_13.id = FLECS_IDUpdateCounterIncrementMemberInstanceID_;
    edesc_13.name = b"UpdateCounterIncrementMemberInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_20.entity = ecs_entity_init(world, &raw mut edesc_13);
    desc_20.query.expr = b"[out] Value, [in] MemberInstance, [none] (Metric, Metric.CounterIncrement)\0"
        as *const u8 as *const ::core::ffi::c_char;
    desc_20.phase = EcsPreStore;
    desc_20.callback = Some(
        UpdateCounterIncrementMemberInstance
            as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateCounterIncrementMemberInstanceID_ = ecs_system_init(
        world,
        &raw mut desc_20,
    );
    if !(FLECS_IDUpdateCounterIncrementMemberInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateCounterIncrementMemberInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            923 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateCounterIncrementMemberInstance\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_19: {
        if FLECS_IDUpdateCounterIncrementMemberInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateCounterIncrementMemberInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                923 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateCounterIncrementMemberInstance_0: ecs_entity_t = FLECS_IDUpdateCounterIncrementMemberInstanceID_;
    let mut FLECS_IDUpdateGaugeIdInstanceID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_21: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_14: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_14.id = FLECS_IDUpdateGaugeIdInstanceID_;
    edesc_14.name = b"UpdateGaugeIdInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_21.entity = ecs_entity_init(world, &raw mut edesc_14);
    desc_21.query.expr = b"[out] Value, [in] IdInstance, [none] (Metric, Metric.Gauge)\0"
        as *const u8 as *const ::core::ffi::c_char;
    desc_21.phase = EcsPreStore;
    desc_21.callback = Some(
        UpdateGaugeIdInstance as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateGaugeIdInstanceID_ = ecs_system_init(world, &raw mut desc_21);
    if !(FLECS_IDUpdateGaugeIdInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateGaugeIdInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            928 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateGaugeIdInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_20: {
        if FLECS_IDUpdateGaugeIdInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateGaugeIdInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                928 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateGaugeIdInstance_0: ecs_entity_t = FLECS_IDUpdateGaugeIdInstanceID_;
    let mut FLECS_IDUpdateCounterIdInstanceID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_22: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_15: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_15.id = FLECS_IDUpdateCounterIdInstanceID_;
    edesc_15.name = b"UpdateCounterIdInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_22.entity = ecs_entity_init(world, &raw mut edesc_15);
    desc_22.query.expr = b"[inout] Value, [in] IdInstance, [none] (Metric, Metric.Counter)\0"
        as *const u8 as *const ::core::ffi::c_char;
    desc_22.phase = EcsPreStore;
    desc_22.callback = Some(
        UpdateCounterIdInstance as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateCounterIdInstanceID_ = ecs_system_init(world, &raw mut desc_22);
    if !(FLECS_IDUpdateCounterIdInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateCounterIdInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            933 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateCounterIdInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_21: {
        if FLECS_IDUpdateCounterIdInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateCounterIdInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                933 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateCounterIdInstance_0: ecs_entity_t = FLECS_IDUpdateCounterIdInstanceID_;
    let mut FLECS_IDUpdateGaugeOneOfInstanceID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_23: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_16: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_16.id = FLECS_IDUpdateGaugeOneOfInstanceID_;
    edesc_16.name = b"UpdateGaugeOneOfInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_23.entity = ecs_entity_init(world, &raw mut edesc_16);
    desc_23.query.expr = b"[none] (_, Value), [in] OneOfInstance, [none] (Metric, Metric.Gauge)\0"
        as *const u8 as *const ::core::ffi::c_char;
    desc_23.phase = EcsPreStore;
    desc_23.callback = Some(
        UpdateGaugeOneOfInstance as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateGaugeOneOfInstanceID_ = ecs_system_init(world, &raw mut desc_23);
    if !(FLECS_IDUpdateGaugeOneOfInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateGaugeOneOfInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            938 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateGaugeOneOfInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_22: {
        if FLECS_IDUpdateGaugeOneOfInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateGaugeOneOfInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                938 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateGaugeOneOfInstance_0: ecs_entity_t = FLECS_IDUpdateGaugeOneOfInstanceID_;
    let mut FLECS_IDUpdateCounterOneOfInstanceID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_24: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_17: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_17.id = FLECS_IDUpdateCounterOneOfInstanceID_;
    edesc_17.name = b"UpdateCounterOneOfInstance\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_24.entity = ecs_entity_init(world, &raw mut edesc_17);
    desc_24.query.expr = b"[none] (_, Value), [in] OneOfInstance, [none] (Metric, Metric.Counter)\0"
        as *const u8 as *const ::core::ffi::c_char;
    desc_24.phase = EcsPreStore;
    desc_24.callback = Some(
        UpdateCounterOneOfInstance as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateCounterOneOfInstanceID_ = ecs_system_init(world, &raw mut desc_24);
    if !(FLECS_IDUpdateCounterOneOfInstanceID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateCounterOneOfInstance) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            943 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateCounterOneOfInstance\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_23: {
        if FLECS_IDUpdateCounterOneOfInstanceID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateCounterOneOfInstanceID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                943 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateCounterOneOfInstance_0: ecs_entity_t = FLECS_IDUpdateCounterOneOfInstanceID_;
    let mut FLECS_IDUpdateCountIdsID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_25: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_18: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_18.id = FLECS_IDUpdateCountIdsID_;
    edesc_18.name = b"UpdateCountIds\0" as *const u8 as *const ::core::ffi::c_char;
    desc_25.entity = ecs_entity_init(world, &raw mut edesc_18);
    desc_25.query.expr = b"[inout] CountIds, Value\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_25.phase = EcsPreStore;
    desc_25.callback = Some(
        UpdateCountIds as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateCountIdsID_ = ecs_system_init(world, &raw mut desc_25);
    if !(FLECS_IDUpdateCountIdsID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateCountIds) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            946 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateCountIds\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_24: {
        if FLECS_IDUpdateCountIdsID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateCountIdsID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                946 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateCountIds_0: ecs_entity_t = FLECS_IDUpdateCountIdsID_;
    let mut FLECS_IDUpdateCountTargetsID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_26: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0 as int32_t,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: 0,
        callback: None,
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
    let mut edesc_19: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    edesc_19.id = FLECS_IDUpdateCountTargetsID_;
    edesc_19.name = b"UpdateCountTargets\0" as *const u8 as *const ::core::ffi::c_char;
    desc_26.entity = ecs_entity_init(world, &raw mut edesc_19);
    desc_26.query.expr = b"[inout] CountTargets\0" as *const u8
        as *const ::core::ffi::c_char;
    desc_26.phase = EcsPreStore;
    desc_26.callback = Some(
        UpdateCountTargets as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
    ) as ecs_iter_action_t;
    FLECS_IDUpdateCountTargetsID_ = ecs_system_init(world, &raw mut desc_26);
    if !(FLECS_IDUpdateCountTargetsID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(UpdateCountTargets) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                as *const ::core::ffi::c_char,
            949 as int32_t,
            b"failed to create system %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"UpdateCountTargets\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_25: {
        if FLECS_IDUpdateCountTargetsID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDUpdateCountTargetsID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/metrics.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                949 as ::core::ffi::c_uint,
                b"void FlecsMetricsImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut UpdateCountTargets_0: ecs_entity_t = FLECS_IDUpdateCountTargetsID_;
}

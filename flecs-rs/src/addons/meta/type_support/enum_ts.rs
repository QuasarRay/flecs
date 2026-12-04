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
    fn ecs_vec_init_w_dbg_info(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
        type_name: *const ::core::ffi::c_char,
    );
    fn ecs_vec_init_if(vec: *mut ecs_vec_t, size: ecs_size_t);
    fn ecs_vec_fini(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    );
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_remove_ordered(v: *mut ecs_vec_t, size: ecs_size_t, index: int32_t);
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_init_if(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get_deref_(
        map: *const ecs_map_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_insert_alloc(
        map: *mut ecs_map_t,
        elem_size: ecs_size_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_remove_free(map: *mut ecs_map_t, key: ecs_map_key_t);
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_default_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_suspend_readonly(
        world: *const ecs_world_t,
        state: *mut ecs_suspend_readonly_state_t,
    ) -> *mut ecs_world_t;
    fn flecs_resume_readonly(
        world: *mut ecs_world_t,
        state: *mut ecs_suspend_readonly_state_t,
    );
    static ECS_PAIR: ecs_id_t;
    static FLECS_IDEcsComponentID_: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsOnInstantiate: ecs_entity_t;
    static EcsDontInherit: ecs_entity_t;
    static EcsExclusive: ecs_entity_t;
    static EcsWith: ecs_entity_t;
    static EcsPairIsTag: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsOnAdd: ecs_entity_t;
    static EcsOnSet: ecs_entity_t;
    static EcsConstant: ecs_entity_t;
    fn ecs_get_stage(world: *const ecs_world_t, stage_id: int32_t) -> *mut ecs_world_t;
    fn ecs_new_low_id(world: *mut ecs_world_t) -> ecs_entity_t;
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
    fn ecs_get_mut_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn ecs_is_valid(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_get_target(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        rel: ecs_entity_t,
        index: int32_t,
    ) -> ecs_entity_t;
    fn ecs_get_name(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_set_scope(world: *mut ecs_world_t, scope: ecs_entity_t) -> ecs_entity_t;
    fn ecs_component_init(
        world: *mut ecs_world_t,
        desc: *const ecs_component_desc_t,
    ) -> ecs_entity_t;
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn ecs_set_hooks_id(
        world: *mut ecs_world_t,
        component: ecs_entity_t,
        hooks: *const ecs_type_hooks_t,
    );
    fn ecs_id_is_pair(component: ecs_id_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_observer_init(
        world: *mut ecs_world_t,
        desc: *const ecs_observer_desc_t,
    ) -> ecs_entity_t;
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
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
    static FLECS_IDEcsPrimitiveID_: ecs_entity_t;
    static FLECS_IDEcsEnumID_: ecs_entity_t;
    static FLECS_IDEcsBitmaskID_: ecs_entity_t;
    static FLECS_IDEcsConstantsID_: ecs_entity_t;
    static FLECS_IDecs_u32_tID_: ecs_entity_t;
    static FLECS_IDecs_u64_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_i64_tID_: ecs_entity_t;
    fn ecs_meta_cursor(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ecs_meta_cursor_t;
    fn ecs_meta_set_int(
        cursor: *mut ecs_meta_cursor_t,
        value: int64_t,
    ) -> ::core::ffi::c_int;
    fn ecs_meta_set_uint(
        cursor: *mut ecs_meta_cursor_t,
        value: uint64_t,
    ) -> ::core::ffi::c_int;
    fn ecs_meta_set_value(
        cursor: *mut ecs_meta_cursor_t,
        value: *const ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_init_type(
        world: *mut ecs_world_t,
        type_0: ecs_entity_t,
        kind: ecs_type_kind_t,
        size: ecs_size_t,
        alignment: ecs_size_t,
    ) -> ::core::ffi::c_int;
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
pub struct ecs_suspend_readonly_state_t {
    pub is_readonly: bool,
    pub scope: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_value_t {
    pub type_0: ecs_entity_t,
    pub ptr: *mut ::core::ffi::c_void,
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
pub struct EcsComponent {
    pub size: ecs_size_t,
    pub alignment: ecs_size_t,
}
pub type ecs_u32_t = uint32_t;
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
pub struct EcsPrimitive {
    pub kind: ecs_primitive_kind_t,
}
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
pub struct EcsEnum {
    pub underlying_type: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_bitmask_constant_t {
    pub name: *const ::core::ffi::c_char,
    pub value: ecs_flags64_t,
    pub _unused: int64_t,
    pub constant: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsBitmask {
    pub dummy_: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsConstants {
    pub constants: *mut ecs_map_t,
    pub ordered_constants: ecs_vec_t,
}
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
pub type ecs_meta_serialize_t = Option<
    unsafe extern "C" fn(
        *const ecs_serializer_t,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
pub struct ecs_enum_desc_t {
    pub entity: ecs_entity_t,
    pub constants: [ecs_enum_constant_t; 32],
    pub underlying_type: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_bitmask_desc_t {
    pub entity: ecs_entity_t,
    pub constants: [ecs_bitmask_constant_t; 32],
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_MEMBER_DESC_CACHE_SIZE: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
unsafe extern "C" fn flecs_constants_dtor(mut constants: *mut ecs_map_t) {
    let mut it: ecs_map_iter_t = ecs_map_iter(constants);
    while ecs_map_next(&raw mut it) {
        let mut c: *mut ecs_enum_constant_t = *it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_enum_constant_t;
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            (*c).name as uintptr_t as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(c as *mut ::core::ffi::c_void);
    }
    ecs_map_fini(constants);
}
unsafe extern "C" fn flecs_ordered_constants_dtor(
    mut ordered_constants: *mut ecs_vec_t,
) {
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        ordered_constants,
        ::core::mem::size_of::<ecs_enum_constant_t>() as ecs_size_t,
    );
}
unsafe extern "C" fn EcsConstants_ctor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsConstants = (_ptr as *mut EcsConstants).offset(i as isize)
            as *mut EcsConstants;
        (*ptr).constants = ecs_os_api
            .malloc_
            .expect(
                "non-null function pointer",
            )(::core::mem::size_of::<ecs_map_t>() as ecs_size_t) as *mut ecs_map_t;
        ecs_map_init((*ptr).constants, ::core::ptr::null_mut::<ecs_allocator_t>());
        ecs_vec_init_w_dbg_info(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*ptr).ordered_constants,
            ::core::mem::size_of::<ecs_enum_constant_t>() as ecs_size_t,
            0 as int32_t,
            b"vec<ecs_enum_constant_t>\0" as *const u8 as *const ::core::ffi::c_char,
        );
        i += 1;
    }
}
unsafe extern "C" fn EcsConstants_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsConstants = (_dst_ptr as *mut EcsConstants)
            .offset(i as isize) as *mut EcsConstants;
        let mut src: *mut EcsConstants = (_src_ptr as *mut EcsConstants)
            .offset(i as isize) as *mut EcsConstants;
        if !(*dst).constants.is_null() {
            flecs_constants_dtor((*dst).constants);
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )((*dst).constants as *mut ::core::ffi::c_void);
        }
        (*dst).constants = (*src).constants;
        (*src).constants = ::core::ptr::null_mut::<ecs_map_t>();
        flecs_ordered_constants_dtor(&raw mut (*dst).ordered_constants);
        (*dst).ordered_constants = (*src).ordered_constants;
        memset(
            &raw mut (*src).ordered_constants as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<ecs_vec_t>() as ecs_size_t as size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn EcsConstants_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsConstants = (_ptr as *mut EcsConstants).offset(i as isize)
            as *mut EcsConstants;
        if !(*ptr).constants.is_null() {
            flecs_constants_dtor((*ptr).constants);
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )((*ptr).constants as *mut ::core::ffi::c_void);
        }
        flecs_ordered_constants_dtor(&raw mut (*ptr).ordered_constants);
        i += 1;
    }
}
unsafe extern "C" fn flecs_constants_remove(
    mut ptr: *mut EcsConstants,
    mut entity: ecs_entity_t,
) {
    let mut constants: *mut ecs_enum_constant_t = ecs_vec_first(
        &raw mut (*ptr).ordered_constants,
    ) as *mut ecs_enum_constant_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*ptr).ordered_constants);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut c: *mut ecs_enum_constant_t = constants.offset(i as isize)
            as *mut ecs_enum_constant_t;
        if (*c).constant == entity {
            let mut key: ecs_map_key_t = (*c).value as ecs_map_key_t
                | (*c).value_unsigned as ecs_map_key_t;
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(
                (*c).name as uintptr_t as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
            );
            ecs_map_remove_free((*ptr).constants, key);
            ecs_vec_remove_ordered(
                &raw mut (*ptr).ordered_constants,
                ::core::mem::size_of::<ecs_enum_constant_t>() as ecs_size_t,
                i,
            );
            break;
        } else {
            i += 1;
        }
    }
}
unsafe extern "C" fn flecs_constants_insert(
    mut world: *mut ecs_world_t,
    mut ptr: *mut EcsConstants,
    mut entity: ecs_entity_t,
    mut value: int64_t,
    mut value_unsigned: uint64_t,
) -> ::core::ffi::c_int {
    let mut key: ecs_map_key_t = value as ecs_map_key_t
        | value_unsigned as ecs_map_key_t;
    let mut c: *mut ecs_enum_constant_t = ecs_map_get_deref_((*ptr).constants, key)
        as *mut ecs_enum_constant_t;
    if !c.is_null() {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            entity,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            91 as int32_t,
            b"conflicting constant value for '%s' (other is '%s')\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
            (*c).name,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    if (*ptr).constants.is_null() {
        (*ptr).constants = ecs_os_api
            .malloc_
            .expect(
                "non-null function pointer",
            )(::core::mem::size_of::<ecs_map_t>() as ecs_size_t) as *mut ecs_map_t;
        ecs_map_init((*ptr).constants, ::core::ptr::null_mut::<ecs_allocator_t>());
    }
    ecs_map_init_if((*ptr).constants, &raw mut (*world).allocator);
    c = ecs_map_insert_alloc(
        (*ptr).constants,
        ::core::mem::size_of::<ecs_enum_constant_t>() as ecs_size_t,
        key,
    ) as *mut ecs_enum_constant_t;
    *c = ecs_enum_constant_t {
        name: ecs_os_strdup_(ecs_get_name(world, entity)),
        value: value,
        value_unsigned: value_unsigned,
        constant: entity,
    };
    ecs_vec_init_if(
        &raw mut (*ptr).ordered_constants,
        ::core::mem::size_of::<ecs_enum_constant_t>() as ecs_size_t,
    );
    *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*ptr).ordered_constants,
        ::core::mem::size_of::<ecs_enum_constant_t>() as ecs_size_t,
    ) as *mut ecs_enum_constant_t) = *c;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_add_constant_to_enum(
    mut world: *mut ecs_world_t,
    mut type_0: ecs_entity_t,
    mut e: ecs_entity_t,
    mut constant_id: ecs_id_t,
) -> ::core::ffi::c_int {
    let mut eptr: *mut EcsEnum = ecs_ensure_id(
        world,
        type_0,
        FLECS_IDEcsEnumID_ as ecs_id_t,
        ::core::mem::size_of::<EcsEnum>() as size_t,
    ) as *mut EcsEnum;
    let mut ptr: *mut EcsConstants = ecs_ensure_id(
        world,
        type_0,
        FLECS_IDEcsConstantsID_ as ecs_id_t,
        ::core::mem::size_of::<EcsConstants>() as size_t,
    ) as *mut EcsConstants;
    let mut ut: ecs_entity_t = (*eptr).underlying_type;
    if ut == 0 {
        if ecs_id_is_pair(constant_id) {
            (*eptr).underlying_type = ecs_get_alive(
                world,
                constant_id as uint32_t as ecs_entity_t,
            );
            ut = (*eptr).underlying_type;
        } else {
            ut = FLECS_IDecs_i32_tID_;
        }
    }
    if !(ut != 0 as ecs_entity_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"ut != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            137 as int32_t,
            b"missing underlying type for enum\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ut != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"ut != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                137 as ::core::ffi::c_uint,
                b"int flecs_add_constant_to_enum(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut p: *const EcsPrimitive = ecs_get_id(
        world,
        ut,
        FLECS_IDEcsPrimitiveID_ as ecs_id_t,
    ) as *const EcsPrimitive;
    if p.is_null() {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            ut,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            142 as int32_t,
            b"underlying type '%s' must be a primitive type\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    let mut ut_is_unsigned: bool = false_0 != 0;
    let mut kind: ecs_primitive_kind_t = (*p).kind;
    if kind as ::core::ffi::c_uint == EcsU8 as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint
            == EcsU16 as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint
            == EcsU32 as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint
            == EcsU64 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ut_is_unsigned = true_0 != 0;
    }
    flecs_constants_remove(ptr, e);
    let mut value: int64_t = 0 as int64_t;
    let mut value_unsigned: uint64_t = 0 as uint64_t;
    let mut value_set: bool = false_0 != 0;
    if ecs_id_is_pair(constant_id) {
        let mut v: ecs_value_t = ecs_value_t {
            type_0: ut,
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        };
        v.ptr = ecs_get_mut_id(
            world,
            e,
            ECS_PAIR
                | (EcsConstant << 32 as ::core::ffi::c_int)
                    .wrapping_add(ut as uint32_t as ecs_id_t),
        );
        if v.ptr.is_null() {
            let mut has_pair: *mut ::core::ffi::c_char = ecs_id_str(world, constant_id);
            let mut expect_pair: *mut ::core::ffi::c_char = ecs_id_str(
                world,
                ECS_PAIR
                    | (EcsConstant << 32 as ::core::ffi::c_int)
                        .wrapping_add(ut as uint32_t as ecs_id_t),
            );
            let mut path_0: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                e,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                169 as int32_t,
                b"enum constant '%s' has incorrect value pair (expected %s, got %s)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                path_0,
                expect_pair,
                has_pair,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(path_0 as *mut ::core::ffi::c_void);
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(has_pair as *mut ::core::ffi::c_void);
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(expect_pair as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
        let mut c: ecs_meta_cursor_t = ecs_meta_cursor_t {
            world: ::core::ptr::null::<ecs_world_t>(),
            scope: [ecs_meta_scope_t {
                type_0: 0,
                ops: ::core::ptr::null_mut::<ecs_meta_op_t>(),
                ops_count: 0,
                ops_cur: 0,
                prev_depth: 0,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                opaque: ::core::ptr::null::<EcsOpaque>(),
                members: ::core::ptr::null_mut::<ecs_hashmap_t>(),
                is_collection: false,
                is_map: false,
                is_value: false,
                is_empty_scope: false,
                is_moved_scope: false,
                elem: 0,
                elem_count: 0,
            }; 32],
            depth: 0,
            valid: false,
            is_primitive_scope: false,
            lookup_action: None,
            lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        };
        if ut_is_unsigned {
            c = ecs_meta_cursor(
                world,
                FLECS_IDecs_u64_tID_,
                &raw mut value_unsigned as *mut ::core::ffi::c_void,
            );
        } else {
            c = ecs_meta_cursor(
                world,
                FLECS_IDecs_i64_tID_,
                &raw mut value as *mut ::core::ffi::c_void,
            );
        }
        if ecs_meta_set_value(&raw mut c, &raw mut v) != 0 {
            let mut path_1: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                e,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                185 as int32_t,
                b"failed to get constant value for '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                path_1,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(path_1 as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
        value_set = true_0 != 0;
    }
    if !value_set {
        let mut it: ecs_map_iter_t = ecs_map_iter((*ptr).constants);
        while ecs_map_next(&raw mut it) {
            let mut c_0: *mut ecs_enum_constant_t = *it
                .res
                .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void as *mut ecs_enum_constant_t;
            if ut_is_unsigned {
                if (*c_0).value_unsigned >= value_unsigned {
                    value_unsigned = (*c_0).value_unsigned.wrapping_add(1 as uint64_t);
                }
            } else if (*c_0).value >= value {
                value = (*c_0).value + 1 as int64_t;
            }
        }
    }
    if flecs_constants_insert(world, ptr, e, value, value_unsigned) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if !value_set {
        let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, ut as ecs_id_t);
        if ti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                214 as int32_t,
                b"underlying type is not a type\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !ti.is_null() {} else {
                __assert_fail(
                    b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    214 as ::core::ffi::c_uint,
                    b"int flecs_add_constant_to_enum(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut cptr: *mut ::core::ffi::c_void = ecs_ensure_id(
            ecs_get_stage(world, 0 as int32_t),
            e,
            ECS_PAIR
                | (EcsConstant << 32 as ::core::ffi::c_int)
                    .wrapping_add(ut as uint32_t as ecs_id_t),
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                flecs_signed_size_t__ != 0,
                (*ti).size < 0 as ecs_size_t,
                (*ti).size as uint64_t,
                b"illegal conversion from value (ti->size) to type size_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as size_t,
        );
        if cptr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                217 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !cptr.is_null() {} else {
                __assert_fail(
                    b"cptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    217 as ::core::ffi::c_uint,
                    b"int flecs_add_constant_to_enum(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut cur: ecs_meta_cursor_t = ecs_meta_cursor(world, ut, cptr);
        let mut ret: ::core::ffi::c_int = if ut_is_unsigned as ::core::ffi::c_int != 0 {
            ecs_meta_set_uint(&raw mut cur, value_unsigned)
        } else {
            ecs_meta_set_int(&raw mut cur, value)
        };
        if ret != 0 {
            let mut path_2: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                e,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                223 as int32_t,
                b"failed to assign value to constant '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                path_2,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(path_2 as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
    }
    ecs_modified_id(world, type_0, FLECS_IDEcsConstantsID_ as ecs_id_t);
    ecs_modified_id(world, type_0, FLECS_IDEcsEnumID_ as ecs_id_t);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_add_constant_to_bitmask(
    mut world: *mut ecs_world_t,
    mut type_0: ecs_entity_t,
    mut e: ecs_entity_t,
    mut constant_id: ecs_id_t,
) -> ::core::ffi::c_int {
    ecs_add_id(world, type_0, FLECS_IDEcsBitmaskID_ as ecs_id_t);
    let mut ptr: *mut EcsConstants = ecs_ensure_id(
        world,
        type_0,
        FLECS_IDEcsConstantsID_ as ecs_id_t,
        ::core::mem::size_of::<EcsConstants>() as size_t,
    ) as *mut EcsConstants;
    flecs_constants_remove(ptr, e);
    let mut value: uint32_t = 1 as uint32_t;
    if ecs_id_is_pair(constant_id) {
        if ecs_get_alive(world, constant_id as uint32_t as ecs_entity_t)
            != FLECS_IDecs_u32_tID_
        {
            let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                e,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                250 as int32_t,
                b"expected u32 type for bitmask constant '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                path,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
        let mut value_ptr: *const uint32_t = ecs_get_id(
            ecs_get_stage(world, 0 as int32_t),
            e,
            ECS_PAIR
                | (EcsConstant << 32 as ::core::ffi::c_int)
                    .wrapping_add(FLECS_IDecs_u32_tID_ as uint32_t as ecs_id_t),
        ) as *const uint32_t;
        if value_ptr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"value_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                257 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !value_ptr.is_null() {} else {
                __assert_fail(
                    b"value_ptr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    257 as ::core::ffi::c_uint,
                    b"int flecs_add_constant_to_bitmask(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        value = *value_ptr;
    } else {
        value = ((1 as ::core::ffi::c_uint)
            << (if !(*ptr).constants.is_null() {
                (*(*ptr).constants).count() as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as ecs_u32_t) as uint32_t;
    }
    if flecs_constants_insert(world, ptr, e, value as int64_t, 0 as uint64_t) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut cptr: *mut ecs_u32_t = ecs_ensure_id(
        ecs_get_stage(world, 0 as int32_t),
        e,
        ECS_PAIR
            | (EcsConstant << 32 as ::core::ffi::c_int)
                .wrapping_add(FLECS_IDecs_u32_tID_ as uint32_t as ecs_id_t),
        ::core::mem::size_of::<ecs_u32_t>() as size_t,
    ) as *mut ecs_u32_t;
    if cptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            269 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !cptr.is_null() {} else {
            __assert_fail(
                b"cptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                269 as ::core::ffi::c_uint,
                b"int flecs_add_constant_to_bitmask(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *cptr.offset(0 as ::core::ffi::c_int as isize) = value as ecs_u32_t;
    cptr = ecs_ensure_id(
        ecs_get_stage(world, 0 as int32_t),
        e,
        type_0 as ecs_id_t,
        ::core::mem::size_of::<uint32_t>() as size_t,
    ) as *mut ecs_u32_t;
    *cptr.offset(0 as ::core::ffi::c_int as isize) = value as ecs_u32_t;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_add_enum(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).world;
    let mut data: *mut EcsEnum = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsEnum>() as size_t,
        0 as int8_t,
    ) as *mut EcsEnum;
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = (*it).count as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        let mut e: ecs_entity_t = *(*it).entities.offset(i as isize);
        let mut underlying_type: ecs_entity_t = (*data.offset(i as isize))
            .underlying_type;
        if underlying_type == 0 {
            let ref mut fresh16 = (*data.offset(i as isize)).underlying_type;
            *fresh16 = FLECS_IDecs_i32_tID_;
            underlying_type = *fresh16;
        }
        let mut uc: *const EcsComponent = ecs_get_id(
            world,
            underlying_type,
            FLECS_IDEcsComponentID_ as ecs_id_t,
        ) as *const EcsComponent;
        if uc.is_null() {
            let mut str: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                underlying_type,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                295 as int32_t,
                b"underlying_type entity for enum '%s' is not a type\0" as *const u8
                    as *const ::core::ffi::c_char,
                str,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
        } else if !(flecs_init_type(
            (*it).stage,
            e,
            EcsEnumType,
            (*uc).size,
            (*uc).alignment,
        ) != 0)
        {
            ecs_add_id((*it).stage, e, EcsExclusive as ecs_id_t);
            ecs_add_id((*it).stage, e, EcsOneOf as ecs_id_t);
            ecs_add_id((*it).stage, e, EcsPairIsTag as ecs_id_t);
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_add_bitmask(mut it: *mut ecs_iter_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = (*it).count as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        let mut e: ecs_entity_t = *(*it).entities.offset(i as isize);
        flecs_init_type(
            (*it).stage,
            e,
            EcsBitmaskType,
            ::core::mem::size_of::<ecs_u32_t>() as ecs_size_t,
            ::core::mem::align_of::<ecs_u32_t>() as int64_t as ecs_size_t,
        ) != 0;
        i += 1;
    }
}
unsafe extern "C" fn flecs_add_constant(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).world;
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = (*it).count as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        let mut e: ecs_entity_t = *(*it).entities.offset(i as isize);
        let mut parent: ecs_entity_t = ecs_get_target(
            world,
            e,
            EcsChildOf,
            0 as int32_t,
        );
        if parent == 0 {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                332 as int32_t,
                b"missing parent for constant '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                ecs_get_name(world, e),
            );
        } else if ecs_has_id(world, parent, FLECS_IDEcsEnumID_ as ecs_id_t) {
            flecs_add_constant_to_enum(world, parent, e, (*it).event_id);
        } else if ecs_has_id(world, parent, FLECS_IDEcsBitmaskID_ as ecs_id_t) {
            flecs_add_constant_to_bitmask(world, parent, e, (*it).event_id);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_enum_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_enum_desc_t,
) -> ecs_entity_t {
    let mut rs: ecs_suspend_readonly_state_t = ecs_suspend_readonly_state_t {
        is_readonly: false,
        scope: 0,
    };
    world = flecs_suspend_readonly(world, &raw mut rs);
    let mut t: ecs_entity_t = (*desc).entity;
    if t == 0 {
        t = ecs_new_low_id(world);
    }
    let mut underlying: ecs_entity_t = (*desc).underlying_type;
    if underlying == 0 {
        underlying = FLECS_IDecs_i32_tID_;
    }
    if !ecs_is_valid(world, underlying) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_valid(world, underlying)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            363 as int32_t,
            b"invalid underlying type for enum\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_is_valid(world, underlying) {} else {
            __assert_fail(
                b"ecs_is_valid(world, underlying)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                363 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_enum_init(ecs_world_t *, const ecs_enum_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut p: *const EcsPrimitive = ecs_get_id(
        world,
        underlying,
        FLECS_IDEcsPrimitiveID_ as ecs_id_t,
    ) as *const EcsPrimitive;
    if p.is_null() {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            underlying,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            368 as int32_t,
            b"underlying type '%s' must be a primitive type\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
        return 0 as ecs_entity_t;
    }
    let mut ut_is_unsigned: bool = false_0 != 0;
    let mut kind: ecs_primitive_kind_t = (*p).kind;
    if kind as ::core::ffi::c_uint == EcsU8 as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint
            == EcsU16 as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint
            == EcsU32 as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint
            == EcsU64 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ut_is_unsigned = true_0 != 0;
    }
    let mut enum_data: *mut EcsEnum = ecs_ensure_id(
        world,
        t,
        FLECS_IDEcsEnumID_ as ecs_id_t,
        ::core::mem::size_of::<EcsEnum>() as size_t,
    ) as *mut EcsEnum;
    (*enum_data).underlying_type = underlying;
    ecs_modified_id(world, t, FLECS_IDEcsEnumID_ as ecs_id_t);
    let mut old_scope: ecs_entity_t = ecs_set_scope(world, t);
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < ECS_MEMBER_DESC_CACHE_SIZE {
        let mut m_desc: *const ecs_enum_constant_t = (&raw const (*desc).constants
            as *const ecs_enum_constant_t)
            .offset(i as isize) as *const ecs_enum_constant_t;
        if (*m_desc).name.is_null() {
            break;
        }
        let mut fresh0: ecs_entity_desc_t = ecs_entity_desc_t {
            _canary: 0,
            id: 0,
            parent: 0,
            name: (*m_desc).name,
            sep: ::core::ptr::null::<::core::ffi::c_char>(),
            root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
            symbol: ::core::ptr::null::<::core::ffi::c_char>(),
            use_low_id: false,
        };
        let mut c: ecs_entity_t = ecs_entity_init(world, &raw mut fresh0);
        if (*m_desc).value == 0 && (*m_desc).value_unsigned == 0 {
            ecs_add_id(world, c, EcsConstant as ecs_id_t);
        } else {
            let mut ti: *const ecs_type_info_t = ecs_get_type_info(
                world,
                underlying as ecs_id_t,
            );
            if ti.is_null() {
                ecs_assert_log_(
                    2 as int32_t,
                    b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    401 as int32_t,
                    b"underlying type is not a type\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if !ti.is_null() {} else {
                    __assert_fail(
                        b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        401 as ::core::ffi::c_uint,
                        b"ecs_entity_t ecs_enum_init(ecs_world_t *, const ecs_enum_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut ptr: *mut ::core::ffi::c_void = ecs_ensure_id(
                world,
                c,
                ECS_PAIR
                    | (EcsConstant << 32 as ::core::ffi::c_int)
                        .wrapping_add(underlying as uint32_t as ecs_id_t),
                flecs_ito_(
                    ::core::mem::size_of::<size_t>() as size_t,
                    flecs_signed_size_t__ != 0,
                    (*ti).size < 0 as ecs_size_t,
                    (*ti).size as uint64_t,
                    b"illegal conversion from value (ti->size) to type size_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as size_t,
            );
            if ptr.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    404 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_1: {
                if !ptr.is_null() {} else {
                    __assert_fail(
                        b"ptr != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        404 as ::core::ffi::c_uint,
                        b"ecs_entity_t ecs_enum_init(ecs_world_t *, const ecs_enum_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut cur: ecs_meta_cursor_t = ecs_meta_cursor(world, underlying, ptr);
            let mut ret: ::core::ffi::c_int = 0;
            if (*m_desc).value != 0 {
                if ut_is_unsigned {
                    let mut path_0: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        c,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        412 as int32_t,
                        b"use desc::value_unsigned for constant '%s' which has an unsigned underlying type\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        path_0,
                    );
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(path_0 as *mut ::core::ffi::c_void);
                    return 0 as ecs_entity_t;
                }
                ret = ecs_meta_set_int(&raw mut cur, (*m_desc).value);
            } else {
                if !ut_is_unsigned {
                    let mut path_1: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        c,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        422 as int32_t,
                        b"use desc::value for constant '%s' which has a signed underlying type\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        path_1,
                    );
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(path_1 as *mut ::core::ffi::c_void);
                    return 0 as ecs_entity_t;
                }
                ret = ecs_meta_set_uint(&raw mut cur, (*m_desc).value_unsigned);
            }
            if ret != 0 {
                let mut type_str: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    t,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                let mut utype_str: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    underlying,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    434 as int32_t,
                    b"value for constant '%s' for enum '%s' is not valid for underlying type '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    type_str,
                    utype_str,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(utype_str as *mut ::core::ffi::c_void);
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(type_str as *mut ::core::ffi::c_void);
            } else {
                ecs_modified_id(
                    world,
                    c,
                    ECS_PAIR
                        | (EcsConstant << 32 as ::core::ffi::c_int)
                            .wrapping_add(underlying as uint32_t as ecs_id_t),
                );
            }
        }
        i += 1;
    }
    ecs_set_scope(world, old_scope);
    flecs_resume_readonly(world, &raw mut rs);
    if i == 0 as ::core::ffi::c_int {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            448 as int32_t,
            b"enum '%s' has no constants\0" as *const u8 as *const ::core::ffi::c_char,
            ecs_get_name(world, t),
        );
        ecs_delete(world, t);
        return 0 as ecs_entity_t;
    }
    return t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_bitmask_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_bitmask_desc_t,
) -> ecs_entity_t {
    let mut rs: ecs_suspend_readonly_state_t = ecs_suspend_readonly_state_t {
        is_readonly: false,
        scope: 0,
    };
    world = flecs_suspend_readonly(world, &raw mut rs);
    let mut t: ecs_entity_t = (*desc).entity;
    if t == 0 {
        t = ecs_new_low_id(world);
    }
    ecs_add_id(world, t, FLECS_IDEcsBitmaskID_ as ecs_id_t);
    let mut old_scope: ecs_entity_t = ecs_set_scope(world, t);
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < ECS_MEMBER_DESC_CACHE_SIZE {
        let mut m_desc: *const ecs_bitmask_constant_t = (&raw const (*desc).constants
            as *const ecs_bitmask_constant_t)
            .offset(i as isize) as *const ecs_bitmask_constant_t;
        if (*m_desc).name.is_null() {
            break;
        }
        let mut fresh1: ecs_entity_desc_t = ecs_entity_desc_t {
            _canary: 0,
            id: 0,
            parent: 0,
            name: (*m_desc).name,
            sep: ::core::ptr::null::<::core::ffi::c_char>(),
            root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
            symbol: ::core::ptr::null::<::core::ffi::c_char>(),
            use_low_id: false,
        };
        let mut c: ecs_entity_t = ecs_entity_init(world, &raw mut fresh1);
        if (*m_desc).value == 0 {
            ecs_add_id(world, c, EcsConstant as ecs_id_t);
        } else {
            let mut fresh2: ecs_u32_t = (flecs_ito_
                as unsafe extern "C" fn(
                    size_t,
                    bool,
                    bool,
                    uint64_t,
                    *const ::core::ffi::c_char,
                ) -> uint64_t)(
                ::core::mem::size_of::<uint32_t>() as size_t,
                0 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
                (*m_desc).value,
                b"illegal conversion from value (m_desc->value) to type uint32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as uint32_t;
            ecs_set_id(
                world,
                c,
                ECS_PAIR
                    | (EcsConstant << 32 as ::core::ffi::c_int)
                        .wrapping_add(FLECS_IDecs_u32_tID_ as uint32_t as ecs_id_t),
                ::core::mem::size_of::<ecs_u32_t>() as size_t,
                &raw mut fresh2 as *const ::core::ffi::c_void,
            );
        }
        i += 1;
    }
    ecs_set_scope(world, old_scope);
    flecs_resume_readonly(world, &raw mut rs);
    if i == 0 as ::core::ffi::c_int {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            495 as int32_t,
            b"bitmask '%s' has no constants\0" as *const u8
                as *const ::core::ffi::c_char,
            ecs_get_name(world, t),
        );
        ecs_delete(world, t);
        return 0 as ecs_entity_t;
    }
    return t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_constant_to_entity_id(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
    mut value: int64_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            508 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                508 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_constant_to_entity_id(const ecs_world_t *, ecs_entity_t, int64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            509 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/type_support/enum_ts.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                509 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_constant_to_entity_id(const ecs_world_t *, ecs_entity_t, int64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ptr: *const EcsConstants = ecs_get_id(
        world,
        type_0,
        FLECS_IDEcsConstantsID_ as ecs_id_t,
    ) as *const EcsConstants;
    if ptr.is_null() || (*ptr).constants.is_null() {
        return 0 as ecs_entity_t;
    }
    let mut c: *const ecs_enum_constant_t = ecs_map_get_deref_(
        (*ptr).constants,
        value as ecs_map_key_t,
    ) as *mut ecs_enum_constant_t;
    if c.is_null() {
        return 0 as ecs_entity_t;
    }
    return (*c).constant;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_enum_init(mut world: *mut ecs_world_t) {
    let mut fresh3: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: FLECS_IDEcsEnumID_,
        parent: 0,
        name: b"enum\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: b"EcsEnum\0" as *const u8 as *const ::core::ffi::c_char,
        use_low_id: false,
    };
    let mut enum_component: ecs_entity_t = ecs_entity_init(world, &raw mut fresh3);
    ecs_add_id(
        world,
        enum_component,
        ECS_PAIR
            | (EcsOnInstantiate << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    let mut fresh4: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0,
        entity: enum_component,
        type_0: ecs_type_info_t {
            size: ::core::mem::size_of::<EcsEnum>() as ecs_size_t,
            alignment: ::core::mem::align_of::<EcsEnum>() as int64_t as ecs_size_t,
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
    ecs_component_init(world, &raw mut fresh4);
    let mut fresh5: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: FLECS_IDEcsBitmaskID_,
        parent: 0,
        name: b"bitmask\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: b"EcsBitmask\0" as *const u8 as *const ::core::ffi::c_char,
        use_low_id: false,
    };
    let mut bitmask: ecs_entity_t = ecs_entity_init(world, &raw mut fresh5);
    ecs_add_id(
        world,
        bitmask,
        ECS_PAIR
            | (EcsOnInstantiate << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    let mut fresh6: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0,
        entity: bitmask,
        type_0: ecs_type_info_t {
            size: ::core::mem::size_of::<EcsBitmask>() as ecs_size_t,
            alignment: ::core::mem::align_of::<EcsBitmask>() as int64_t as ecs_size_t,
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
    ecs_component_init(world, &raw mut fresh6);
    let mut fresh7: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: FLECS_IDEcsConstantsID_,
        parent: 0,
        name: b"constants\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: b"EcsConstants\0" as *const u8 as *const ::core::ffi::c_char,
        use_low_id: false,
    };
    let mut constants: ecs_entity_t = ecs_entity_init(world, &raw mut fresh7);
    ecs_add_id(
        world,
        constants,
        ECS_PAIR
            | (EcsOnInstantiate << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    let mut fresh8: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0,
        entity: constants,
        type_0: ecs_type_info_t {
            size: ::core::mem::size_of::<EcsConstants>() as ecs_size_t,
            alignment: ::core::mem::align_of::<EcsConstants>() as int64_t as ecs_size_t,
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
    ecs_component_init(world, &raw mut fresh8);
    let mut fresh9: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsEnumID_, &raw mut fresh9);
    let mut fresh10: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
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
    };
    ecs_set_hooks_id(world, FLECS_IDEcsBitmaskID_, &raw mut fresh10);
    let mut fresh11: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            EcsConstants_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsConstants_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsConstants_move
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
        flags: ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as ecs_flags32_t,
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
    ecs_set_hooks_id(world, FLECS_IDEcsConstantsID_, &raw mut fresh11);
    ecs_add_id(
        world,
        FLECS_IDEcsEnumID_,
        ECS_PAIR
            | (EcsWith << 32 as ::core::ffi::c_int)
                .wrapping_add(FLECS_IDEcsConstantsID_ as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        FLECS_IDEcsBitmaskID_,
        ECS_PAIR
            | (EcsWith << 32 as ::core::ffi::c_int)
                .wrapping_add(FLECS_IDEcsConstantsID_ as uint32_t as ecs_id_t),
    );
    let mut fresh12: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: FLECS_IDEcsEnumID_ as ecs_id_t,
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
        callback: Some(flecs_add_enum as unsafe extern "C" fn(*mut ecs_iter_t) -> ()),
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
    ecs_observer_init(world, &raw mut fresh12);
    let mut fresh13: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: FLECS_IDEcsBitmaskID_ as ecs_id_t,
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
        yield_existing: false,
        global_observer: 1 as ::core::ffi::c_int != 0,
        callback: Some(flecs_add_bitmask as unsafe extern "C" fn(*mut ecs_iter_t) -> ()),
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
    ecs_observer_init(world, &raw mut fresh13);
    let mut fresh14: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: EcsConstant as ecs_id_t,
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
        yield_existing: false,
        global_observer: 1 as ::core::ffi::c_int != 0,
        callback: Some(
            flecs_add_constant as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ),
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
    ecs_observer_init(world, &raw mut fresh14);
    let mut fresh15: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: ECS_PAIR
                        | (EcsConstant << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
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
        callback: Some(
            flecs_add_constant as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ),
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
    ecs_observer_init(world, &raw mut fresh15);
}

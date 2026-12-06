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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_vec_last(vec: *const ecs_vec_t, size: ecs_size_t) -> *mut ::core::ffi::c_void;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_components_get(world: *const ecs_world_t, id: ecs_id_t)
        -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsComponentID_: ecs_entity_t;
    static FLECS_IDEcsIdentifierID_: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsName: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsPredEq: ecs_entity_t;
    static EcsPredMatch: ecs_entity_t;
    static EcsScopeOpen: ecs_entity_t;
    static EcsScopeClose: ecs_entity_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_get_type(world: *const ecs_world_t, entity: ecs_entity_t) -> *const ecs_type_t;
    fn ecs_has_id(world: *const ecs_world_t, entity: ecs_entity_t, component: ecs_id_t) -> bool;
    fn ecs_get_parent(world: *const ecs_world_t, entity: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_name(world: *const ecs_world_t, entity: ecs_entity_t) -> *const ::core::ffi::c_char;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_term_ref_is_set(ref_0: *const ecs_term_ref_t) -> bool;
    fn ecs_query_var_name(query: *const ecs_query_t, var_id: int32_t)
        -> *const ::core::ffi::c_char;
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
    static FLECS_IDEcsMemberID_: ecs_entity_t;
    fn flecs_name_index_is_init(hm: *const ecs_hashmap_t) -> bool;
    fn flecs_name_index_find(
        map: *const ecs_hashmap_t,
        name: *const ::core::ffi::c_char,
        length: ecs_size_t,
        hash: uint64_t,
    ) -> uint64_t;
    fn flecs_query_write(var_id: ecs_var_id_t, written: *mut uint64_t);
    fn flecs_query_write_ctx(
        var_id: ecs_var_id_t,
        ctx: *mut ecs_query_compile_ctx_t,
        cond_write: bool,
    );
    fn flecs_query_add_var(
        query: *mut ecs_query_impl_t,
        name: *const ::core::ffi::c_char,
        vars: *mut ecs_vec_t,
        kind: ecs_var_kind_t,
    ) -> ecs_var_id_t;
    fn flecs_utovar(val: uint64_t) -> ecs_var_id_t;
    fn flecs_itolbl(val: int64_t) -> ecs_query_lbl_t;
    fn flecs_itovar(val: int64_t) -> ecs_var_id_t;
    fn flecs_term_ref_var_name(ref_0: *mut ecs_term_ref_t) -> *const ::core::ffi::c_char;
    fn flecs_term_ref_is_wildcard(ref_0: *mut ecs_term_ref_t) -> bool;
    fn flecs_term_is_builtin_pred(term: *mut ecs_term_t) -> bool;
    fn flecs_term_is_or(q: *const ecs_query_t, term: *const ecs_term_t) -> bool;
    fn flecs_query_ref_flags(flags: ecs_flags16_t, kind: ecs_flags16_t) -> ecs_flags16_t;
    fn flecs_query_is_written(var_id: ecs_var_id_t, written: uint64_t) -> bool;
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
    unsafe extern "C" fn(*const ecs_stage_t, *const ecs_vec_t, *mut ::core::ffi::c_void) -> (),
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
pub type ecs_hash_value_action_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t>;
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
    pub __0: *mut ecs_table__t,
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
pub type ecs_on_validate_t =
    Option<unsafe extern "C" fn(*mut ecs_world_t, ecs_entity_t, *mut ::core::ffi::c_void) -> bool>;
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
pub type ecs_xtor_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, int32_t, *const ecs_type_info_t) -> ()>;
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
pub type ecs_os_api_malloc_t = Option<unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_free_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type ecs_os_api_realloc_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_calloc_t = Option<unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_strdup_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char>;
pub type ecs_os_thread_callback_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_thread_new_t = Option<
    unsafe extern "C" fn(ecs_os_thread_callback_t, *mut ::core::ffi::c_void) -> ecs_os_thread_t,
>;
pub type ecs_os_api_thread_join_t =
    Option<unsafe extern "C" fn(ecs_os_thread_t) -> *mut ::core::ffi::c_void>;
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
pub type ecs_os_api_cond_wait_t = Option<unsafe extern "C" fn(ecs_os_cond_t, ecs_os_mutex_t) -> ()>;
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
pub type ecs_os_api_dlopen_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ecs_os_dl_t>;
pub type ecs_os_api_dlproc_t =
    Option<unsafe extern "C" fn(ecs_os_dl_t, *const ::core::ffi::c_char) -> ecs_os_proc_t>;
pub type ecs_os_api_dlclose_t = Option<unsafe extern "C" fn(ecs_os_dl_t) -> ()>;
pub type ecs_os_api_module_to_path_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char>;
pub type ecs_os_api_fopen_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, *const ::core::ffi::c_char) -> *mut FILE,
>;
pub type ecs_os_api_fclose_t = Option<unsafe extern "C" fn(*mut FILE) -> ()>;
pub type ecs_os_api_fread_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t>;
pub type ecs_os_api_fwrite_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t>;
pub type ecs_os_api_mkdir_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>;
pub type ecs_os_api_remove_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>;
pub type ecs_os_api_perf_trace_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, *const ::core::ffi::c_char) -> (),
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
pub type flecs_poly_dtor_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub struct EcsComponent {
    pub size: ecs_size_t,
    pub alignment: ecs_size_t,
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
pub type ecs_write_flags_t = ecs_flags64_t;
pub type ecs_var_kind_t = ::core::ffi::c_uint;
pub const EcsVarAny: ecs_var_kind_t = 2;
pub const EcsVarTable: ecs_var_kind_t = 1;
pub const EcsVarEntity: ecs_var_kind_t = 0;
pub type ecs_query_op_kind_t = ::core::ffi::c_uint;
pub const EcsQueryNothing: ecs_query_op_kind_t = 64;
pub const EcsQueryYield: ecs_query_op_kind_t = 63;
pub const EcsQueryPairEq: ecs_query_op_kind_t = 62;
pub const EcsQueryContain: ecs_query_op_kind_t = 61;
pub const EcsQuerySetId: ecs_query_op_kind_t = 60;
pub const EcsQuerySetIds: ecs_query_op_kind_t = 59;
pub const EcsQuerySetFixed: ecs_query_op_kind_t = 58;
pub const EcsQuerySetThis: ecs_query_op_kind_t = 57;
pub const EcsQuerySetVars: ecs_query_op_kind_t = 56;
pub const EcsQueryLookup: ecs_query_op_kind_t = 55;
pub const EcsQueryChildrenWc: ecs_query_op_kind_t = 54;
pub const EcsQueryChildren: ecs_query_op_kind_t = 53;
pub const EcsQueryTreeSelfUpNot: ecs_query_op_kind_t = 52;
pub const EcsQueryTreeUpNot: ecs_query_op_kind_t = 51;
pub const EcsQueryTreeSelfUpPost: ecs_query_op_kind_t = 50;
pub const EcsQueryTreeUpPost: ecs_query_op_kind_t = 49;
pub const EcsQueryTreeSelfUpPre: ecs_query_op_kind_t = 48;
pub const EcsQueryTreeUpPre: ecs_query_op_kind_t = 47;
pub const EcsQueryTreePost: ecs_query_op_kind_t = 46;
pub const EcsQueryTreePre: ecs_query_op_kind_t = 45;
pub const EcsQueryTreeWith: ecs_query_op_kind_t = 44;
pub const EcsQueryTreeWildcard: ecs_query_op_kind_t = 43;
pub const EcsQueryTree: ecs_query_op_kind_t = 42;
pub const EcsQuerySparseWith: ecs_query_op_kind_t = 41;
pub const EcsQuerySparseUp: ecs_query_op_kind_t = 40;
pub const EcsQuerySparseSelfUp: ecs_query_op_kind_t = 39;
pub const EcsQuerySparseNot: ecs_query_op_kind_t = 38;
pub const EcsQuerySparse: ecs_query_op_kind_t = 37;
pub const EcsQueryToggleOption: ecs_query_op_kind_t = 36;
pub const EcsQueryToggle: ecs_query_op_kind_t = 35;
pub const EcsQueryMemberNeq: ecs_query_op_kind_t = 34;
pub const EcsQueryMemberEq: ecs_query_op_kind_t = 33;
pub const EcsQueryPredNeqMatch: ecs_query_op_kind_t = 32;
pub const EcsQueryPredEqMatch: ecs_query_op_kind_t = 31;
pub const EcsQueryPredNeqName: ecs_query_op_kind_t = 30;
pub const EcsQueryPredEqName: ecs_query_op_kind_t = 29;
pub const EcsQueryPredNeq: ecs_query_op_kind_t = 28;
pub const EcsQueryPredEq: ecs_query_op_kind_t = 27;
pub const EcsQueryEnd: ecs_query_op_kind_t = 26;
pub const EcsQueryNot: ecs_query_op_kind_t = 25;
pub const EcsQueryIfSet: ecs_query_op_kind_t = 24;
pub const EcsQueryIfVar: ecs_query_op_kind_t = 23;
pub const EcsQueryOptional: ecs_query_op_kind_t = 22;
pub const EcsQueryOr: ecs_query_op_kind_t = 21;
pub const EcsQueryReset: ecs_query_op_kind_t = 20;
pub const EcsQueryEach: ecs_query_op_kind_t = 19;
pub const EcsQueryIdsAll: ecs_query_op_kind_t = 18;
pub const EcsQueryIdsLeft: ecs_query_op_kind_t = 17;
pub const EcsQueryIdsRight: ecs_query_op_kind_t = 16;
pub const EcsQueryIds: ecs_query_op_kind_t = 15;
pub const EcsQueryNotFrom: ecs_query_op_kind_t = 14;
pub const EcsQueryOrFrom: ecs_query_op_kind_t = 13;
pub const EcsQueryAndFrom: ecs_query_op_kind_t = 12;
pub const EcsQueryTrav: ecs_query_op_kind_t = 11;
pub const EcsQueryWithWcTgt: ecs_query_op_kind_t = 10;
pub const EcsQueryWith: ecs_query_op_kind_t = 9;
pub const EcsQuerySelfUp: ecs_query_op_kind_t = 8;
pub const EcsQueryUp: ecs_query_op_kind_t = 7;
pub const EcsQueryIsCache: ecs_query_op_kind_t = 6;
pub const EcsQueryCache: ecs_query_op_kind_t = 5;
pub const EcsQueryTriv: ecs_query_op_kind_t = 4;
pub const EcsQueryAndWcTgt: ecs_query_op_kind_t = 3;
pub const EcsQueryAndAny: ecs_query_op_kind_t = 2;
pub const EcsQueryAnd: ecs_query_op_kind_t = 1;
pub const EcsQueryAll: ecs_query_op_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_compile_ctrlflow_t {
    pub lbl_query: ecs_query_lbl_t,
    pub lbl_begin: ecs_query_lbl_t,
    pub lbl_cond_eval: ecs_query_lbl_t,
    pub written_or: ecs_write_flags_t,
    pub cond_written_or: ecs_write_flags_t,
    pub src_or: ecs_query_ref_t,
    pub src_written_or: bool,
    pub in_or: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_compile_ctx_t {
    pub ops: *mut ecs_vec_t,
    pub written: ecs_write_flags_t,
    pub cond_written: ecs_write_flags_t,
    pub ctrlflow: [ecs_query_compile_ctrlflow_t; 8],
    pub cur: *mut ecs_query_compile_ctrlflow_t,
    pub scope: int32_t,
    pub scope_is_not: ecs_flags32_t,
    pub oper: ecs_oper_kind_t,
    pub skipped: int32_t,
}
pub const EcsIdOnInstantiateDontInherit: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int;
pub const EcsQueryHasTableThisVar: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 26 as ::core::ffi::c_uint;
pub const EcsQueryNested: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 29 as ::core::ffi::c_uint;
pub const EcsTermMatchAny: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 0 as ::core::ffi::c_int;
pub const EcsTermMatchAnySrc: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_int;
pub const EcsTermTransitive: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int;
pub const EcsTermIdInherited: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int;
pub const EcsTermIsCacheable: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int;
pub const EcsTermIsMember: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int;
pub const EcsTermIsToggle: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 9 as ::core::ffi::c_int;
pub const EcsTermDontFragment: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 12 as ::core::ffi::c_int;
pub const EcsTermNonFragmentingChildOf: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 13 as ::core::ffi::c_int;
pub const EcsTableIsPrefab: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint;
pub const EcsTableIsDisabled: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 9 as ::core::ffi::c_uint;
pub const EcsTableNotQueryable: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 10 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong =
    (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const EcsSelf: ::core::ffi::c_ulonglong =
    (1 as ::core::ffi::c_ulonglong) << 63 as ::core::ffi::c_int;
pub const EcsUp: ::core::ffi::c_ulonglong =
    (1 as ::core::ffi::c_ulonglong) << 62 as ::core::ffi::c_int;
pub const EcsTrav: ::core::ffi::c_ulonglong =
    (1 as ::core::ffi::c_ulonglong) << 61 as ::core::ffi::c_int;
pub const EcsCascade: ::core::ffi::c_ulonglong =
    (1 as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const EcsDesc: ::core::ffi::c_ulonglong =
    (1 as ::core::ffi::c_ulonglong) << 59 as ::core::ffi::c_int;
pub const EcsIsVariable: ::core::ffi::c_ulonglong =
    (1 as ::core::ffi::c_ulonglong) << 58 as ::core::ffi::c_int;
pub const EcsIsEntity: ::core::ffi::c_ulonglong =
    (1 as ::core::ffi::c_ulonglong) << 57 as ::core::ffi::c_int;
pub const EcsIsName: ::core::ffi::c_ulonglong =
    (1 as ::core::ffi::c_ulonglong) << 56 as ::core::ffi::c_int;
pub const EcsTraverseFlags: ::core::ffi::c_ulonglong =
    EcsSelf | EcsUp | EcsTrav | EcsCascade | EcsDesc;
pub const EcsTermRefFlags: ::core::ffi::c_ulonglong =
    EcsTraverseFlags | EcsIsVariable | EcsIsEntity | EcsIsName;
pub const EcsQueryMatchPrefab: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint;
pub const EcsQueryMatchDisabled: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_uint;
pub const EcsVarNone: ecs_var_id_t = -(1 as ::core::ffi::c_int) as ecs_var_id_t;
pub const EcsQueryIsEntity: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const EcsQueryIsVar: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const EcsQueryIsSelf: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const EcsQueryIsValuePair: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const EcsQuerySrc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EcsQueryFirst: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EcsQuerySecond: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const flecs_signed_int8_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_int16_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint8_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_uint64_t__: ::core::ffi::c_int = false_0;
#[no_mangle]
pub unsafe extern "C" fn flecs_query_find_var_id(
    mut query: *const ecs_query_impl_t,
    mut name: *const ::core::ffi::c_char,
    mut kind: ecs_var_kind_t,
) -> ecs_var_id_t {
    if name.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            15 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !name.is_null() {
        } else {
            __assert_fail(
                b"name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                15 as ::core::ffi::c_uint,
                b"ecs_var_id_t flecs_query_find_var_id(const ecs_query_impl_t *, const char *, ecs_var_kind_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if kind as ::core::ffi::c_uint == EcsVarTable as ::core::ffi::c_int as ::core::ffi::c_uint {
        if strcmp(name, b"this\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            if (*query).pub_0.flags & EcsQueryHasTableThisVar as ecs_flags32_t != 0 {
                return 0 as ecs_var_id_t;
            } else {
                return EcsVarNone;
            }
        }
        if !flecs_name_index_is_init(&raw const (*query).tvar_index) {
            return EcsVarNone;
        }
        let mut index: uint64_t = flecs_name_index_find(
            &raw const (*query).tvar_index,
            name,
            0 as ecs_size_t,
            0 as uint64_t,
        );
        if index == 0 as uint64_t {
            return EcsVarNone;
        }
        return flecs_utovar(index);
    }
    if kind as ::core::ffi::c_uint == EcsVarEntity as ::core::ffi::c_int as ::core::ffi::c_uint {
        if !flecs_name_index_is_init(&raw const (*query).evar_index) {
            return EcsVarNone;
        }
        let mut index_0: uint64_t = flecs_name_index_find(
            &raw const (*query).evar_index,
            name,
            0 as ecs_size_t,
            0 as uint64_t,
        );
        if index_0 == 0 as uint64_t {
            return EcsVarNone;
        }
        return flecs_utovar(index_0);
    }
    if !(kind as ::core::ffi::c_uint == EcsVarAny as ::core::ffi::c_int as ::core::ffi::c_uint) {
        ecs_assert_log_(
            7 as int32_t,
            b"kind == EcsVarAny\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            53 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if kind as ::core::ffi::c_uint == EcsVarAny as ::core::ffi::c_int as ::core::ffi::c_uint {
        } else {
            __assert_fail(
                b"kind == EcsVarAny\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                53 as ::core::ffi::c_uint,
                b"ecs_var_id_t flecs_query_find_var_id(const ecs_query_impl_t *, const char *, ecs_var_kind_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut index_1: ecs_var_id_t = flecs_query_find_var_id(query, name, EcsVarEntity);
    if index_1 as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int {
        return index_1;
    }
    return flecs_query_find_var_id(query, name, EcsVarTable);
}
pub const FlecsRuleOrMarker: int16_t = -(2 as ::core::ffi::c_int) as int16_t;
unsafe extern "C" fn flecs_query_most_specific_var(
    mut query: *mut ecs_query_impl_t,
    mut name: *const ::core::ffi::c_char,
    mut kind: ecs_var_kind_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> ecs_var_id_t {
    if kind as ::core::ffi::c_uint == EcsVarTable as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint == EcsVarEntity as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return flecs_query_find_var_id(query, name, kind);
    }
    let mut evar: ecs_var_id_t = flecs_query_find_var_id(query, name, EcsVarEntity);
    if evar as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int
        && flecs_query_is_written(evar, (*ctx).written as uint64_t as uint64_t)
            as ::core::ffi::c_int
            != 0
    {
        return evar;
    }
    let mut tvar: ecs_var_id_t = flecs_query_find_var_id(query, name, EcsVarTable);
    if tvar as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int
        && !flecs_query_is_written(tvar, (*ctx).written as uint64_t as uint64_t)
    {
        return tvar;
    }
    if tvar as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int {
        return tvar;
    } else {
        return evar;
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_op_insert(
    mut op: *mut ecs_query_op_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> ecs_query_lbl_t {
    let mut elem: *mut ecs_query_op_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        (*ctx).ops,
        ::core::mem::size_of::<ecs_query_op_t>() as ecs_size_t,
    ) as *mut ecs_query_op_t;
    let mut count: int32_t = ecs_vec_count((*ctx).ops);
    *elem = *op;
    if count > 1 as int32_t {
        if (*(*ctx).cur).lbl_begin as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
            (*elem).written &= !(*elem.offset(-(1 as ::core::ffi::c_int) as isize)).written;
        }
    }
    (*elem).next = flecs_itolbl(count as int64_t);
    (*elem).prev = flecs_itolbl((count - 2 as int32_t) as int64_t);
    return flecs_itolbl((count - 1 as int32_t) as int64_t);
}
unsafe extern "C" fn flecs_query_begin_block(
    mut kind: ecs_query_op_kind_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> *mut ecs_query_op_t {
    let mut op: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    op.kind = flecs_ito_(
        ::core::mem::size_of::<uint8_t>() as size_t,
        flecs_signed_uint8_t__ != 0,
        (kind as ::core::ffi::c_uint) < 0 as ::core::ffi::c_uint,
        kind as uint64_t,
        b"illegal conversion from value (kind) to type uint8_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as uint8_t;
    (*(*ctx).cur).lbl_begin = flecs_query_op_insert(&raw mut op, ctx);
    return ecs_vec_get(
        (*ctx).ops,
        ::core::mem::size_of::<ecs_query_op_t>() as ecs_size_t,
        (*(*ctx).cur).lbl_begin as int32_t,
    ) as *mut ecs_query_op_t;
}
unsafe extern "C" fn flecs_query_end_block(mut ctx: *mut ecs_query_compile_ctx_t, mut reset: bool) {
    let mut new_op: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    new_op.kind = EcsQueryEnd as ::core::ffi::c_int as uint8_t;
    let mut end: ecs_query_lbl_t = flecs_query_op_insert(&raw mut new_op, ctx);
    let mut ops: *mut ecs_query_op_t = ecs_vec_first((*ctx).ops) as *mut ecs_query_op_t;
    (*ops.offset((*(*ctx).cur).lbl_begin as isize)).next = end;
    let mut end_op: *mut ecs_query_op_t = ops.offset(end as isize) as *mut ecs_query_op_t;
    if reset as ::core::ffi::c_int != 0
        && (*(*ctx).cur).lbl_query as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)
    {
        let mut query_op: *mut ecs_query_op_t =
            ops.offset((*(*ctx).cur).lbl_query as isize) as *mut ecs_query_op_t;
        (*end_op).prev = (*(*ctx).cur).lbl_begin;
        (*end_op).src = (*query_op).src;
        (*end_op).first = (*query_op).first;
        (*end_op).second = (*query_op).second;
        (*end_op).flags = (*query_op).flags;
        (*end_op).field_index = (*query_op).field_index;
    } else {
        (*end_op).prev = (*(*ctx).cur).lbl_begin;
        (*end_op).field_index = -(1 as ::core::ffi::c_int) as int8_t;
    }
    (*(*ctx).cur).lbl_begin = -(1 as ::core::ffi::c_int) as ecs_query_lbl_t;
}
unsafe extern "C" fn flecs_query_begin_block_cond_eval(
    mut op: *mut ecs_query_op_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut cond_write_state: ecs_write_flags_t,
) {
    let mut first_var: ecs_var_id_t = EcsVarNone;
    let mut second_var: ecs_var_id_t = EcsVarNone;
    let mut src_var: ecs_var_id_t = EcsVarNone;
    let mut cond_mask: ecs_write_flags_t = 0 as ecs_write_flags_t;
    if flecs_query_ref_flags((*op).flags as ecs_flags16_t, EcsQueryFirst as ecs_flags16_t)
        as ::core::ffi::c_int
        == EcsQueryIsVar
    {
        first_var = (*op).first.var;
        if !(first_var as ::core::ffi::c_int
            != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"first_var != EcsVarNone\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                167 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if first_var as ::core::ffi::c_int
                != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int
            {
            } else {
                __assert_fail(
                    b"first_var != ((ecs_var_id_t)-1)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    167 as ::core::ffi::c_uint,
                    b"void flecs_query_begin_block_cond_eval(ecs_query_op_t *, ecs_query_compile_ctx_t *, ecs_write_flags_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        cond_mask = (cond_mask as ::core::ffi::c_ulonglong
            | (1 as ::core::ffi::c_ulonglong) << first_var as ::core::ffi::c_int)
            as ecs_write_flags_t;
    }
    if flecs_query_ref_flags(
        (*op).flags as ecs_flags16_t,
        EcsQuerySecond as ecs_flags16_t,
    ) as ::core::ffi::c_int
        == EcsQueryIsVar
    {
        second_var = (*op).second.var;
        if !(second_var as ::core::ffi::c_int
            != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"second_var != EcsVarNone\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                173 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if second_var as ::core::ffi::c_int
                != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int
            {
            } else {
                __assert_fail(
                    b"second_var != ((ecs_var_id_t)-1)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    173 as ::core::ffi::c_uint,
                    b"void flecs_query_begin_block_cond_eval(ecs_query_op_t *, ecs_query_compile_ctx_t *, ecs_write_flags_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        cond_mask = (cond_mask as ::core::ffi::c_ulonglong
            | (1 as ::core::ffi::c_ulonglong) << second_var as ::core::ffi::c_int)
            as ecs_write_flags_t;
    }
    if flecs_query_ref_flags((*op).flags as ecs_flags16_t, EcsQuerySrc as ecs_flags16_t)
        as ::core::ffi::c_int
        == EcsQueryIsVar
    {
        src_var = (*op).src.var;
        if !(src_var as ::core::ffi::c_int
            != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int)
        {
            ecs_assert_log_(
                7 as int32_t,
                b"src_var != EcsVarNone\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                179 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if src_var as ::core::ffi::c_int
                != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int
            {
            } else {
                __assert_fail(
                    b"src_var != ((ecs_var_id_t)-1)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    179 as ::core::ffi::c_uint,
                    b"void flecs_query_begin_block_cond_eval(ecs_query_op_t *, ecs_query_compile_ctx_t *, ecs_write_flags_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        cond_mask = (cond_mask as ::core::ffi::c_ulonglong
            | (1 as ::core::ffi::c_ulonglong) << src_var as ::core::ffi::c_int)
            as ecs_write_flags_t;
    }
    if (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).in_or {
        cond_write_state =
            (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).cond_written_or;
    }
    if cond_mask & cond_write_state != 0 {
        (*(*ctx).cur).lbl_cond_eval = flecs_itolbl(ecs_vec_count((*ctx).ops) as int64_t);
        let mut jmp_op: ecs_query_op_t = ecs_query_op_t {
            kind: 0 as uint8_t,
            flags: 0,
            field_index: 0,
            term_index: 0,
            prev: 0,
            next: 0,
            other: 0,
            match_flags: 0,
            src: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            first: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            second: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            written: 0,
        };
        jmp_op.kind = EcsQueryIfVar as ::core::ffi::c_int as uint8_t;
        if first_var as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int
            && cond_write_state as ::core::ffi::c_ulonglong
                & (1 as ::core::ffi::c_ulonglong) << first_var as ::core::ffi::c_int
                != 0
        {
            jmp_op.flags = (jmp_op.flags as ::core::ffi::c_int | EcsQueryIsVar << EcsQueryFirst)
                as ecs_flags8_t;
            jmp_op.first.var = first_var;
        }
        if second_var as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int
            && cond_write_state as ::core::ffi::c_ulonglong
                & (1 as ::core::ffi::c_ulonglong) << second_var as ::core::ffi::c_int
                != 0
        {
            jmp_op.flags = (jmp_op.flags as ::core::ffi::c_int | EcsQueryIsVar << EcsQuerySecond)
                as ecs_flags8_t;
            jmp_op.second.var = second_var;
        }
        if src_var as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int
            && cond_write_state as ::core::ffi::c_ulonglong
                & (1 as ::core::ffi::c_ulonglong) << src_var as ::core::ffi::c_int
                != 0
        {
            jmp_op.flags =
                (jmp_op.flags as ::core::ffi::c_int | EcsQueryIsVar << EcsQuerySrc) as ecs_flags8_t;
            jmp_op.src.var = src_var;
        }
        flecs_query_op_insert(&raw mut jmp_op, ctx);
    } else {
        (*(*ctx).cur).lbl_cond_eval = -(1 as ::core::ffi::c_int) as ecs_query_lbl_t;
    };
}
unsafe extern "C" fn flecs_query_end_block_cond_eval(mut ctx: *mut ecs_query_compile_ctx_t) {
    if (*(*ctx).cur).lbl_cond_eval as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
        return;
    }
    if !((*(*ctx).cur).lbl_query as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"ctx->cur->lbl_query >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            227 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*(*ctx).cur).lbl_query as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
        } else {
            __assert_fail(
                b"ctx->cur->lbl_query >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                227 as ::core::ffi::c_uint,
                b"void flecs_query_end_block_cond_eval(ecs_query_compile_ctx_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut end_op: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    end_op.kind = EcsQueryEnd as ::core::ffi::c_int as uint8_t;
    let mut end: ecs_query_lbl_t = flecs_query_op_insert(&raw mut end_op, ctx);
    let mut ops: *mut ecs_query_op_t = ecs_vec_first((*ctx).ops) as *mut ecs_query_op_t;
    (*ops.offset((*(*ctx).cur).lbl_cond_eval as isize)).next = end;
    let mut end_op_ptr: *mut ecs_query_op_t = ops.offset(end as isize) as *mut ecs_query_op_t;
    let mut query_op: *mut ecs_query_op_t =
        ops.offset((*(*ctx).cur).lbl_query as isize) as *mut ecs_query_op_t;
    (*end_op_ptr).prev = (*(*ctx).cur).lbl_cond_eval;
    (*end_op_ptr).src = (*query_op).src;
    (*end_op_ptr).first = (*query_op).first;
    (*end_op_ptr).second = (*query_op).second;
    (*end_op_ptr).flags = (*query_op).flags;
    (*end_op_ptr).field_index = (*query_op).field_index;
}
unsafe extern "C" fn flecs_query_begin_block_or(
    mut op: *mut ecs_query_op_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) {
    let mut or_op: *mut ecs_query_op_t = flecs_query_begin_block(EcsQueryNot, ctx);
    (*or_op).kind = EcsQueryOr as ::core::ffi::c_int as uint8_t;
    (*or_op).field_index = (*term).field_index;
    let mut add_src: bool = true_0 != 0;
    if (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == EcsPredEq as ::core::ffi::c_ulonglong
        && (*term).second.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
    {
        if !flecs_query_is_written((*op).src.var, (*ctx).written as uint64_t as uint64_t) {
            add_src = false_0 != 0;
        }
    }
    if (*op).flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0 {
        if add_src {
            (*or_op).flags = (EcsQueryIsVar << EcsQuerySrc) as ecs_flags8_t;
            (*or_op).src = (*op).src;
            (*(*ctx).cur).src_or = (*op).src;
        }
        (*(*ctx).cur).src_written_or =
            flecs_query_is_written((*op).src.var, (*ctx).written as uint64_t as uint64_t);
    }
}
unsafe extern "C" fn flecs_query_end_block_or(
    mut impl_0: *mut ecs_query_impl_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) {
    let mut op: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    op.kind = EcsQueryEnd as ::core::ffi::c_int as uint8_t;
    let mut end: ecs_query_lbl_t = flecs_query_op_insert(&raw mut op, ctx);
    let mut ops: *mut ecs_query_op_t = ecs_vec_first((*ctx).ops) as *mut ecs_query_op_t;
    let mut i: int32_t = 0;
    let mut prev_or: int32_t = (*(*ctx).cur).lbl_begin as int32_t + 1 as int32_t;
    i = ((*(*ctx).cur).lbl_begin as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as int32_t;
    while i < end as int32_t {
        if (*ops.offset(i as isize)).next as ::core::ffi::c_int
            == FlecsRuleOrMarker as ::core::ffi::c_int
        {
            if i == end as int32_t - 1 as int32_t {
                (*ops.offset(prev_or as isize)).prev = (*(*ctx).cur).lbl_begin;
            } else {
                (*ops.offset(prev_or as isize)).prev = flecs_itolbl((i + 1 as int32_t) as int64_t);
            }
            (*ops.offset(i as isize)).next = flecs_itolbl(end as int64_t);
            prev_or = i + 1 as int32_t;
        }
        i += 1;
    }
    let mut first: *mut ecs_query_op_t =
        ops.offset((*(*ctx).cur).lbl_begin as isize) as *mut ecs_query_op_t;
    let mut src_is_var: bool =
        (*first).flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0;
    let mut first_src_var: ecs_var_id_t = (*first).src.var;
    (*first).next = flecs_itolbl(end as int64_t);
    (*ops.offset(end as isize)).prev = (*(*ctx).cur).lbl_begin;
    (*ops.offset((end as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize)).prev =
        (*(*ctx).cur).lbl_begin;
    (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).in_or = false_0 != 0;
    (*(*ctx).cur).lbl_begin = -(1 as ::core::ffi::c_int) as ecs_query_lbl_t;
    if src_is_var {
        let mut src_var: ecs_var_id_t = (*first).src.var;
        (*ctx).written = ((*ctx).written as ::core::ffi::c_ulonglong
            | (1 as ::core::ffi::c_ulonglong) << src_var as ::core::ffi::c_int)
            as ecs_write_flags_t;
        let mut var: *mut ecs_query_var_t =
            (*impl_0).vars.offset(src_var as isize) as *mut ecs_query_var_t;
        if (*var).kind as ::core::ffi::c_int == EcsVarTable as ::core::ffi::c_int {
            let mut name: *const ::core::ffi::c_char = (*var).name;
            if name.is_null() {
                name = b"this\0" as *const u8 as *const ::core::ffi::c_char;
            }
            let mut evar: ecs_var_id_t = flecs_query_find_var_id(impl_0, name, EcsVarEntity);
            if evar as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int
                && (*ctx).cond_written as ::core::ffi::c_ulonglong
                    & (1 as ::core::ffi::c_ulonglong) << evar as ::core::ffi::c_int
                    != 0
            {
                (*ctx).written = ((*ctx).written as ::core::ffi::c_ulonglong
                    | (1 as ::core::ffi::c_ulonglong) << evar as ::core::ffi::c_int)
                    as ecs_write_flags_t;
                (*ctx).cond_written = ((*ctx).cond_written as ::core::ffi::c_ulonglong
                    & !((1 as ::core::ffi::c_ulonglong) << evar as ::core::ffi::c_int))
                    as ecs_write_flags_t;
            }
        }
    }
    (*ctx).written |= (*ctx).cond_written;
    i = 1 as ::core::ffi::c_int as int32_t;
    while i < 8 as ecs_size_t * ::core::mem::size_of::<ecs_write_flags_t>() as ecs_size_t {
        let mut prev: ecs_write_flags_t = 1 as ecs_write_flags_t
            & (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).cond_written_or
                >> i;
        let mut cur: ecs_write_flags_t = 1 as ecs_write_flags_t & (*ctx).cond_written >> i;
        if !(src_is_var as ::core::ffi::c_int != 0 && i == first_src_var as int32_t) {
            if !((*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).written_or
                as ::core::ffi::c_ulonglong
                & (1 as ::core::ffi::c_ulonglong) << i
                != 0)
            {
                if prev == 0 && cur != 0 {
                    let mut reset_op: ecs_query_op_t = ecs_query_op_t {
                        kind: 0 as uint8_t,
                        flags: 0,
                        field_index: 0,
                        term_index: 0,
                        prev: 0,
                        next: 0,
                        other: 0,
                        match_flags: 0,
                        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
                            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
                        ),
                        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
                            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
                        ),
                        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
                            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
                        ),
                        written: 0,
                    };
                    reset_op.kind = EcsQueryReset as ::core::ffi::c_int as uint8_t;
                    reset_op.flags = (reset_op.flags as ::core::ffi::c_int
                        | EcsQueryIsVar << EcsQuerySrc)
                        as ecs_flags8_t;
                    reset_op.src.var = flecs_itovar(i as int64_t);
                    flecs_query_op_insert(&raw mut reset_op, ctx);
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_insert_each(
    mut tvar: ecs_var_id_t,
    mut evar: ecs_var_id_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut cond_write: bool,
) {
    let mut each: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    each.kind = EcsQueryEach as ::core::ffi::c_int as uint8_t;
    each.src.var = evar;
    each.first.var = tvar;
    each.flags = (EcsQueryIsVar << EcsQuerySrc | EcsQueryIsVar << EcsQueryFirst) as ecs_flags8_t;
    flecs_query_write_ctx(evar, ctx, cond_write);
    flecs_query_write(evar, &raw mut each.written);
    flecs_query_op_insert(&raw mut each, ctx);
}
unsafe extern "C" fn flecs_query_insert_lookup(
    mut base_var: ecs_var_id_t,
    mut evar: ecs_var_id_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut cond_write: bool,
) {
    let mut lookup: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    lookup.kind = EcsQueryLookup as ::core::ffi::c_int as uint8_t;
    lookup.src.var = evar;
    lookup.first.var = base_var;
    lookup.flags = (EcsQueryIsVar << EcsQuerySrc | EcsQueryIsVar << EcsQueryFirst) as ecs_flags8_t;
    flecs_query_write_ctx(evar, ctx, cond_write);
    flecs_query_write(evar, &raw mut lookup.written);
    flecs_query_op_insert(&raw mut lookup, ctx);
}
unsafe extern "C" fn flecs_query_insert_unconstrained_transitive(
    mut query: *mut ecs_query_impl_t,
    mut op: *mut ecs_query_op_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut cond_write: bool,
) {
    let mut tgt: ecs_var_id_t = flecs_query_add_var(
        query,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null_mut::<ecs_vec_t>(),
        EcsVarEntity,
    );
    let ref mut fresh2 = (*(*query).vars.offset(tgt as isize)).label;
    *fresh2 = (*(*query).vars.offset((*op).second.var as isize)).name;
    let mut find_ids: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    find_ids.kind = EcsQueryIdsRight as ::core::ffi::c_int as uint8_t;
    find_ids.field_index = -(1 as ::core::ffi::c_int) as int8_t;
    find_ids.first = (*op).first;
    find_ids.second = (*op).second;
    find_ids.flags = (*op).flags;
    find_ids.flags = (find_ids.flags as ::core::ffi::c_int
        & !((EcsQueryIsVar | EcsQueryIsEntity) << EcsQuerySrc) as ecs_flags8_t
            as ::core::ffi::c_int) as ecs_flags8_t;
    find_ids.second.var = tgt;
    flecs_query_write_ctx(tgt, ctx, cond_write);
    flecs_query_write(tgt, &raw mut find_ids.written);
    flecs_query_op_insert(&raw mut find_ids, ctx);
    let mut and_op: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    and_op.kind = EcsQueryAnd as ::core::ffi::c_int as uint8_t;
    and_op.field_index = (*op).field_index;
    and_op.first = (*op).first;
    and_op.second = (*op).second;
    and_op.src = (*op).src;
    and_op.flags = ((*op).flags as ::core::ffi::c_int | EcsQueryIsSelf) as ecs_flags8_t;
    and_op.second.var = tgt;
    flecs_query_write_ctx(and_op.src.var, ctx, cond_write);
    flecs_query_write(and_op.src.var, &raw mut and_op.written);
    flecs_query_op_insert(&raw mut and_op, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_compile_term_ref(
    mut world: *mut ecs_world_t,
    mut query: *mut ecs_query_impl_t,
    mut op: *mut ecs_query_op_t,
    mut term_ref: *mut ecs_term_ref_t,
    mut ref_0: *mut ecs_query_ref_t,
    mut ref_kind: ecs_flags8_t,
    mut kind: ecs_var_kind_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut create_wildcard_vars: bool,
) {
    if !ecs_term_ref_is_set(term_ref) {
        return;
    }
    if (*term_ref).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 {
        (*op).flags = ((*op).flags as ::core::ffi::c_int
            | (EcsQueryIsVar << ref_kind as ::core::ffi::c_int) as ecs_flags8_t
                as ::core::ffi::c_int) as ecs_flags8_t;
        let mut name: *const ::core::ffi::c_char = flecs_term_ref_var_name(term_ref);
        if !name.is_null() {
            (*ref_0).var = flecs_query_most_specific_var(query, name, kind, ctx);
            if !((*ref_0).var as ::core::ffi::c_int
                != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ref->var != EcsVarNone\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    464 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if (*ref_0).var as ::core::ffi::c_int
                    != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int
                {
                } else {
                    __assert_fail(
                        b"ref->var != ((ecs_var_id_t)-1)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        464 as ::core::ffi::c_uint,
                        b"void flecs_query_compile_term_ref(ecs_world_t *, ecs_query_impl_t *, ecs_query_op_t *, ecs_term_ref_t *, ecs_query_ref_t *, ecs_flags8_t, ecs_var_kind_t, ecs_query_compile_ctx_t *, _Bool)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        } else if create_wildcard_vars {
            let mut is_wildcard: bool = flecs_term_ref_is_wildcard(term_ref);
            if is_wildcard as ::core::ffi::c_int != 0
                && kind as ::core::ffi::c_uint
                    == EcsVarAny as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*ref_0).var = flecs_query_add_var(
                    query,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<ecs_vec_t>(),
                    EcsVarTable,
                );
            } else {
                (*ref_0).var = flecs_query_add_var(
                    query,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<ecs_vec_t>(),
                    EcsVarEntity,
                );
            }
            if is_wildcard {
                let ref mut fresh1 = (*(*query).vars.offset((*ref_0).var as isize)).label;
                *fresh1 = ecs_get_name(
                    world,
                    ((*term_ref).id as ::core::ffi::c_ulonglong
                        & !((1 as ::core::ffi::c_ulonglong) << 63 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_ulonglong) << 62 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_ulonglong) << 61 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_ulonglong) << 59 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_ulonglong) << 58 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_ulonglong) << 57 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_ulonglong) << 56 as ::core::ffi::c_int))
                        as ecs_entity_t,
                );
            }
            if !((*ref_0).var as ::core::ffi::c_int
                != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ref->var != EcsVarNone\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    478 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if (*ref_0).var as ::core::ffi::c_int
                    != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int
                {
                } else {
                    __assert_fail(
                        b"ref->var != ((ecs_var_id_t)-1)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        478 as ::core::ffi::c_uint,
                        b"void flecs_query_compile_term_ref(ecs_world_t *, ecs_query_impl_t *, ecs_query_op_t *, ecs_term_ref_t *, ecs_query_ref_t *, ecs_flags8_t, ecs_var_kind_t, ecs_query_compile_ctx_t *, _Bool)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
    }
    if (*term_ref).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
        (*op).flags = ((*op).flags as ::core::ffi::c_int
            | (EcsQueryIsEntity << ref_kind as ::core::ffi::c_int) as ecs_flags8_t
                as ::core::ffi::c_int) as ecs_flags8_t;
        (*ref_0).entity =
            ((*term_ref).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_entity_t;
    }
}
unsafe extern "C" fn flecs_query_compile_ensure_vars(
    mut query: *mut ecs_query_impl_t,
    mut op: *mut ecs_query_op_t,
    mut ref_0: *mut ecs_query_ref_t,
    mut ref_kind: ecs_flags16_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut cond_write: bool,
    mut written_out: *mut bool,
) -> ::core::ffi::c_int {
    let mut flags: ecs_flags16_t = flecs_query_ref_flags((*op).flags as ecs_flags16_t, ref_kind);
    let mut written: bool = false_0 != 0;
    if flags as ::core::ffi::c_int & EcsQueryIsVar != 0 {
        let mut var_id: ecs_var_id_t = (*ref_0).var;
        let mut var: *mut ecs_query_var_t =
            (*query).vars.offset(var_id as isize) as *mut ecs_query_var_t;
        if (*var).kind as ::core::ffi::c_int == EcsVarEntity as ::core::ffi::c_int
            && !flecs_query_is_written(var_id, (*ctx).written as uint64_t as uint64_t)
        {
            let mut tvar: ecs_var_id_t = (*var).table_id;
            if tvar as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int
                && flecs_query_is_written(tvar, (*ctx).written as uint64_t as uint64_t)
                    as ::core::ffi::c_int
                    != 0
            {
                if !(*var).lookup.is_null() {
                    if !flecs_query_is_written(tvar, (*ctx).written as uint64_t as uint64_t) {
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            517 as int32_t,
                            b"dependent variable of '$%s' is not written\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*var).name,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                    if !flecs_query_is_written(
                        (*var).base_id,
                        (*ctx).written as uint64_t as uint64_t,
                    ) {
                        flecs_query_insert_each(tvar, (*var).base_id, ctx, cond_write);
                    }
                } else {
                    flecs_query_insert_each(tvar, var_id, ctx, cond_write);
                }
                written = true_0 != 0;
            } else if !(*var).lookup.is_null() {
                if !flecs_query_is_written((*var).base_id, (*ctx).written as uint64_t as uint64_t) {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        534 as int32_t,
                        b"dependent variable of '$%s' is not written\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*var).name,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        written = written as ::core::ffi::c_int
            | flecs_query_is_written(var_id, (*ctx).written as uint64_t as uint64_t)
                as ::core::ffi::c_int
            != 0;
    } else {
        written = true_0 != 0;
    }
    if !written_out.is_null() {
        *written_out = written;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_compile_lookup(
    mut query: *mut ecs_query_impl_t,
    mut var_id: ecs_var_id_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut cond_write: bool,
) -> bool {
    let mut var: *mut ecs_query_var_t =
        (*query).vars.offset(var_id as isize) as *mut ecs_query_var_t;
    if !(*var).lookup.is_null() {
        flecs_query_insert_lookup((*var).base_id, var_id, ctx, cond_write);
        return true_0 != 0;
    } else {
        return false_0 != 0;
    };
}
unsafe extern "C" fn flecs_query_insert_contains(
    mut query: *mut ecs_query_impl_t,
    mut src_var: ecs_var_id_t,
    mut other_var: ecs_var_id_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) {
    let mut contains: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    if src_var as ::core::ffi::c_int != other_var as ::core::ffi::c_int
        && src_var as ::core::ffi::c_int
            == (*(*query).vars.offset(other_var as isize)).table_id as ::core::ffi::c_int
    {
        contains.kind = EcsQueryContain as ::core::ffi::c_int as uint8_t;
        contains.src.var = src_var;
        contains.first.var = other_var;
        contains.flags = (contains.flags as ::core::ffi::c_int
            | (EcsQueryIsVar << EcsQuerySrc | EcsQueryIsVar << EcsQueryFirst))
            as ecs_flags8_t;
        flecs_query_op_insert(&raw mut contains, ctx);
    }
}
unsafe extern "C" fn flecs_query_insert_pair_eq(
    mut field_index: int32_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) {
    let mut contains: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    contains.kind = EcsQueryPairEq as ::core::ffi::c_int as uint8_t;
    contains.field_index = flecs_ito_(
        ::core::mem::size_of::<int8_t>() as size_t,
        flecs_signed_int8_t__ != 0,
        field_index < 0 as int32_t,
        field_index as uint64_t,
        b"illegal conversion from value (field_index) to type int8_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int8_t;
    flecs_query_op_insert(&raw mut contains, ctx);
}
unsafe extern "C" fn flecs_query_compile_builtin_pred(
    mut q: *mut ecs_query_t,
    mut term: *mut ecs_term_t,
    mut op: *mut ecs_query_op_t,
    mut write_state: ecs_write_flags_t,
) -> ::core::ffi::c_int {
    let mut id: ecs_entity_t =
        ((*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_entity_t;
    let mut eq: [ecs_query_op_kind_t; 2] = [EcsQueryPredEq, EcsQueryPredNeq];
    let mut eq_name: [ecs_query_op_kind_t; 2] = [EcsQueryPredEqName, EcsQueryPredNeqName];
    let mut eq_match: [ecs_query_op_kind_t; 2] = [EcsQueryPredEqMatch, EcsQueryPredNeqMatch];
    let mut flags_src: ecs_flags16_t =
        flecs_query_ref_flags((*op).flags as ecs_flags16_t, EcsQuerySrc as ecs_flags16_t);
    let mut flags_2nd: ecs_flags16_t = flecs_query_ref_flags(
        (*op).flags as ecs_flags16_t,
        EcsQuerySecond as ecs_flags16_t,
    );
    if id == EcsPredEq {
        if (*term).second.id as ::core::ffi::c_ulonglong & EcsIsName != 0 {
            (*op).kind = flecs_ito_(
                ::core::mem::size_of::<uint8_t>() as size_t,
                flecs_signed_uint8_t__ != 0,
                (eq_name[((*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int)
                    as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                    < 0 as ::core::ffi::c_uint,
                eq_name[((*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int)
                    as ::core::ffi::c_int as usize] as uint64_t,
                b"illegal conversion from value (eq_name[term->oper == EcsNot]) to type uint8_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as uint8_t;
        } else {
            (*op).kind = flecs_ito_(
                ::core::mem::size_of::<uint8_t>() as size_t,
                flecs_signed_uint8_t__ != 0,
                (eq[((*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int)
                    as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                    < 0 as ::core::ffi::c_uint,
                eq[((*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int)
                    as ::core::ffi::c_int as usize] as uint64_t,
                b"illegal conversion from value (eq[term->oper == EcsNot]) to type uint8_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as uint8_t;
        }
    } else if id == EcsPredMatch {
        (*op).kind = flecs_ito_(
            ::core::mem::size_of::<uint8_t>() as size_t,
            flecs_signed_uint8_t__ != 0,
            (eq_match[((*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int)
                as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                < 0 as ::core::ffi::c_uint,
            eq_match[((*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int)
                as ::core::ffi::c_int as usize] as uint64_t,
            b"illegal conversion from value (eq_match[term->oper == EcsNot]) to type uint8_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as uint8_t;
    }
    if flags_2nd as ::core::ffi::c_int & EcsQueryIsVar != 0 {
        if write_state as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << (*op).second.var as ::core::ffi::c_int
            == 0
        {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                623 as int32_t,
                b"uninitialized variable '%s' on right-hand side of equality operator\0"
                    as *const u8 as *const ::core::ffi::c_char,
                ecs_query_var_name(q, (*op).second.var as int32_t),
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if flags_src as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"flags_src & EcsQueryIsVar\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            628 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if flags_src as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
            != 0
        {
        } else {
            __assert_fail(
                b"flags_src & (1 << 1)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                628 as ::core::ffi::c_uint,
                b"int flecs_query_compile_builtin_pred(ecs_query_t *, ecs_term_t *, ecs_query_op_t *, ecs_write_flags_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if write_state as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << (*op).src.var as ::core::ffi::c_int
        == 0
    {
        if (*op).kind as ::core::ffi::c_int != EcsQueryPredEq as ::core::ffi::c_int
            && (*op).kind as ::core::ffi::c_int != EcsQueryPredEqName as ::core::ffi::c_int
        {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                637 as int32_t,
                b"uninitialized variable '%s' on left-hand side of equality operator\0" as *const u8
                    as *const ::core::ffi::c_char,
                ecs_query_var_name(q, (*op).src.var as int32_t),
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_ensure_scope_var(
    mut query: *mut ecs_query_impl_t,
    mut op: *mut ecs_query_op_t,
    mut ref_0: *mut ecs_query_ref_t,
    mut ref_kind: ecs_flags16_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> ::core::ffi::c_int {
    let mut var: ecs_var_id_t = (*ref_0).var;
    if (*(*query).vars.offset(var as isize)).kind as ::core::ffi::c_int
        == EcsVarEntity as ::core::ffi::c_int
        && !flecs_query_is_written(var, (*ctx).written as uint64_t as uint64_t)
    {
        let mut table_var: ecs_var_id_t = (*(*query).vars.offset(var as isize)).table_id;
        if table_var as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int
            && flecs_query_is_written(table_var, (*ctx).written as uint64_t as uint64_t)
                as ::core::ffi::c_int
                != 0
        {
            if flecs_query_compile_ensure_vars(
                query,
                op,
                ref_0,
                ref_kind,
                ctx,
                false_0 != 0,
                ::core::ptr::null_mut::<bool>(),
            ) != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_ensure_scope_vars(
    mut world: *mut ecs_world_t,
    mut query: *mut ecs_query_impl_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut term: *mut ecs_term_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut cur: *mut ecs_term_t = term;
    loop {
        if !((*cur).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            != EcsScopeClose as ::core::ffi::c_ulonglong)
        {
            current_block = 1394248824506584008;
            break;
        }
        let mut op: ecs_query_op_t = ecs_query_op_t {
            kind: 0 as uint8_t,
            flags: 0,
            field_index: 0,
            term_index: 0,
            prev: 0,
            next: 0,
            other: 0,
            match_flags: 0,
            src: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            first: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            second: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            written: 0,
        };
        flecs_query_compile_term_ref(
            world,
            query,
            &raw mut op,
            &raw mut (*cur).first,
            &raw mut op.first,
            EcsQueryFirst as ecs_flags8_t,
            EcsVarEntity,
            ctx,
            false_0 != 0,
        );
        flecs_query_compile_term_ref(
            world,
            query,
            &raw mut op,
            &raw mut (*cur).second,
            &raw mut op.second,
            EcsQuerySecond as ecs_flags8_t,
            EcsVarEntity,
            ctx,
            false_0 != 0,
        );
        if op.flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQueryFirst != 0 {
            if flecs_query_ensure_scope_var(
                query,
                &raw mut op,
                &raw mut op.first,
                EcsQueryFirst as ecs_flags16_t,
                ctx,
            ) != 0
            {
                current_block = 474605413883309165;
                break;
            }
        }
        if op.flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySecond != 0 {
            if flecs_query_ensure_scope_var(
                query,
                &raw mut op,
                &raw mut op.second,
                EcsQuerySecond as ecs_flags16_t,
                ctx,
            ) != 0
            {
                current_block = 474605413883309165;
                break;
            }
        }
        cur = cur.offset(1);
    }
    match current_block {
        474605413883309165 => return -(1 as ::core::ffi::c_int),
        _ => return 0 as ::core::ffi::c_int,
    };
}
unsafe extern "C" fn flecs_query_compile_push(mut ctx: *mut ecs_query_compile_ctx_t) {
    (*ctx).scope += 1;
    (*ctx).cur = (&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)
        .offset((*ctx).scope as isize) as *mut ecs_query_compile_ctrlflow_t;
    (*(*ctx).cur).lbl_begin = -(1 as ::core::ffi::c_int) as ecs_query_lbl_t;
    (*(*ctx).cur).lbl_begin = -(1 as ::core::ffi::c_int) as ecs_query_lbl_t;
}
unsafe extern "C" fn flecs_query_compile_pop(mut ctx: *mut ecs_query_compile_ctx_t) {
    if !((*ctx).scope > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ctx->scope > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            727 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ctx).scope > 0 as int32_t {
        } else {
            __assert_fail(
                b"ctx->scope > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                727 as ::core::ffi::c_uint,
                b"void flecs_query_compile_pop(ecs_query_compile_ctx_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*ctx).scope -= 1;
    (*ctx).cur = (&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)
        .offset((*ctx).scope as isize) as *mut ecs_query_compile_ctrlflow_t;
}
unsafe extern "C" fn flecs_query_compile_0_src(
    mut world: *mut ecs_world_t,
    mut impl_0: *mut ecs_query_impl_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> ::core::ffi::c_int {
    if (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == EcsScopeOpen as ::core::ffi::c_ulonglong
    {
        if flecs_query_ensure_scope_vars(world, impl_0, ctx, term) != 0 {
            return -(1 as ::core::ffi::c_int);
        } else {
            if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int {
                (*ctx).scope_is_not |=
                    ((1 as ::core::ffi::c_ulonglong) << (*ctx).scope) as ecs_flags32_t;
                flecs_query_begin_block(EcsQueryNot, ctx);
            } else {
                (*ctx).scope_is_not &=
                    !((1 as ::core::ffi::c_ulonglong) << (*ctx).scope) as ecs_flags32_t;
            }
            flecs_query_compile_push(ctx);
        }
    } else if (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == EcsScopeClose as ::core::ffi::c_ulonglong
    {
        flecs_query_compile_pop(ctx);
        if (*ctx).scope_is_not & ((1 as ::core::ffi::c_ulonglong) << (*ctx).scope) as ecs_flags32_t
            != 0
        {
            flecs_query_end_block(ctx, false_0 != 0);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_to_table_flags(mut q: *const ecs_query_t) -> ecs_flags32_t {
    let mut query_flags: ecs_flags32_t = (*q).flags;
    if query_flags & EcsQueryMatchDisabled as ecs_flags32_t == 0
        || query_flags & EcsQueryMatchPrefab as ecs_flags32_t == 0
    {
        let mut table_flags: ecs_flags32_t = EcsTableNotQueryable as ecs_flags32_t;
        if query_flags & EcsQueryMatchDisabled as ecs_flags32_t == 0 {
            table_flags =
                (table_flags as ::core::ffi::c_uint | EcsTableIsDisabled) as ecs_flags32_t;
        }
        if query_flags & EcsQueryMatchPrefab as ecs_flags32_t == 0 {
            table_flags = (table_flags as ::core::ffi::c_uint | EcsTableIsPrefab) as ecs_flags32_t;
        }
        return table_flags;
    }
    return EcsTableNotQueryable as ecs_flags32_t;
}
unsafe extern "C" fn flecs_query_select_all(
    mut q: *const ecs_query_t,
    mut term: *mut ecs_term_t,
    mut op: *mut ecs_query_op_t,
    mut src_var: ecs_var_id_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> bool {
    let mut builtin_pred: bool = flecs_term_is_builtin_pred(term);
    let mut pred_match: bool = builtin_pred as ::core::ffi::c_int != 0
        && (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsPredMatch as ::core::ffi::c_ulonglong;
    if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
        || (*term).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int
        || (*term).oper as ::core::ffi::c_int == EcsNotFrom as ::core::ffi::c_int
        || pred_match as ::core::ffi::c_int != 0
    {
        let mut match_any: ecs_query_op_t = ecs_query_op_t {
            kind: 0 as uint8_t,
            flags: 0,
            field_index: 0,
            term_index: 0,
            prev: 0,
            next: 0,
            other: 0,
            match_flags: 0,
            src: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            first: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            second: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            written: 0,
        };
        match_any.kind = EcsQueryAll as ::core::ffi::c_int as uint8_t;
        match_any.flags = (EcsQueryIsSelf | EcsQueryIsEntity << EcsQueryFirst) as ecs_flags8_t;
        match_any.flags =
            (match_any.flags as ::core::ffi::c_int | EcsQueryIsVar << EcsQuerySrc) as ecs_flags8_t;
        match_any.src = (*op).src;
        match_any.field_index = -(1 as ::core::ffi::c_int) as int8_t;
        if !pred_match {
            match_any.first.entity = EcsAny;
        } else {
            match_any.first.entity = FLECS_IDEcsIdentifierID_;
            match_any.second.entity = EcsName;
            match_any.flags = (match_any.flags as ::core::ffi::c_int
                | EcsQueryIsEntity << EcsQuerySecond) as ecs_flags8_t;
        }
        match_any.written =
            ((1 as ::core::ffi::c_ulonglong) << src_var as ::core::ffi::c_int) as ecs_flags64_t;
        match_any.other = flecs_itolbl(flecs_query_to_table_flags(q) as int64_t);
        flecs_query_op_insert(&raw mut match_any, ctx);
        flecs_query_write_ctx((*op).src.var, ctx, false_0 != 0);
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_query_compile_begin_member_term(
    mut world: *mut ecs_world_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut first_id: ecs_entity_t,
) -> ::core::ffi::c_int {
    if !(first_id != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"first_id != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            835 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if first_id != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"first_id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                835 as ::core::ffi::c_uint,
                b"int flecs_query_compile_begin_member_term(ecs_world_t *, ecs_term_t *, ecs_query_compile_ctx_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if first_id as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << 57 as ::core::ffi::c_int
        == 0
    {
        ecs_assert_log_(
            7 as int32_t,
            b"first_id & EcsIsEntity\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            836 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if first_id as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << 57 as ::core::ffi::c_int
            != 0
        {
        } else {
            __assert_fail(
                b"first_id & (1llu << 57)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                836 as ::core::ffi::c_uint,
                b"int flecs_query_compile_begin_member_term(ecs_world_t *, ecs_term_t *, ecs_query_compile_ctx_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    first_id = ((*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_entity_t;
    (*term).flags_ = ((*term).flags_ as ::core::ffi::c_int
        & !EcsTermIsMember as uint16_t as ::core::ffi::c_int) as ecs_flags16_t;
    let mut component: ecs_entity_t = ecs_get_parent(world, first_id);
    if component == 0 {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            846 as int32_t,
            b"member without parent in query\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !ecs_has_id(
        world,
        component,
        FLECS_IDEcsComponentID_ as ecs_id_t as ecs_id_t,
    ) {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            851 as int32_t,
            b"parent of member is not a component\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut second_wildcard: bool = ((*term).second.id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags
        == EcsWildcard as ::core::ffi::c_ulonglong
        || (*term).second.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsAny as ::core::ffi::c_ulonglong)
        && (*term).second.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && (*term).second.name.is_null();
    (*term).first.id = (component as ::core::ffi::c_ulonglong
        | (*term).first.id as ::core::ffi::c_ulonglong & EcsTermRefFlags)
        as ecs_entity_t;
    (*term).second.id = 0 as ecs_entity_t;
    (*term).id = component as ecs_id_t;
    (*ctx).oper = (*term).oper as ecs_oper_kind_t;
    if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int && !second_wildcard {
        (*term).oper = EcsOptional as ::core::ffi::c_int as int16_t;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_compile_end_member_term(
    mut world: *mut ecs_world_t,
    mut impl_0: *mut ecs_query_impl_t,
    mut op: *mut ecs_query_op_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut term_id: ecs_id_t,
    mut first_id: ecs_entity_t,
    mut second_id: ecs_entity_t,
    mut cond_write: bool,
) -> ::core::ffi::c_int {
    let mut component: ecs_entity_t =
        ((*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_entity_t;
    let mut comp: *const EcsComponent = ecs_get_id(
        world,
        component,
        FLECS_IDEcsComponentID_ as ecs_id_t as ecs_id_t,
    ) as *const EcsComponent;
    if comp.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"comp != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            888 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !comp.is_null() {
        } else {
            __assert_fail(
                b"comp != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                888 as ::core::ffi::c_uint,
                b"int flecs_query_compile_end_member_term(ecs_world_t *, ecs_query_impl_t *, ecs_query_op_t *, ecs_term_t *, ecs_query_compile_ctx_t *, ecs_id_t, ecs_entity_t, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*term).id = term_id;
    (*term).first.id = first_id;
    (*term).second.id = second_id;
    (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint | EcsTermIsMember) as ecs_flags16_t;
    (*term).oper = flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        ((*ctx).oper as ::core::ffi::c_uint) < 0 as ::core::ffi::c_uint,
        (*ctx).oper as uint64_t,
        b"illegal conversion from value (ctx->oper) to type int16_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int16_t;
    first_id = ((*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_entity_t;
    let mut member: *const EcsMember = ecs_get_id(
        world,
        first_id,
        FLECS_IDEcsMemberID_ as ecs_id_t as ecs_id_t,
    ) as *const EcsMember;
    if member.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"member != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                as *const ::core::ffi::c_char,
            899 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !member.is_null() {
        } else {
            __assert_fail(
                b"member != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                899 as ::core::ffi::c_uint,
                b"int flecs_query_compile_end_member_term(ecs_world_t *, ecs_query_impl_t *, ecs_query_op_t *, ecs_term_t *, ecs_query_compile_ctx_t *, ecs_id_t, ecs_entity_t, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut var: *mut ecs_query_var_t =
        (*impl_0).vars.offset((*op).src.var as isize) as *mut ecs_query_var_t;
    let mut var_name: *const ::core::ffi::c_char = flecs_term_ref_var_name(&raw mut (*term).src);
    let mut evar: ecs_var_id_t = flecs_query_find_var_id(impl_0, var_name, EcsVarEntity);
    let mut second_wildcard: bool = ((*term).second.id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags
        == EcsWildcard as ::core::ffi::c_ulonglong
        || (*term).second.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsAny as ::core::ffi::c_ulonglong)
        && (*term).second.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && (*term).second.name.is_null();
    if (*term).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int {
        second_wildcard = true_0 != 0;
    }
    let mut mbr_op: ecs_query_op_t = *op;
    mbr_op.kind = EcsQueryMemberEq as ::core::ffi::c_int as uint8_t;
    mbr_op.first.entity = (flecs_ito_(
        ::core::mem::size_of::<uint32_t>() as size_t,
        flecs_signed_uint32_t__ != 0,
        (*member).offset < 0 as int32_t,
        (*member).offset as uint64_t,
        b"illegal conversion from value (member->offset) to type uint32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as uint32_t as uint64_t
        | flecs_ito_(
            ::core::mem::size_of::<uint64_t>() as size_t,
            flecs_signed_uint64_t__ != 0,
            (*comp).size < 0 as ecs_size_t,
            (*comp).size as uint64_t,
            b"illegal conversion from value (comp->size) to type uint64_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) << 32 as ::core::ffi::c_int) as ecs_entity_t;
    if (*ctx).oper as ::core::ffi::c_uint == EcsNot as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*ctx).oper as ::core::ffi::c_uint
            == EcsOptional as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if second_wildcard as ::core::ffi::c_int != 0
            && (*ctx).oper as ::core::ffi::c_uint
                == EcsNot as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return 0 as ::core::ffi::c_int;
        }
        if (*var).kind as ::core::ffi::c_int == EcsVarTable as ::core::ffi::c_int {
            flecs_query_insert_each((*op).src.var, evar, ctx, cond_write);
            var = (*impl_0).vars.offset(evar as isize) as *mut ecs_query_var_t;
        }
        let mut if_op: *mut ecs_query_op_t = flecs_query_begin_block(EcsQueryIfSet, ctx);
        (*if_op).other = (*term).field_index as ecs_query_lbl_t;
        if (*ctx).oper as ::core::ffi::c_uint == EcsNot as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            mbr_op.kind = EcsQueryMemberNeq as ::core::ffi::c_int as uint8_t;
        }
    }
    if (*var).kind as ::core::ffi::c_int == EcsVarTable as ::core::ffi::c_int {
        mbr_op.other = flecs_itolbl(
            ((*op).src.var as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as int64_t,
        );
        flecs_query_write_ctx(evar, ctx, cond_write);
        flecs_query_write(evar, &raw mut mbr_op.written);
    }
    flecs_query_compile_term_ref(
        world,
        impl_0,
        &raw mut mbr_op,
        &raw mut (*term).src,
        &raw mut mbr_op.src,
        EcsQuerySrc as ecs_flags8_t,
        EcsVarEntity,
        ctx,
        true_0 != 0,
    );
    if second_wildcard {
        mbr_op.flags = (mbr_op.flags as ::core::ffi::c_int | EcsQueryIsEntity << EcsQuerySecond)
            as ecs_flags8_t;
        mbr_op.second.entity = EcsWildcard;
    } else {
        flecs_query_compile_term_ref(
            world,
            impl_0,
            &raw mut mbr_op,
            &raw mut (*term).second,
            &raw mut mbr_op.second,
            EcsQuerySecond as ecs_flags8_t,
            EcsVarEntity,
            ctx,
            true_0 != 0,
        );
        if (*term).second.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 {
            if flecs_query_compile_ensure_vars(
                impl_0,
                &raw mut mbr_op,
                &raw mut mbr_op.second,
                EcsQuerySecond as ecs_flags16_t,
                ctx,
                cond_write,
                ::core::ptr::null_mut::<bool>(),
            ) != 0
            {
                return -(1 as ::core::ffi::c_int);
            } else {
                flecs_query_write_ctx(mbr_op.second.var, ctx, cond_write);
                flecs_query_write(mbr_op.second.var, &raw mut mbr_op.written);
            }
        }
    }
    flecs_query_op_insert(&raw mut mbr_op, ctx);
    if (*ctx).oper as ::core::ffi::c_uint == EcsNot as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*ctx).oper as ::core::ffi::c_uint
            == EcsOptional as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_query_end_block(ctx, false_0 != 0);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_mark_last_or_op(mut ctx: *mut ecs_query_compile_ctx_t) {
    let mut op_ptr: *mut ecs_query_op_t = ecs_vec_last(
        (*ctx).ops,
        ::core::mem::size_of::<ecs_query_op_t>() as ecs_size_t,
    ) as *mut ecs_query_op_t;
    (*op_ptr).next = FlecsRuleOrMarker as ecs_query_lbl_t;
}
unsafe extern "C" fn flecs_query_set_op_kind(
    mut query: *mut ecs_query_impl_t,
    mut op: *mut ecs_query_op_t,
    mut term: *mut ecs_term_t,
    mut src_is_var: bool,
) {
    (*op).kind = (if src_is_var as ::core::ffi::c_int != 0 {
        EcsQueryAnd as ::core::ffi::c_int
    } else {
        EcsQueryWith as ::core::ffi::c_int
    }) as uint8_t;
    let mut trav_flags: ecs_entity_t = (EcsTraverseFlags & !(EcsCascade | EcsDesc)) as ecs_entity_t;
    if (*term).oper as ::core::ffi::c_int == EcsAndFrom as ::core::ffi::c_int {
        (*op).kind = EcsQueryAndFrom as ::core::ffi::c_int as uint8_t;
    } else if (*term).oper as ::core::ffi::c_int == EcsOrFrom as ::core::ffi::c_int {
        (*op).kind = EcsQueryOrFrom as ::core::ffi::c_int as uint8_t;
    } else if (*term).oper as ::core::ffi::c_int == EcsNotFrom as ::core::ffi::c_int {
        (*op).kind = EcsQueryNotFrom as ::core::ffi::c_int as uint8_t;
    } else if (*term).flags_ as ::core::ffi::c_uint & EcsTermTransitive != 0 {
        if !ecs_term_ref_is_set(&raw mut (*term).second) {
            ecs_assert_log_(
                7 as int32_t,
                b"ecs_term_ref_is_set(&term->second)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1050 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if ecs_term_ref_is_set(&raw mut (*term).second) {
            } else {
                __assert_fail(
                    b"ecs_term_ref_is_set(&term->second)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler_term.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1050 as ::core::ffi::c_uint,
                    b"void flecs_query_set_op_kind(ecs_query_impl_t *, ecs_query_op_t *, ecs_term_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*op).kind = EcsQueryTrav as ::core::ffi::c_int as uint8_t;
    } else if (*term).flags_ as ::core::ffi::c_uint & EcsTermDontFragment != 0 {
        if (*op).kind as ::core::ffi::c_int == EcsQueryAnd as ::core::ffi::c_int {
            (*op).kind = EcsQuerySparse as ::core::ffi::c_int as uint8_t;
            if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int {
                (*op).kind = EcsQuerySparseNot as ::core::ffi::c_int as uint8_t;
            }
        } else {
            (*op).kind = EcsQuerySparseWith as ::core::ffi::c_int as uint8_t;
        }
        if ((*term).src.id & trav_flags) as ::core::ffi::c_ulonglong == EcsUp {
            (*op).kind = EcsQuerySparseUp as ::core::ffi::c_int as uint8_t;
        } else if ((*term).src.id & trav_flags) as ::core::ffi::c_ulonglong == EcsSelf | EcsUp {
            (*op).kind = EcsQuerySparseSelfUp as ::core::ffi::c_int as uint8_t;
        }
    } else {
        if ((*term).src.id & trav_flags) as ::core::ffi::c_ulonglong == EcsUp {
            (*op).kind = EcsQueryUp as ::core::ffi::c_int as uint8_t;
            if (*term).trav == EcsChildOf {
                if (*term).flags_ as ::core::ffi::c_uint & EcsTermIsCacheable != 0
                    && !(*query).cache.is_null()
                {
                    (*op).kind = EcsQueryTreeUpPost as ::core::ffi::c_int as uint8_t;
                } else if (*query).pub_0.flags & EcsQueryNested as ecs_flags32_t != 0 {
                    (*op).kind = EcsQueryTreeUpPre as ::core::ffi::c_int as uint8_t;
                } else if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
                    && (*term).flags_ as ::core::ffi::c_uint & EcsTermIsToggle == 0
                {
                    (*op).kind = EcsQueryTreeUpNot as ::core::ffi::c_int as uint8_t;
                }
            }
        } else if ((*term).src.id & trav_flags) as ::core::ffi::c_ulonglong == EcsSelf | EcsUp {
            (*op).kind = EcsQuerySelfUp as ::core::ffi::c_int as uint8_t;
            if (*term).trav == EcsChildOf {
                if (*term).flags_ as ::core::ffi::c_uint & EcsTermIsCacheable != 0
                    && !(*query).cache.is_null()
                {
                    (*op).kind = EcsQueryTreeSelfUpPost as ::core::ffi::c_int as uint8_t;
                } else if (*query).pub_0.flags & EcsQueryNested as ecs_flags32_t != 0 {
                    (*op).kind = EcsQueryTreeSelfUpPre as ::core::ffi::c_int as uint8_t;
                } else if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
                    && (*term).flags_ as ::core::ffi::c_uint & EcsTermIsToggle == 0
                {
                    (*op).kind = EcsQueryTreeSelfUpNot as ::core::ffi::c_int as uint8_t;
                }
            }
        } else if (*term).flags_ as ::core::ffi::c_uint & (EcsTermMatchAny | EcsTermMatchAnySrc)
            != 0
        {
            (*op).kind = EcsQueryAndAny as ::core::ffi::c_int as uint8_t;
        } else if ((*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || (*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
            && (((*term).id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                == EcsWildcard
        {
            if (*op).kind as ::core::ffi::c_int == EcsQueryAnd as ::core::ffi::c_int {
                (*op).kind = EcsQueryAndWcTgt as ::core::ffi::c_int as uint8_t;
            } else {
                (*op).kind = EcsQueryWithWcTgt as ::core::ffi::c_int as uint8_t;
            }
        }
        if (*term).flags_ as ::core::ffi::c_uint & EcsTermNonFragmentingChildOf != 0
            && (*term).trav == 0
        {
            if (*query).pub_0.flags & EcsQueryNested as ecs_flags32_t != 0 {
                (*op).kind = EcsQueryTreePre as ::core::ffi::c_int as uint8_t;
            } else if !src_is_var {
                (*op).kind = EcsQueryTreeWith as ::core::ffi::c_int as uint8_t;
            } else if (*op).kind as ::core::ffi::c_int == EcsQueryAnd as ::core::ffi::c_int {
                if (*term).id as uint32_t as ecs_entity_t == EcsWildcard {
                    (*op).kind = EcsQueryTreeWildcard as ::core::ffi::c_int as uint8_t;
                } else {
                    (*op).kind = EcsQueryTree as ::core::ffi::c_int as uint8_t;
                }
                if (*term).flags_ as ::core::ffi::c_uint & EcsTermIsCacheable != 0 {
                    if !(*query).cache.is_null() {
                        (*op).kind = EcsQueryTreePost as ::core::ffi::c_int as uint8_t;
                    }
                }
            } else if (*op).kind as ::core::ffi::c_int == EcsQueryAndAny as ::core::ffi::c_int {
                if (*term).id as uint32_t != 0 {
                    (*op).kind = EcsQueryTreeWildcard as ::core::ffi::c_int as uint8_t;
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_compile_term(
    mut world: *mut ecs_world_t,
    mut query: *mut ecs_query_impl_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> ::core::ffi::c_int {
    let mut is_not: bool = false;
    let mut cond_write_state: ecs_write_flags_t = 0;
    let mut src_written: bool = false;
    let mut first_written: bool = false;
    let mut second_written: bool = false;
    let mut write_state: ecs_write_flags_t = 0;
    let mut current_block: u64;
    let mut term_id: ecs_id_t = (*term).id;
    let mut first_id: ecs_entity_t = (*term).first.id;
    let mut second_id: ecs_entity_t = (*term).second.id;
    let mut toggle_term: bool =
        (*term).flags_ as ::core::ffi::c_uint & EcsTermIsToggle != 0 as ::core::ffi::c_uint;
    let mut member_term: bool =
        (*term).flags_ as ::core::ffi::c_uint & EcsTermIsMember != 0 as ::core::ffi::c_uint;
    if member_term {
        flecs_query_compile_begin_member_term(world, term, ctx, first_id);
    }
    let mut q: *mut ecs_query_t = &raw mut (*query).pub_0;
    let mut first_term: bool = term == (*q).terms;
    let mut first_is_var: bool = (*term).first.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0;
    let mut second_is_var: bool =
        (*term).second.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0;
    let mut src_is_var: bool = (*term).src.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0;
    let mut src_is_wildcard: bool = src_is_var as ::core::ffi::c_int != 0
        && ((*term).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsWildcard as ::core::ffi::c_ulonglong
            || (*term).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                == EcsAny as ::core::ffi::c_ulonglong);
    let mut src_is_lookup: bool = false_0 != 0;
    let mut builtin_pred: bool = flecs_term_is_builtin_pred(term);
    let mut is_optional: bool =
        (*term).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int;
    let mut is_or: bool = flecs_term_is_or(q, term);
    let mut first_or: bool = false_0 != 0;
    let mut last_or: bool = false_0 != 0;
    let mut cond_write: bool = (*term).oper as ::core::ffi::c_int
        == EcsOptional as ::core::ffi::c_int
        || is_or as ::core::ffi::c_int != 0;
    let mut op: ecs_query_op_t = ecs_query_op_t {
        kind: 0 as uint8_t,
        flags: 0,
        field_index: 0,
        term_index: 0,
        prev: 0,
        next: 0,
        other: 0,
        match_flags: 0,
        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
        ),
        written: 0,
    };
    if is_or {
        first_or = first_term as ::core::ffi::c_int != 0
            || (*term.offset(-(1 as ::core::ffi::c_int) as isize)).oper as ::core::ffi::c_int
                != EcsOr as ::core::ffi::c_int;
        last_or = (*term).oper as ::core::ffi::c_int != EcsOr as ::core::ffi::c_int;
    }
    if (*term).oper as ::core::ffi::c_int == EcsAndFrom as ::core::ffi::c_int
        || (*term).oper as ::core::ffi::c_int == EcsOrFrom as ::core::ffi::c_int
        || (*term).oper as ::core::ffi::c_int == EcsNotFrom as ::core::ffi::c_int
    {
        let mut type_0: *const ecs_type_t =
            ecs_get_type(world, (*term).id as ecs_entity_t as ecs_entity_t);
        if type_0.is_null() {
            (*ctx).skipped += 1;
            return 0 as ::core::ffi::c_int;
        }
        let mut i: int32_t = 0;
        let mut count: int32_t = (*type_0).count;
        let mut ti_ids: *mut ecs_id_t = (*type_0).array;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut ti_id: ecs_id_t = *ti_ids.offset(i as isize);
            let mut cr: *mut ecs_component_record_t = flecs_components_get(world, ti_id);
            if (*cr).flags & EcsIdOnInstantiateDontInherit as ecs_flags32_t == 0 {
                break;
            }
            i += 1;
        }
        if i == count {
            (*ctx).skipped += 1;
            return 0 as ::core::ffi::c_int;
        }
    }
    if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int && (*term).id == EcsAny {
        op.kind = EcsQueryNothing as ::core::ffi::c_int as uint8_t;
        flecs_query_op_insert(&raw mut op, ctx);
        return 0 as ::core::ffi::c_int;
    }
    if first_or {
        (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).cond_written_or =
            (*ctx).cond_written;
        (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).in_or = true_0 != 0;
    } else if is_or {
        (*ctx).written =
            (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).written_or;
    }
    if (*term).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags == 0
        && (*term).src.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
    {
        if !(flecs_query_compile_0_src(world, query, term, ctx) != 0) {
            return 0 as ::core::ffi::c_int;
        }
    } else {
        if builtin_pred {
            let mut id_noflags: ecs_entity_t =
                ((*term).second.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_entity_t;
            if id_noflags == EcsWildcard || id_noflags == EcsAny {
                if !is_or {
                    return 0 as ::core::ffi::c_int;
                }
                op.field_index = flecs_ito_(
                    ::core::mem::size_of::<int8_t>() as size_t,
                    flecs_signed_int8_t__ != 0,
                    ((*term).field_index as ::core::ffi::c_int) < 0 as ::core::ffi::c_int,
                    (*term).field_index as uint64_t,
                    b"illegal conversion from value (term->field_index) to type int8_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int8_t;
                op.term_index = flecs_ito_(
                    ::core::mem::size_of::<int8_t>() as size_t,
                    flecs_signed_int8_t__ != 0,
                    (term.offset_from((*q).terms) as ::core::ffi::c_long)
                        < 0 as ::core::ffi::c_long,
                    term.offset_from((*q).terms) as ::core::ffi::c_long as uint64_t,
                    b"illegal conversion from value (term - q->terms) to type int8_t\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) as int8_t;
                op.kind = EcsQueryNothing as ::core::ffi::c_int as uint8_t;
                if first_or {
                    flecs_query_begin_block_or(&raw mut op, term, ctx);
                    (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).written_or =
                        (*ctx).written;
                }
                flecs_query_op_insert(&raw mut op, ctx);
                (*(*ctx).cur).lbl_query =
                    flecs_itolbl((ecs_vec_count((*ctx).ops) - 1 as int32_t) as int64_t);
                flecs_query_mark_last_or_op(ctx);
                if last_or {
                    flecs_query_end_block_or(query, ctx);
                }
                return 0 as ::core::ffi::c_int;
            }
        }
        op.field_index = flecs_ito_(
            ::core::mem::size_of::<int8_t>() as size_t,
            flecs_signed_int8_t__ != 0,
            ((*term).field_index as ::core::ffi::c_int) < 0 as ::core::ffi::c_int,
            (*term).field_index as uint64_t,
            b"illegal conversion from value (term->field_index) to type int8_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int8_t;
        op.term_index = flecs_ito_(
            ::core::mem::size_of::<int8_t>() as size_t,
            flecs_signed_int8_t__ != 0,
            (term.offset_from((*q).terms) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
            term.offset_from((*q).terms) as ::core::ffi::c_long as uint64_t,
            b"illegal conversion from value (term - q->terms) to type int8_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int8_t;
        if (*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            op.flags = (op.flags as ::core::ffi::c_int | EcsQueryIsValuePair) as ecs_flags8_t;
        }
        flecs_query_set_op_kind(query, &raw mut op, term, src_is_var);
        is_not =
            (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int && !builtin_pred;
        if op.kind as ::core::ffi::c_int == EcsQuerySparseNot as ::core::ffi::c_int
            || op.kind as ::core::ffi::c_int == EcsQueryTreeUpNot as ::core::ffi::c_int
            || op.kind as ::core::ffi::c_int == EcsQueryTreeSelfUpNot as ::core::ffi::c_int
        {
            is_not = false_0 != 0;
        }
        cond_write_state = (*ctx).cond_written;
        flecs_query_compile_term_ref(
            world,
            query,
            &raw mut op,
            &raw mut (*term).first,
            &raw mut op.first,
            EcsQueryFirst as ecs_flags8_t,
            EcsVarEntity,
            ctx,
            true_0 != 0,
        );
        flecs_query_compile_term_ref(
            world,
            query,
            &raw mut op,
            &raw mut (*term).second,
            &raw mut op.second,
            EcsQuerySecond as ecs_flags8_t,
            EcsVarEntity,
            ctx,
            true_0 != 0,
        );
        flecs_query_compile_term_ref(
            world,
            query,
            &raw mut op,
            &raw mut (*term).src,
            &raw mut op.src,
            EcsQuerySrc as ecs_flags8_t,
            EcsVarAny,
            ctx,
            true_0 != 0,
        );
        src_written = true_0 != 0;
        if src_is_var {
            src_is_lookup = !(*(*query).vars.offset(op.src.var as isize))
                .lookup
                .is_null();
            src_written =
                flecs_query_is_written(op.src.var, (*ctx).written as uint64_t as uint64_t);
        }
        first_written = false;
        second_written = false;
        if !(flecs_query_compile_ensure_vars(
            query,
            &raw mut op,
            &raw mut op.first,
            EcsQueryFirst as ecs_flags16_t,
            ctx,
            cond_write,
            &raw mut first_written,
        ) != 0)
        {
            if !(flecs_query_compile_ensure_vars(
                query,
                &raw mut op,
                &raw mut op.second,
                EcsQuerySecond as ecs_flags16_t,
                ctx,
                cond_write,
                &raw mut second_written,
            ) != 0)
            {
                if first_or {
                    (*(&raw mut (*ctx).ctrlflow as *mut ecs_query_compile_ctrlflow_t)).written_or =
                        (*ctx).written;
                }
                if src_is_var as ::core::ffi::c_int != 0
                    && !src_written
                    && !src_is_wildcard
                    && !src_is_lookup
                {
                    src_written = flecs_query_select_all(q, term, &raw mut op, op.src.var, ctx);
                }
                if src_is_var as ::core::ffi::c_int != 0
                    && src_written as ::core::ffi::c_int != 0
                    && (builtin_pred as ::core::ffi::c_int != 0
                        || member_term as ::core::ffi::c_int != 0)
                    && (*term).oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int
                {
                    if (*(*query).vars.offset(op.src.var as isize)).kind as ::core::ffi::c_int
                        == EcsVarTable as ::core::ffi::c_int
                    {
                        flecs_query_compile_term_ref(
                            world,
                            query,
                            &raw mut op,
                            &raw mut (*term).src,
                            &raw mut op.src,
                            EcsQuerySrc as ecs_flags8_t,
                            EcsVarEntity,
                            ctx,
                            true_0 != 0,
                        );
                        let ref mut fresh0 = (*(&raw mut (*ctx).ctrlflow
                            as *mut ecs_query_compile_ctrlflow_t))
                            .written_or;
                        *fresh0 = (*fresh0 as ::core::ffi::c_ulonglong
                            | (1 as ::core::ffi::c_ulonglong) << op.src.var as ::core::ffi::c_int)
                            as ecs_write_flags_t;
                    }
                }
                if !(flecs_query_compile_ensure_vars(
                    query,
                    &raw mut op,
                    &raw mut op.src,
                    EcsQuerySrc as ecs_flags16_t,
                    ctx,
                    cond_write,
                    ::core::ptr::null_mut::<bool>(),
                ) != 0)
                {
                    if (*term).flags_ as ::core::ffi::c_uint & EcsTermMatchAnySrc != 0 {
                        op.kind = EcsQueryIds as ::core::ffi::c_int as uint8_t;
                        if !first_written || !second_written {
                            if !first_written {
                                let mut tgt: ecs_entity_t = (*term).id as uint32_t as ecs_entity_t;
                                if (*term).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                                    != EcsAny as ::core::ffi::c_ulonglong
                                {
                                    if ((*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                                        == ECS_PAIR as ::core::ffi::c_ulonglong
                                        || (*term).id as ::core::ffi::c_ulonglong
                                            & ECS_ID_FLAGS_MASK
                                            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                                        && tgt != EcsWildcard
                                        && tgt != EcsAny
                                    {
                                        op.kind = EcsQueryIdsLeft as ::core::ffi::c_int as uint8_t;
                                    } else {
                                        op.kind = EcsQueryIdsAll as ::core::ffi::c_int as uint8_t;
                                    }
                                } else if ((*term).id as ::core::ffi::c_ulonglong
                                    & ECS_ID_FLAGS_MASK
                                    == ECS_PAIR as ::core::ffi::c_ulonglong
                                    || (*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                                        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                                    && tgt == EcsWildcard
                                {
                                    op.kind = EcsQueryIdsAll as ::core::ffi::c_int as uint8_t;
                                }
                            } else if (*term).second.id as ::core::ffi::c_ulonglong
                                & !EcsTermRefFlags
                                != EcsAny as ::core::ffi::c_ulonglong
                                && ((*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                                    == ECS_PAIR as ::core::ffi::c_ulonglong
                                    || (*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                                        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                            {
                                op.kind = EcsQueryIdsRight as ::core::ffi::c_int as uint8_t;
                            }
                            op.src.entity = 0 as ecs_entity_t;
                            src_is_var = false_0 != 0;
                            op.flags = (op.flags as ::core::ffi::c_int
                                & !(EcsQueryIsVar << EcsQuerySrc) as ecs_flags8_t
                                    as ::core::ffi::c_int)
                                as ecs_flags8_t;
                            op.flags = (op.flags as ::core::ffi::c_int
                                & !(EcsQueryIsEntity << EcsQuerySrc) as ecs_flags8_t
                                    as ::core::ffi::c_int)
                                as ecs_flags8_t;
                        }
                    } else if !src_written
                        && (*term).id == EcsAny
                        && op.kind as ::core::ffi::c_int == EcsQueryAndAny as ::core::ffi::c_int
                    {
                        if !src_is_lookup {
                            op.kind = EcsQueryAll as ::core::ffi::c_int as uint8_t;
                        }
                    }
                    if (*term).flags_ as ::core::ffi::c_uint & EcsTermTransitive != 0
                        && src_is_var as ::core::ffi::c_int != 0
                        && second_is_var as ::core::ffi::c_int != 0
                    {
                        if !src_written && !second_written {
                            flecs_query_insert_unconstrained_transitive(
                                query,
                                &raw mut op,
                                ctx,
                                cond_write,
                            );
                        }
                    }
                    if (*ctx).cond_written != 0 {
                        if !is_or || first_or as ::core::ffi::c_int != 0 {
                            flecs_query_begin_block_cond_eval(&raw mut op, ctx, cond_write_state);
                        }
                    }
                    if toggle_term as ::core::ffi::c_int != 0 && is_not as ::core::ffi::c_int != 0 {
                        is_not = false_0 != 0;
                        is_optional = true_0 != 0;
                    }
                    if is_not {
                        flecs_query_begin_block(EcsQueryNot, ctx);
                    } else if is_optional {
                        flecs_query_begin_block(EcsQueryOptional, ctx);
                    } else if first_or {
                        flecs_query_begin_block_or(&raw mut op, term, ctx);
                    }
                    op.match_flags = (*term).flags_;
                    write_state = (*ctx).written;
                    if first_is_var {
                        op.flags = (op.flags as ::core::ffi::c_int
                            & !(EcsQueryIsEntity << EcsQueryFirst) as ecs_flags8_t
                                as ::core::ffi::c_int)
                            as ecs_flags8_t;
                        op.flags = (op.flags as ::core::ffi::c_int | EcsQueryIsVar << EcsQueryFirst)
                            as ecs_flags8_t;
                    }
                    if (*term).src.id as ::core::ffi::c_ulonglong & EcsSelf != 0 {
                        op.flags =
                            (op.flags as ::core::ffi::c_int | EcsQueryIsSelf) as ecs_flags8_t;
                    }
                    if first_is_var {
                        if flecs_query_compile_lookup(query, op.first.var, ctx, cond_write) {
                            write_state = (write_state as ::core::ffi::c_ulonglong
                                | (1 as ::core::ffi::c_ulonglong)
                                    << op.first.var as ::core::ffi::c_int)
                                as ecs_write_flags_t;
                        }
                    }
                    if src_is_var {
                        if flecs_query_compile_lookup(query, op.src.var, ctx, cond_write) {
                            write_state = (write_state as ::core::ffi::c_ulonglong
                                | (1 as ::core::ffi::c_ulonglong)
                                    << op.src.var as ::core::ffi::c_int)
                                as ecs_write_flags_t;
                        }
                    }
                    if second_is_var {
                        if flecs_query_compile_lookup(query, op.second.var, ctx, cond_write) {
                            write_state = (write_state as ::core::ffi::c_ulonglong
                                | (1 as ::core::ffi::c_ulonglong)
                                    << op.second.var as ::core::ffi::c_int)
                                as ecs_write_flags_t;
                        }
                    }
                    if builtin_pred {
                        if flecs_query_compile_builtin_pred(q, term, &raw mut op, write_state) != 0
                        {
                            current_block = 6854714193578392113;
                        } else {
                            current_block = 5710330377809666066;
                        }
                    } else {
                        current_block = 5710330377809666066;
                    }
                    match current_block {
                        6854714193578392113 => {}
                        _ => {
                            if !src_written
                                && op.src.var as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                            {
                                op.other = flecs_itolbl(flecs_query_to_table_flags(q) as int64_t);
                            }
                            if src_is_var {
                                flecs_query_write(op.src.var, &raw mut op.written);
                                flecs_query_write_ctx(op.src.var, ctx, cond_write);
                            }
                            if first_is_var {
                                flecs_query_write(op.first.var, &raw mut op.written);
                                flecs_query_write_ctx(op.first.var, ctx, cond_write);
                            }
                            if second_is_var {
                                flecs_query_write(op.second.var, &raw mut op.written);
                                flecs_query_write_ctx(op.second.var, ctx, cond_write);
                            }
                            flecs_query_op_insert(&raw mut op, ctx);
                            (*(*ctx).cur).lbl_query =
                                flecs_itolbl((ecs_vec_count((*ctx).ops) - 1 as int32_t) as int64_t);
                            if is_or as ::core::ffi::c_int != 0 && !member_term {
                                flecs_query_mark_last_or_op(ctx);
                            }
                            if src_is_var {
                                if first_is_var {
                                    flecs_query_insert_contains(
                                        query,
                                        op.src.var,
                                        op.first.var,
                                        ctx,
                                    );
                                }
                                if second_is_var as ::core::ffi::c_int != 0
                                    && !(first_is_var as ::core::ffi::c_int != 0
                                        && op.first.var as ::core::ffi::c_int
                                            == op.second.var as ::core::ffi::c_int)
                                {
                                    flecs_query_insert_contains(
                                        query,
                                        op.src.var,
                                        op.second.var,
                                        ctx,
                                    );
                                }
                            }
                            if !ecs_id_is_wildcard(first_id as ecs_id_t as ecs_id_t) {
                                if first_is_var as ::core::ffi::c_int != 0
                                    && second_is_var as ::core::ffi::c_int != 0
                                    && !first_written
                                    && op.first.var as ::core::ffi::c_int
                                        == op.second.var as ::core::ffi::c_int
                                {
                                    flecs_query_insert_pair_eq((*term).field_index as int32_t, ctx);
                                }
                            }
                            if is_not {
                                flecs_query_end_block(ctx, true_0 != 0);
                            } else if is_optional {
                                flecs_query_end_block(ctx, true_0 != 0);
                            }
                            if member_term {
                                flecs_query_compile_end_member_term(
                                    world,
                                    query,
                                    &raw mut op,
                                    term,
                                    ctx,
                                    term_id,
                                    first_id,
                                    second_id,
                                    cond_write,
                                );
                                if is_or {
                                    flecs_query_mark_last_or_op(ctx);
                                }
                            }
                            if last_or {
                                flecs_query_end_block_or(query, ctx);
                            }
                            if (*(*ctx).cur).lbl_cond_eval as ::core::ffi::c_int != 0
                                && (first_is_var as ::core::ffi::c_int != 0
                                    || second_is_var as ::core::ffi::c_int != 0
                                    || src_is_var as ::core::ffi::c_int != 0)
                            {
                                if !is_or || last_or as ::core::ffi::c_int != 0 {
                                    flecs_query_end_block_cond_eval(ctx);
                                }
                            }
                            if (*term).flags_ as ::core::ffi::c_uint & EcsTermIdInherited != 0 {
                                if is_not {
                                    let mut set_id: ecs_query_op_t = ecs_query_op_t {
                                        kind: 0 as uint8_t,
                                        flags: 0,
                                        field_index: 0,
                                        term_index: 0,
                                        prev: 0,
                                        next: 0,
                                        other: 0,
                                        match_flags: 0,
                                        src: ::core::mem::transmute::<_, ecs_query_ref_t>(
                                            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
                                        ),
                                        first: ::core::mem::transmute::<_, ecs_query_ref_t>(
                                            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
                                        ),
                                        second: ::core::mem::transmute::<_, ecs_query_ref_t>(
                                            [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
                                        ),
                                        written: 0,
                                    };
                                    set_id.kind = EcsQuerySetId as ::core::ffi::c_int as uint8_t;
                                    set_id.first.entity = (*term).id as ecs_entity_t;
                                    set_id.flags =
                                        (EcsQueryIsEntity << EcsQueryFirst) as ecs_flags8_t;
                                    set_id.field_index = flecs_ito_(
                                        ::core::mem::size_of::<int8_t>() as size_t,
                                        flecs_signed_int8_t__ != 0,
                                        ((*term).field_index as ::core::ffi::c_int)
                                            < 0 as ::core::ffi::c_int,
                                        (*term).field_index as uint64_t,
                                        b"illegal conversion from value (term->field_index) to type int8_t\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    ) as int8_t;
                                    flecs_query_op_insert(&raw mut set_id, ctx);
                                }
                            }
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}

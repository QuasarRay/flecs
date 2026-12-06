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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn ecs_vec_reset(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ecs_vec_t;
    fn ecs_vec_clear(vec: *mut ecs_vec_t);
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
    fn flecs_balloc(allocator: *mut ecs_block_allocator_t) -> *mut ::core::ffi::c_void;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bcalloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_allocator_get(a: *mut ecs_allocator_t, size: ecs_size_t)
        -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    static EcsAny: ecs_entity_t;
    static EcsThis: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsScopeOpen: ecs_entity_t;
    static EcsScopeClose: ecs_entity_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_term_match_this(term: *const ecs_term_t) -> bool;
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
    fn flecs_name_index_init_if(hm: *mut ecs_hashmap_t, allocator: *mut ecs_allocator_t);
    fn flecs_name_index_ensure(
        map: *mut ecs_hashmap_t,
        id: uint64_t,
        name: *const ::core::ffi::c_char,
        length: ecs_size_t,
        hash: uint64_t,
    );
    static mut flecs_this_array: ecs_query_var_t;
    static mut flecs_this_name_array: *mut ::core::ffi::c_char;
    fn flecs_query_find_var_id(
        query: *const ecs_query_impl_t,
        name: *const ::core::ffi::c_char,
        kind: ecs_var_kind_t,
    ) -> ecs_var_id_t;
    fn flecs_query_compile_term(
        world: *mut ecs_world_t,
        query: *mut ecs_query_impl_t,
        term: *mut ecs_term_t,
        ctx: *mut ecs_query_compile_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_query_compile_term_ref(
        world: *mut ecs_world_t,
        query: *mut ecs_query_impl_t,
        op: *mut ecs_query_op_t,
        term_ref: *mut ecs_term_ref_t,
        ref_0: *mut ecs_query_ref_t,
        ref_kind: ecs_flags8_t,
        kind: ecs_var_kind_t,
        ctx: *mut ecs_query_compile_ctx_t,
        create_wildcard_vars: bool,
    );
    fn flecs_query_write(var_id: ecs_var_id_t, written: *mut uint64_t);
    fn flecs_query_write_ctx(
        var_id: ecs_var_id_t,
        ctx: *mut ecs_query_compile_ctx_t,
        cond_write: bool,
    );
    fn flecs_query_op_insert(
        op: *mut ecs_query_op_t,
        ctx: *mut ecs_query_compile_ctx_t,
    ) -> ecs_query_lbl_t;
    fn flecs_query_insert_each(
        tvar: ecs_var_id_t,
        evar: ecs_var_id_t,
        ctx: *mut ecs_query_compile_ctx_t,
        cond_write: bool,
    );
    fn flecs_itovar(val: int64_t) -> ecs_var_id_t;
    fn flecs_term_ref_var_name(ref_0: *mut ecs_term_ref_t) -> *const ::core::ffi::c_char;
    fn flecs_term_ref_is_wildcard(ref_0: *mut ecs_term_ref_t) -> bool;
    fn flecs_term_is_builtin_pred(term: *mut ecs_term_t) -> bool;
    fn flecs_term_is_fixed_id(q: *mut ecs_query_t, term: *mut ecs_term_t) -> bool;
    fn flecs_term_is_or(q: *const ecs_query_t, term: *const ecs_term_t) -> bool;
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
pub type ecs_inout_kind_t = ::core::ffi::c_uint;
pub const EcsOut: ecs_inout_kind_t = 5;
pub const EcsIn: ecs_inout_kind_t = 4;
pub const EcsInOut: ecs_inout_kind_t = 3;
pub const EcsInOutFilter: ecs_inout_kind_t = 2;
pub const EcsInOutNone: ecs_inout_kind_t = 1;
pub const EcsInOutDefault: ecs_inout_kind_t = 0;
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
pub const EcsQueryMatchOnlySelf: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 13 as ::core::ffi::c_uint;
pub const EcsQueryMatchWildcards: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 14 as ::core::ffi::c_uint;
pub const EcsQueryIsTrivial: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 23 as ::core::ffi::c_uint;
pub const EcsQueryIsCacheable: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_uint;
pub const EcsQueryHasTableThisVar: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 26 as ::core::ffi::c_uint;
pub const EcsQueryCacheWithFilter: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_uint;
pub const EcsTermTransitive: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int;
pub const EcsTermIsTrivial: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_int;
pub const EcsTermIsCacheable: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int;
pub const EcsTermIsScope: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 7 as ::core::ffi::c_int;
pub const EcsTermIsMember: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int;
pub const EcsTermIsToggle: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 9 as ::core::ffi::c_int;
pub const EcsTermIsOr: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 11 as ::core::ffi::c_int;
pub const EcsTermDontFragment: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 12 as ::core::ffi::c_int;
pub const EcsTermNonFragmentingChildOf: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 13 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const EcsQueryTableOnly: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 7 as ::core::ffi::c_uint;
pub const EcsQueryMaxVarCount: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const EcsVarNone: ecs_var_id_t = -(1 as ::core::ffi::c_int) as ecs_var_id_t;
pub const EcsThisName: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"this\0") };
pub const EcsQueryIsVar: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const EcsQuerySrc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EcsQueryFirst: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EcsQuerySecond: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const flecs_signed_int8_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_int16_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_query_needs_plan(mut query: *const ecs_query_impl_t) -> bool {
    let mut flags: ecs_flags32_t = (*query).pub_0.flags;
    if !(*query).cache.is_null() {
        if flags & EcsQueryIsCacheable as ecs_flags32_t != 0 {
            if flags & EcsQueryCacheWithFilter as ecs_flags32_t == 0 {
                return false_0 != 0;
            }
        }
    } else {
        let mut trivial_flags: ecs_flags32_t =
            EcsQueryIsTrivial as ecs_flags32_t | EcsQueryMatchOnlySelf as ecs_flags32_t;
        if flags & trivial_flags == trivial_flags {
            if flags & EcsQueryMatchWildcards as ecs_flags32_t == 0 {
                return false_0 != 0;
            }
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_compile_trivial(mut query: *mut ecs_query_impl_t) {
    (*query).pub_0.var_count = 1 as int8_t;
    (*query).var_count = 1 as ::core::ffi::c_int as int32_t;
    (*query).var_size = 1 as ::core::ffi::c_int as int32_t;
    (*query).vars = &raw mut flecs_this_array;
    (*query).pub_0.vars = &raw mut flecs_this_name_array;
    (*query).pub_0.flags =
        ((*query).pub_0.flags as ::core::ffi::c_uint | EcsQueryHasTableThisVar) as ecs_flags32_t;
}
unsafe extern "C" fn flecs_query_var_is_anonymous(
    mut query: *const ecs_query_impl_t,
    mut var_id: ecs_var_id_t,
) -> bool {
    let mut var: *mut ecs_query_var_t =
        (*query).vars.offset(var_id as isize) as *mut ecs_query_var_t;
    return (*var).anonymous;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_add_var(
    mut query: *mut ecs_query_impl_t,
    mut name: *const ::core::ffi::c_char,
    mut vars: *mut ecs_vec_t,
    mut kind: ecs_var_kind_t,
) -> ecs_var_id_t {
    let mut dot: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if !name.is_null() {
        dot = strchr(name, '.' as i32);
        if !dot.is_null() {
            kind = EcsVarEntity;
        }
    }
    let mut var_index: *mut ecs_hashmap_t = ::core::ptr::null_mut::<ecs_hashmap_t>();
    let mut var_id: ecs_var_id_t = EcsVarNone;
    if !name.is_null() {
        if kind as ::core::ffi::c_uint == EcsVarAny as ::core::ffi::c_int as ::core::ffi::c_uint {
            var_id = flecs_query_find_var_id(query, name, EcsVarEntity);
            if var_id as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int {
                return var_id;
            }
            var_id = flecs_query_find_var_id(query, name, EcsVarTable);
            if var_id as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int {
                return var_id;
            }
            kind = EcsVarTable;
        } else {
            var_id = flecs_query_find_var_id(query, name, kind);
            if var_id as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int {
                return var_id;
            }
        }
        if kind as ::core::ffi::c_uint == EcsVarTable as ::core::ffi::c_int as ::core::ffi::c_uint {
            var_index = &raw mut (*query).tvar_index;
        } else {
            var_index = &raw mut (*query).evar_index;
        }
        if kind as ::core::ffi::c_uint == EcsVarEntity as ::core::ffi::c_int as ::core::ffi::c_uint
            && var_id as ::core::ffi::c_int == EcsVarNone as ::core::ffi::c_int
        {
            var_id = flecs_query_find_var_id(query, name, EcsVarTable);
        }
    }
    let mut var: *mut ecs_query_var_t = ::core::ptr::null_mut::<ecs_query_var_t>();
    let mut result: ecs_var_id_t = 0;
    if !vars.is_null() {
        var = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            vars,
            ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
        ) as *mut ecs_query_var_t;
        (*var).id = flecs_itovar(ecs_vec_count(vars) as int64_t);
        result = (*var).id;
    } else {
        if !((*query).var_count < (*query).var_size) {
            ecs_assert_log_(
                7 as int32_t,
                b"query->var_count < query->var_size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                107 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*query).var_count < (*query).var_size {
            } else {
                __assert_fail(
                    b"query->var_count < query->var_size\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    107 as ::core::ffi::c_uint,
                    b"ecs_var_id_t flecs_query_add_var(ecs_query_impl_t *, const char *, ecs_vec_t *, ecs_var_kind_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        var = (*query).vars.offset((*query).var_count as isize) as *mut ecs_query_var_t;
        (*var).id = flecs_itovar((*query).var_count as int64_t);
        result = (*var).id;
        (*query).var_count += 1;
    }
    (*var).kind = flecs_ito_(
        ::core::mem::size_of::<int8_t>() as size_t,
        flecs_signed_int8_t__ != 0,
        (kind as ::core::ffi::c_uint) < 0 as ::core::ffi::c_uint,
        kind as uint64_t,
        b"illegal conversion from value (kind) to type int8_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int8_t;
    (*var).name = name;
    (*var).table_id = var_id;
    (*var).base_id = 0 as ecs_var_id_t;
    (*var).lookup = ::core::ptr::null::<::core::ffi::c_char>();
    (*var).label = ::core::ptr::null::<::core::ffi::c_char>();
    if !name.is_null() {
        flecs_name_index_init_if(var_index, ::core::ptr::null_mut::<ecs_allocator_t>());
        flecs_name_index_ensure(
            var_index,
            (*var).id as uint64_t,
            name,
            0 as ecs_size_t,
            0 as uint64_t,
        );
        (*var).anonymous =
            *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '_' as i32;
        if !dot.is_null() {
            if !((*var).table_id as ::core::ffi::c_int
                == -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"var->table_id == EcsVarNone\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    127 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if (*var).table_id as ::core::ffi::c_int
                    == -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int
                {
                } else {
                    __assert_fail(
                        b"var->table_id == ((ecs_var_id_t)-1)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        127 as ::core::ffi::c_uint,
                        b"ecs_var_id_t flecs_query_add_var(ecs_query_impl_t *, const char *, ecs_vec_t *, ecs_var_kind_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*var).lookup = dot.offset(1 as ::core::ffi::c_int as isize);
        }
    }
    return result;
}
unsafe extern "C" fn flecs_query_add_var_for_term_id(
    mut query: *mut ecs_query_impl_t,
    mut term_id: *mut ecs_term_ref_t,
    mut vars: *mut ecs_vec_t,
    mut kind: ecs_var_kind_t,
) -> ecs_var_id_t {
    let mut name: *const ::core::ffi::c_char = flecs_term_ref_var_name(term_id);
    if name.is_null() {
        return EcsVarNone;
    }
    return flecs_query_add_var(query, name, vars, kind);
}
unsafe extern "C" fn flecs_query_discover_vars(
    mut stage: *mut ecs_stage_t,
    mut query: *mut ecs_query_impl_t,
) -> ::core::ffi::c_int {
    let mut var_count: int32_t = 0;
    let mut query_vars: *mut ecs_query_var_t = ::core::ptr::null_mut::<ecs_query_var_t>();
    let mut var_names: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut current_block: u64;
    let mut vars: *mut ecs_vec_t = &raw mut (*stage).variables;
    ecs_vec_reset(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        vars,
        ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
    );
    let mut terms: *mut ecs_term_t = (*query).pub_0.terms;
    let mut i: int32_t = 0;
    let mut anonymous_count: int32_t = 0 as int32_t;
    let mut count: int32_t = (*query).pub_0.term_count as int32_t;
    let mut anonymous_table_count: int32_t = 0 as int32_t;
    let mut scope: int32_t = 0 as int32_t;
    let mut scoped_var_index: int32_t = 0 as int32_t;
    let mut table_this: bool = false_0 != 0;
    let mut entity_before_table_this: bool = false_0 != 0;
    (*query).pub_0.flags =
        ((*query).pub_0.flags as ::core::ffi::c_uint | EcsQueryHasTableThisVar) as ecs_flags32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(i < count) {
            current_block = 7858101417678297991;
            break;
        }
        let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        let mut first: *mut ecs_term_ref_t = &raw mut (*term).first;
        let mut second: *mut ecs_term_ref_t = &raw mut (*term).second;
        let mut src: *mut ecs_term_ref_t = &raw mut (*term).src;
        if (*first).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsScopeOpen as ::core::ffi::c_ulonglong
        {
            if scope == 0 {
                scoped_var_index = ecs_vec_count(vars);
            }
            scope += 1;
        } else if (*first).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsScopeClose as ::core::ffi::c_ulonglong
        {
            scope -= 1;
            if scope == 0 {
                let mut v: int32_t = 0;
                v = scoped_var_index;
                while v < ecs_vec_count(vars) {
                    (*(ecs_vec_get(
                        vars,
                        ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
                        v,
                    ) as *mut ecs_query_var_t))
                        .anonymous = true_0 != 0;
                    v += 1;
                }
            }
        } else {
            let mut first_var_id: ecs_var_id_t =
                flecs_query_add_var_for_term_id(query, first, vars, EcsVarEntity);
            if first_var_id as ::core::ffi::c_int == EcsVarNone as ::core::ffi::c_int {
                if flecs_term_ref_is_wildcard(first) {
                    anonymous_count += 1;
                }
            }
            if (*src).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
                && (*src).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                    != EcsThis as ::core::ffi::c_ulonglong
            {
                let mut var_name: *const ::core::ffi::c_char = flecs_term_ref_var_name(src);
                if !var_name.is_null() {
                    let mut var_id: ecs_var_id_t =
                        flecs_query_find_var_id(query, var_name, EcsVarEntity);
                    if var_id as ::core::ffi::c_int == EcsVarNone as ::core::ffi::c_int
                        || var_id as ::core::ffi::c_int == first_var_id as ::core::ffi::c_int
                    {
                        var_id = flecs_query_add_var(query, var_name, vars, EcsVarEntity);
                    }
                    if var_id as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int {
                        let mut var: *mut ecs_query_var_t = ecs_vec_get(
                            vars,
                            ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
                            var_id as int32_t - 1 as int32_t,
                        )
                            as *mut ecs_query_var_t;
                        if var.is_null() {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"var != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                233 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label: {
                            if !var.is_null() {
                            } else {
                                __assert_fail(
                                    b"var != ((void*)0)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    233 as ::core::ffi::c_uint,
                                    b"int flecs_query_discover_vars(ecs_stage_t *, ecs_query_impl_t *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        if (*var).lookup.is_null() {
                            (*var).kind = EcsVarAny as ::core::ffi::c_int as int8_t;
                            anonymous_table_count += 1;
                        }
                        if (1 as ::core::ffi::c_ulonglong)
                            << (*term).field_index as ::core::ffi::c_int
                            & (*query).pub_0.data_fields as ::core::ffi::c_ulonglong
                            != 0
                        {
                            if (*var).anonymous {
                                ecs_log_(
                                    -(3 as int32_t),
                                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    248 as int32_t,
                                    b"can't use anonymous variable '%s' as source of data term\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*var).name,
                                );
                                current_block = 4119958649382535538;
                                break;
                            }
                        }
                        if (*query).src_vars.is_null() {
                            (*query).src_vars = flecs_bcalloc_w_dbg_info(
                                flecs_allocator_get(
                                    &raw mut (*stage).allocator,
                                    ::core::mem::size_of::<ecs_var_id_t>() as ecs_size_t
                                        * (*query).pub_0.field_count as ecs_size_t,
                                ),
                                b"ecs_var_id_t\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut ecs_var_id_t;
                        }
                        *(*query).src_vars.offset((*term).field_index as isize) = var_id;
                    }
                } else if flecs_term_ref_is_wildcard(src) {
                    anonymous_count += 1;
                }
            } else if (*src).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
                && (*src).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                    == EcsThis as ::core::ffi::c_ulonglong
            {
                if flecs_term_is_builtin_pred(term) as ::core::ffi::c_int != 0
                    && (*term).oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int
                {
                    flecs_query_add_var(query, EcsThisName.as_ptr(), vars, EcsVarEntity);
                }
            }
            if flecs_query_add_var_for_term_id(query, second, vars, EcsVarEntity)
                as ::core::ffi::c_int
                == EcsVarNone as ::core::ffi::c_int
            {
                if flecs_term_ref_is_wildcard(second) {
                    anonymous_count += 1;
                }
            }
            if (*src).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
                && (*second).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
            {
                if (*term).flags_ as ::core::ffi::c_uint & EcsTermTransitive != 0 {
                    anonymous_count += 1;
                }
            }
            if (*term).flags_ as ::core::ffi::c_uint & EcsTermIsMember != 0 {
                flecs_query_add_var_for_term_id(query, src, vars, EcsVarEntity);
            }
            if (*src).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                == EcsThis as ::core::ffi::c_ulonglong
            {
                table_this = true_0 != 0;
            }
            let mut first_is_this: bool = (*first).id as ::core::ffi::c_ulonglong
                & !EcsTermRefFlags
                == EcsThis as ::core::ffi::c_ulonglong
                && (*first).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0;
            let mut second_is_this: bool = (*second).id as ::core::ffi::c_ulonglong
                & !EcsTermRefFlags
                == EcsThis as ::core::ffi::c_ulonglong
                && (*second).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0;
            if first_is_this as ::core::ffi::c_int != 0 || second_is_this as ::core::ffi::c_int != 0
            {
                if !table_this {
                    entity_before_table_this = true_0 != 0;
                }
            }
        }
        i += 1;
    }
    match current_block {
        7858101417678297991 => {
            var_count = ecs_vec_count(vars);
            i = 0 as ::core::ffi::c_int as int32_t;
            loop {
                if !(i < var_count) {
                    current_block = 3879520548144599102;
                    break;
                }
                let mut var_0: *mut ecs_query_var_t = ecs_vec_get(
                    vars,
                    ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
                    i,
                ) as *mut ecs_query_var_t;
                if !(*var_0).lookup.is_null() {
                    let mut var_name_0: *mut ::core::ffi::c_char = ecs_os_strdup_((*var_0).name);
                    *var_name_0.offset(
                        ((*var_0).lookup.offset_from((*var_0).name) as ::core::ffi::c_long
                            - 1 as ::core::ffi::c_long) as isize,
                    ) = '\0' as i32 as ::core::ffi::c_char;
                    let mut base_entity_id: ecs_var_id_t =
                        flecs_query_find_var_id(query, var_name_0, EcsVarEntity);
                    if base_entity_id as ::core::ffi::c_int == EcsVarNone as ::core::ffi::c_int {
                        if strcmp(
                            var_name_0,
                            b"this\0" as *const u8 as *const ::core::ffi::c_char,
                        ) != 0
                        {
                            ecs_log_(
                                -(3 as int32_t),
                                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                325 as int32_t,
                                b"unresolved lookup base '%s'\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                var_name_0,
                            );
                            ecs_os_api.free_.expect("non-null function pointer")(
                                var_name_0 as *mut ::core::ffi::c_void,
                            );
                            current_block = 4119958649382535538;
                            break;
                        } else {
                            base_entity_id = flecs_query_add_var(
                                query,
                                EcsThisName.as_ptr(),
                                vars,
                                EcsVarEntity,
                            );
                            var_0 = ecs_vec_get(
                                vars,
                                ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
                                i,
                            ) as *mut ecs_query_var_t;
                        }
                    }
                    (*var_0).base_id = base_entity_id;
                    ecs_os_api.free_.expect("non-null function pointer")(
                        var_name_0 as *mut ::core::ffi::c_void,
                    );
                }
                i += 1;
            }
            match current_block {
                4119958649382535538 => {}
                _ => {
                    var_count = ecs_vec_count(vars);
                    if anonymous_table_count != 0 {
                        anonymous_table_count = 0 as ::core::ffi::c_int as int32_t;
                        i = 0 as ::core::ffi::c_int as int32_t;
                        while i < var_count {
                            let mut var_1: *mut ecs_query_var_t = ecs_vec_get(
                                vars,
                                ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
                                i,
                            )
                                as *mut ecs_query_var_t;
                            if (*var_1).kind as ::core::ffi::c_int
                                == EcsVarAny as ::core::ffi::c_int
                            {
                                (*var_1).kind = EcsVarEntity as ::core::ffi::c_int as int8_t;
                                let mut var_id_0: ecs_var_id_t =
                                    flecs_query_add_var(query, (*var_1).name, vars, EcsVarTable);
                                (*(ecs_vec_get(
                                    vars,
                                    ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
                                    i,
                                ) as *mut ecs_query_var_t))
                                    .table_id = var_id_0;
                                anonymous_table_count += 1;
                            }
                            i += 1;
                        }
                        var_count = ecs_vec_count(vars);
                    }
                    i = 0 as ::core::ffi::c_int as int32_t;
                    while i < var_count {
                        let mut var_2: *mut ecs_query_var_t = ecs_vec_get(
                            vars,
                            ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
                            i,
                        )
                            as *mut ecs_query_var_t;
                        if !(*var_2).lookup.is_null() {
                            (*var_2).table_id = (*(ecs_vec_get(
                                vars,
                                ::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t,
                                (*var_2).base_id as int32_t - 1 as int32_t,
                            )
                                as *mut ecs_query_var_t))
                                .table_id;
                        }
                        i += 1;
                    }
                    var_count += 1;
                    query_vars = &raw mut flecs_this_array;
                    if var_count + anonymous_count > 1 as int32_t {
                        query_vars = flecs_balloc(flecs_allocator_get(
                            &raw mut (*stage).allocator,
                            (::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t
                                + ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t)
                                * (var_count as ecs_size_t as ecs_size_t
                                    + anonymous_count as ecs_size_t as ecs_size_t),
                        )) as *mut ecs_query_var_t;
                    }
                    (*query).vars = query_vars;
                    (*query).var_count = var_count;
                    (*query).pub_0.var_count = flecs_ito_(
                        ::core::mem::size_of::<int8_t>() as size_t,
                        flecs_signed_int8_t__ != 0,
                        var_count < 0 as int32_t,
                        var_count as uint64_t,
                        b"illegal conversion from value (var_count) to type int8_t\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ) as int8_t;
                    if !entity_before_table_this {
                        (*query).pub_0.flags = ((*query).pub_0.flags as ::core::ffi::c_uint
                            | (1 as ::core::ffi::c_uint) << 26 as ::core::ffi::c_uint)
                            as ecs_flags32_t;
                    } else {
                        (*query).pub_0.flags = ((*query).pub_0.flags as ::core::ffi::c_uint
                            & !((1 as ::core::ffi::c_uint) << 26 as ::core::ffi::c_uint))
                            as ecs_flags32_t;
                    };
                    (*query).var_size = var_count + anonymous_count;
                    if (*query).var_size > EcsQueryMaxVarCount as int32_t {
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            389 as int32_t,
                            b"query has too many (%d) variables (maximum is %d)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*query).var_size,
                            64 as ::core::ffi::c_int,
                        );
                    } else {
                        var_names = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
                        if query_vars != &raw mut flecs_this_array {
                            (*query_vars.offset(0 as ::core::ffi::c_int as isize)).kind =
                                EcsVarTable as ::core::ffi::c_int as int8_t;
                            let ref mut fresh0 =
                                (*query_vars.offset(0 as ::core::ffi::c_int as isize)).name;
                            *fresh0 = ::core::ptr::null::<::core::ffi::c_char>();
                            let ref mut fresh1 =
                                (*query_vars.offset(0 as ::core::ffi::c_int as isize)).label;
                            *fresh1 = ::core::ptr::null::<::core::ffi::c_char>();
                            (*query_vars.offset(0 as ::core::ffi::c_int as isize)).id =
                                0 as ecs_var_id_t;
                            (*query_vars.offset(0 as ::core::ffi::c_int as isize)).table_id =
                                EcsVarNone;
                            let ref mut fresh2 =
                                (*query_vars.offset(0 as ::core::ffi::c_int as isize)).lookup;
                            *fresh2 = ::core::ptr::null::<::core::ffi::c_char>();
                            var_names = (query_vars as uintptr_t).wrapping_add(
                                (::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t
                                    * (var_count as ecs_size_t as ecs_size_t
                                        + anonymous_count as ecs_size_t as ecs_size_t))
                                    as uintptr_t,
                            ) as *mut ::core::ffi::c_void
                                as *mut *mut ::core::ffi::c_char;
                            let ref mut fresh3 =
                                *var_names.offset(0 as ::core::ffi::c_int as isize);
                            *fresh3 = (*query_vars.offset(0 as ::core::ffi::c_int as isize)).name
                                as uintptr_t
                                as *mut ::core::ffi::c_char;
                        } else {
                            var_names = &raw mut flecs_this_name_array;
                        }
                        (*query).pub_0.vars = var_names;
                        query_vars = query_vars.offset(1);
                        var_names = var_names.offset(1);
                        var_count -= 1;
                        if var_count != 0 {
                            let mut user_vars: *mut ecs_query_var_t =
                                ecs_vec_first(vars) as *mut ecs_query_var_t;
                            memcpy(
                                query_vars as *mut ::core::ffi::c_void,
                                user_vars as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<ecs_query_var_t>() as ecs_size_t as size_t)
                                    .wrapping_mul(var_count as size_t),
                            );
                            i = 0 as ::core::ffi::c_int as int32_t;
                            while i < var_count {
                                if !(var_names.offset(i as isize) as *mut *mut ::core::ffi::c_char
                                    != (&raw mut flecs_this_name_array).offset(i as isize)
                                        as *mut *mut ::core::ffi::c_char)
                                {
                                    ecs_assert_log_(
                                        7 as int32_t,
                                        b"&var_names[i] != &(&flecs_this_name_array)[i]\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        420 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label_0: {
                                    if var_names.offset(i as isize) as *mut *mut ::core::ffi::c_char
                                        != (&raw mut flecs_this_name_array).offset(i as isize)
                                            as *mut *mut ::core::ffi::c_char
                                    {
                                    } else {
                                        __assert_fail(
                                            b"&var_names[i] != &(&flecs_this_name_array)[i]\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            420 as ::core::ffi::c_uint,
                                            b"int flecs_query_discover_vars(ecs_stage_t *, ecs_query_impl_t *)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                let ref mut fresh4 = *var_names.offset(i as isize);
                                *fresh4 = (*query_vars.offset(i as isize)).name as uintptr_t
                                    as *mut ::core::ffi::c_char;
                                i += 1;
                            }
                        }
                        (*query).pub_0.var_count = flecs_ito_(
                            ::core::mem::size_of::<int8_t>() as size_t,
                            flecs_signed_int8_t__ != 0,
                            (*query).pub_0.var_count as int32_t - anonymous_table_count
                                < 0 as int32_t,
                            ((*query).pub_0.var_count as int32_t - anonymous_table_count)
                                as uint64_t,
                            b"illegal conversion from value (query->pub.var_count - anonymous_table_count) to type int8_t\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        ) as int8_t;
                        i = 1 as ::core::ffi::c_int as int32_t;
                        while i < (*query).pub_0.var_count as int32_t {
                            if !((*(*query).vars.offset(i as isize)).kind as ::core::ffi::c_int
                                == EcsVarEntity as ::core::ffi::c_int)
                            {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"query->vars[i].kind == EcsVarEntity\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    433 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_1: {
                                if (*(*query).vars.offset(i as isize)).kind as ::core::ffi::c_int
                                    == EcsVarEntity as ::core::ffi::c_int
                                {
                                } else {
                                    __assert_fail(
                                        b"query->vars[i].kind == EcsVarEntity\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        433 as ::core::ffi::c_uint,
                                        b"int flecs_query_discover_vars(ecs_stage_t *, ecs_query_impl_t *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            i += 1;
                        }
                        return 0 as ::core::ffi::c_int;
                    }
                }
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_query_var_is_unknown(
    mut query: *mut ecs_query_impl_t,
    mut var_id: ecs_var_id_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> bool {
    let mut vars: *mut ecs_query_var_t = (*query).vars;
    if (*ctx).written as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << var_id as ::core::ffi::c_int
        != 0
    {
        return false_0 != 0;
    } else {
        let mut table_var: ecs_var_id_t = (*vars.offset(var_id as isize)).table_id;
        if table_var as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int {
            return flecs_query_var_is_unknown(query, table_var, ctx);
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_term_is_unknown(
    mut query: *mut ecs_query_impl_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> bool {
    let mut dummy: ecs_query_op_t = ecs_query_op_t {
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
        ::core::ptr::null_mut::<ecs_world_t>(),
        query,
        &raw mut dummy,
        &raw mut (*term).first,
        &raw mut dummy.first,
        EcsQueryFirst as ecs_flags8_t,
        EcsVarEntity,
        ctx,
        false_0 != 0,
    );
    flecs_query_compile_term_ref(
        ::core::ptr::null_mut::<ecs_world_t>(),
        query,
        &raw mut dummy,
        &raw mut (*term).second,
        &raw mut dummy.second,
        EcsQuerySecond as ecs_flags8_t,
        EcsVarEntity,
        ctx,
        false_0 != 0,
    );
    flecs_query_compile_term_ref(
        ::core::ptr::null_mut::<ecs_world_t>(),
        query,
        &raw mut dummy,
        &raw mut (*term).src,
        &raw mut dummy.src,
        EcsQuerySrc as ecs_flags8_t,
        EcsVarAny,
        ctx,
        false_0 != 0,
    );
    let mut has_vars: bool = dummy.flags as ::core::ffi::c_int
        & (EcsQueryIsVar << EcsQueryFirst
            | EcsQueryIsVar << EcsQuerySecond
            | EcsQueryIsVar << EcsQuerySrc)
        != 0;
    if !has_vars {
        return false_0 != 0;
    }
    if dummy.flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQueryFirst != 0 {
        if !flecs_query_var_is_unknown(query, dummy.first.var, ctx) {
            return false_0 != 0;
        }
    }
    if dummy.flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySecond != 0 {
        if !flecs_query_var_is_unknown(query, dummy.second.var, ctx) {
            return false_0 != 0;
        }
    }
    if dummy.flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0 {
        if !flecs_query_var_is_unknown(query, dummy.src.var, ctx) {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_term_next_known(
    mut query: *mut ecs_query_impl_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
    mut offset: int32_t,
    mut compiled: ecs_flags64_t,
) -> int32_t {
    let mut q: *mut ecs_query_t = &raw mut (*query).pub_0;
    let mut terms: *mut ecs_term_t = (*q).terms;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*q).term_count as int32_t;
    i = offset;
    while i < count {
        let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        if !(compiled as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i != 0) {
            if !((*term).oper as ::core::ffi::c_int != EcsAnd as ::core::ffi::c_int
                || flecs_term_is_or(q, term) as ::core::ffi::c_int != 0)
            {
                if !((*term).flags_ as ::core::ffi::c_uint & EcsTermIsScope != 0) {
                    if !flecs_query_term_is_unknown(query, term, ctx) {
                        return i;
                    }
                }
            }
        }
        i += 1;
    }
    return -(1 as int32_t);
}
unsafe extern "C" fn flecs_query_insert_trivial_search(
    mut query: *mut ecs_query_impl_t,
    mut compiled: *mut ecs_flags64_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) {
    let mut q: *mut ecs_query_t = &raw mut (*query).pub_0;
    let mut terms: *mut ecs_term_t = (*q).terms;
    let mut i: int32_t = 0;
    let mut term_count: int32_t = (*q).term_count as int32_t;
    let mut trivial_set: ecs_flags64_t = 0 as ecs_flags64_t;
    if (*query).pub_0.flags
        & (EcsQueryMatchPrefab as ecs_flags32_t | EcsQueryMatchDisabled as ecs_flags32_t)
        != 0
    {
        return;
    }
    let mut trivial_terms: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < term_count {
        if !(*compiled as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i != 0) {
            let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
            if !((*term).flags_ as ::core::ffi::c_uint & EcsTermIsTrivial == 0) {
                if !((*term).src.id as ::core::ffi::c_ulonglong & EcsTraverseFlags != EcsSelf) {
                    if !ecs_id_is_wildcard((*term).id) {
                        trivial_set = (trivial_set as ::core::ffi::c_ulonglong
                            | (1 as ::core::ffi::c_ulonglong) << i)
                            as ecs_flags64_t;
                        trivial_terms += 1;
                    }
                }
            }
        }
        i += 1;
    }
    let mut first_uncompiled_dont_fragment: bool = false_0 != 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < term_count {
        if *compiled as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i != 0 {
            i += 1;
        } else {
            let mut term_0: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
            first_uncompiled_dont_fragment = (*term_0).flags_ as ::core::ffi::c_uint
                & EcsTermDontFragment
                != 0
                && trivial_set as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i
                    == 0
                && (*term_0).oper as ::core::ffi::c_int == EcsAnd as ::core::ffi::c_int
                && !flecs_term_is_or(q, term_0)
                && ecs_term_match_this(term_0) as ::core::ffi::c_int != 0
                && (*term_0).src.id as ::core::ffi::c_ulonglong & EcsTraverseFlags == EcsSelf
                && (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsScope == 0
                && !ecs_id_is_wildcard((*term_0).id);
            break;
        }
    }
    if trivial_terms >= 2 as int32_t
        || trivial_terms != 0 && first_uncompiled_dont_fragment as ::core::ffi::c_int != 0
    {
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < (*q).term_count as int32_t {
            if trivial_set as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i != 0 {
                *compiled = (*compiled as ::core::ffi::c_ulonglong
                    | (1 as ::core::ffi::c_ulonglong) << i)
                    as ecs_flags64_t;
            }
            i += 1;
        }
        let mut trivial: ecs_query_op_t = ecs_query_op_t {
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
        trivial.kind = EcsQueryTriv as ::core::ffi::c_int as uint8_t;
        trivial.src.entity = trivial_set as ecs_entity_t;
        flecs_query_op_insert(&raw mut trivial, ctx);
        (*ctx).written = ((*ctx).written as ::core::ffi::c_ulonglong
            | (1 as ::core::ffi::c_ulonglong) << 0 as ::core::ffi::c_int)
            as ecs_write_flags_t;
    }
}
unsafe extern "C" fn flecs_query_insert_cache_search(
    mut query: *mut ecs_query_impl_t,
    mut compiled: *mut ecs_flags64_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) {
    if (*query).cache.is_null() {
        return;
    }
    let mut q: *mut ecs_query_t = &raw mut (*query).pub_0;
    let mut childof_term: int32_t = -(1 as int32_t);
    let mut has_childof_trav: bool = false_0 != 0;
    if (*q).cache_kind as ::core::ffi::c_uint
        == EcsQueryCacheAll as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *compiled = 0xffffffffffffffff as ::core::ffi::c_ulong as ecs_flags64_t;
    } else if (*q).cache_kind as ::core::ffi::c_uint
        == EcsQueryCacheAuto as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut terms: *mut ecs_term_t = (*q).terms;
        let mut i: int32_t = 0;
        let mut count: int32_t = (*q).term_count as int32_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            if !(*compiled as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i != 0)
            {
                let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
                if !((*term).flags_ as ::core::ffi::c_uint & EcsTermIsCacheable == 0) {
                    if (*term).flags_ as ::core::ffi::c_uint & EcsTermNonFragmentingChildOf != 0 {
                        if (*term).trav == 0 {
                            childof_term = i;
                        }
                    }
                    if (*term).trav == EcsChildOf {
                        has_childof_trav = true_0 != 0;
                    }
                    *compiled = (*compiled as ::core::ffi::c_ulonglong
                        | (1 as ::core::ffi::c_ulonglong) << i)
                        as ecs_flags64_t;
                }
            }
            i += 1;
        }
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
    if (*q).flags & EcsQueryIsCacheable as ecs_flags32_t != 0 {
        op.kind = EcsQueryIsCache as ::core::ffi::c_int as uint8_t;
    } else {
        op.kind = EcsQueryCache as ::core::ffi::c_int as uint8_t;
    }
    flecs_query_write(0 as ecs_var_id_t, &raw mut op.written);
    flecs_query_write_ctx(0 as ecs_var_id_t, ctx, false_0 != 0);
    flecs_query_op_insert(&raw mut op, ctx);
    if childof_term != -(1 as int32_t) {
        flecs_query_compile_term(
            (*q).stage,
            query,
            (*q).terms.offset(childof_term as isize) as *mut ecs_term_t,
            ctx,
        );
    }
    if has_childof_trav {
        let mut terms_0: *mut ecs_term_t = (*q).terms;
        let mut i_0: int32_t = 0;
        let mut count_0: int32_t = (*q).term_count as int32_t;
        i_0 = 0 as ::core::ffi::c_int as int32_t;
        while i_0 < count_0 {
            let mut term_0: *mut ecs_term_t = terms_0.offset(i_0 as isize) as *mut ecs_term_t;
            if !(*compiled as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i_0
                == 0)
            {
                if !((*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsCacheable == 0) {
                    let mut is_or: bool =
                        (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsOr != 0;
                    let mut filter: bool = (*term_0).trav == EcsChildOf
                        && (is_or as ::core::ffi::c_int != 0
                            || (*term_0).oper as ::core::ffi::c_int
                                == EcsAnd as ::core::ffi::c_int
                            || (*term_0).oper as ::core::ffi::c_int
                                == EcsOptional as ::core::ffi::c_int
                            || (*term_0).oper as ::core::ffi::c_int
                                == EcsNot as ::core::ffi::c_int);
                    if is_or as ::core::ffi::c_int != 0 && !filter {
                        let mut j: int32_t = i_0;
                        while j > 0 as int32_t
                            && (*terms_0.offset((j - 1 as int32_t) as isize)).oper
                                as ::core::ffi::c_int
                                == EcsOr as ::core::ffi::c_int
                        {
                            filter = filter as ::core::ffi::c_int
                                | ((*terms_0.offset((j - 1 as int32_t) as isize)).trav
                                    == EcsChildOf)
                                    as ::core::ffi::c_int
                                != 0;
                            j -= 1;
                        }
                        let mut j_0: int32_t = i_0;
                        while j_0 < count_0 - 1 as int32_t
                            && (*terms_0.offset(j_0 as isize)).oper as ::core::ffi::c_int
                                == EcsOr as ::core::ffi::c_int
                        {
                            filter = filter as ::core::ffi::c_int
                                | ((*terms_0.offset((j_0 + 1 as int32_t) as isize)).trav
                                    == EcsChildOf)
                                    as ::core::ffi::c_int
                                != 0;
                            j_0 += 1;
                        }
                    }
                    if filter {
                        let mut oper: ecs_oper_kind_t = (*term_0).oper as ecs_oper_kind_t;
                        if !is_or {
                            (*term_0).oper = EcsAnd as ::core::ffi::c_int as int16_t;
                        }
                        flecs_query_compile_term((*q).stage, query, term_0, ctx);
                        (*term_0).oper = oper as int16_t;
                    }
                }
            }
            i_0 += 1;
        }
    }
}
unsafe extern "C" fn flecs_term_ref_match_multiple(mut ref_0: *mut ecs_term_ref_t) -> bool {
    return (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            != EcsAny as ::core::ffi::c_ulonglong;
}
unsafe extern "C" fn flecs_term_match_multiple(mut term: *mut ecs_term_t) -> bool {
    return flecs_term_ref_match_multiple(&raw mut (*term).first) as ::core::ffi::c_int != 0
        || flecs_term_ref_match_multiple(&raw mut (*term).second) as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn flecs_query_insert_toggle(
    mut impl_0: *mut ecs_query_impl_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> ::core::ffi::c_int {
    let mut q: *mut ecs_query_t = &raw mut (*impl_0).pub_0;
    let mut i: int32_t = 0;
    let mut j: int32_t = 0;
    let mut term_count: int32_t = (*q).term_count as int32_t;
    let mut terms: *mut ecs_term_t = (*q).terms;
    let mut fields_done: ecs_flags64_t = 0 as ecs_flags64_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < term_count {
        if !(fields_done as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i != 0) {
            let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
            if (*term).flags_ as ::core::ffi::c_uint & EcsTermIsToggle != 0 {
                let mut cur: ecs_query_op_t = ecs_query_op_t {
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
                    ::core::ptr::null_mut::<ecs_world_t>(),
                    impl_0,
                    &raw mut cur,
                    &raw mut (*term).src,
                    &raw mut cur.src,
                    EcsQuerySrc as ecs_flags8_t,
                    EcsVarAny,
                    ctx,
                    false_0 != 0,
                );
                let mut and_toggles: ecs_flags64_t = 0 as ecs_flags64_t;
                let mut not_toggles: ecs_flags64_t = 0 as ecs_flags64_t;
                let mut optional_toggles: ecs_flags64_t = 0 as ecs_flags64_t;
                j = i;
                while j < term_count {
                    if !(fields_done as ::core::ffi::c_ulonglong
                        & (1 as ::core::ffi::c_ulonglong) << j
                        != 0)
                    {
                        term = terms.offset(j as isize) as *mut ecs_term_t;
                        let mut next: ecs_query_op_t = ecs_query_op_t {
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
                            ::core::ptr::null_mut::<ecs_world_t>(),
                            impl_0,
                            &raw mut next,
                            &raw mut (*term).src,
                            &raw mut next.src,
                            EcsQuerySrc as ecs_flags8_t,
                            EcsVarAny,
                            ctx,
                            false_0 != 0,
                        );
                        if !(next.src.entity != cur.src.entity
                            || next.flags as ::core::ffi::c_int != cur.flags as ::core::ffi::c_int)
                        {
                            if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int {
                                not_toggles = (not_toggles as ::core::ffi::c_ulonglong
                                    | (1 as ::core::ffi::c_ulonglong)
                                        << (*term).field_index as ::core::ffi::c_int)
                                    as ecs_flags64_t;
                            } else if (*term).oper as ::core::ffi::c_int
                                == EcsOptional as ::core::ffi::c_int
                            {
                                optional_toggles = (optional_toggles as ::core::ffi::c_ulonglong
                                    | (1 as ::core::ffi::c_ulonglong)
                                        << (*term).field_index as ::core::ffi::c_int)
                                    as ecs_flags64_t;
                            } else {
                                and_toggles = (and_toggles as ::core::ffi::c_ulonglong
                                    | (1 as ::core::ffi::c_ulonglong)
                                        << (*term).field_index as ::core::ffi::c_int)
                                    as ecs_flags64_t;
                            }
                            fields_done = (fields_done as ::core::ffi::c_ulonglong
                                | (1 as ::core::ffi::c_ulonglong) << j)
                                as ecs_flags64_t;
                        }
                    }
                    j += 1;
                }
                if and_toggles != 0 || not_toggles != 0 {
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
                    op.kind = EcsQueryToggle as ::core::ffi::c_int as uint8_t;
                    op.src = cur.src;
                    op.flags = cur.flags;
                    if op.flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0 {
                        flecs_query_write(op.src.var, &raw mut op.written);
                    }
                    op.first.entity = and_toggles as ecs_entity_t;
                    op.second.entity = not_toggles as ecs_entity_t;
                    flecs_query_op_insert(&raw mut op, ctx);
                }
                if optional_toggles != 0 {
                    let mut optional_done: ecs_flags64_t = 0 as ecs_flags64_t;
                    j = i;
                    while j < term_count {
                        let mut field_bit: uint64_t = ((1 as ::core::ffi::c_ulonglong)
                            << (*terms.offset(j as isize)).field_index as ::core::ffi::c_int)
                            as uint64_t;
                        if !(optional_toggles & field_bit as ecs_flags64_t as ecs_flags64_t == 0
                            || optional_done & field_bit as ecs_flags64_t as ecs_flags64_t != 0)
                        {
                            optional_done |= field_bit;
                            let mut op_0: ecs_query_op_t = ecs_query_op_t {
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
                            op_0.kind = EcsQueryToggleOption as ::core::ffi::c_int as uint8_t;
                            op_0.src = cur.src;
                            op_0.first.entity = field_bit as ecs_entity_t;
                            op_0.flags = cur.flags;
                            flecs_query_op_insert(&raw mut op_0, ctx);
                        }
                        j += 1;
                    }
                }
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_insert_fixed_src_terms(
    mut world: *mut ecs_world_t,
    mut impl_0: *mut ecs_query_impl_t,
    mut compiled: *mut ecs_flags64_t,
    mut ctx: *mut ecs_query_compile_ctx_t,
) -> ::core::ffi::c_int {
    let mut q: *mut ecs_query_t = &raw mut (*impl_0).pub_0;
    let mut i: int32_t = 0;
    let mut term_count: int32_t = (*q).term_count as int32_t;
    let mut terms: *mut ecs_term_t = (*q).terms;
    let mut current_block_6: u64;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < term_count {
        let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int {
            if flecs_term_match_multiple(term) {
                current_block_6 = 6239978542346980191;
            } else {
                current_block_6 = 11875828834189669668;
            }
        } else {
            current_block_6 = 11875828834189669668;
        }
        match current_block_6 {
            11875828834189669668 => {
                if !((*term).flags_ as ::core::ffi::c_uint & EcsTermIsScope != 0) {
                    if (*term).src.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
                        && (*term).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags != 0
                    {
                        if flecs_query_compile_term(world, impl_0, term, ctx) != 0 {
                            return -(1 as ::core::ffi::c_int);
                        }
                        *compiled = (*compiled as ::core::ffi::c_ulonglong
                            | (1 as ::core::ffi::c_ulonglong) << i)
                            as ecs_flags64_t;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_find_tree_cache_op(mut query: *mut ecs_query_impl_t) -> int16_t {
    if (*query).cache.is_null()
        || (*query).pub_0.cache_kind as ::core::ffi::c_uint
            != EcsQueryCacheAuto as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return -(1 as ::core::ffi::c_int) as int16_t;
    }
    let mut i: int32_t = 0;
    let mut cache_op: int32_t = -(1 as int32_t);
    let mut count: int32_t = (*query).op_count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut kind: ecs_query_op_kind_t =
            (*(*query).ops.offset(i as isize)).kind as ecs_query_op_kind_t;
        if kind as ::core::ffi::c_uint == EcsQueryCache as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if cache_op != -(1 as int32_t) {
                return -(1 as ::core::ffi::c_int) as int16_t;
            }
            cache_op = i;
        } else if kind as ::core::ffi::c_uint
            == EcsQuerySetIds as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if cache_op != -(1 as int32_t) {
                return -(1 as ::core::ffi::c_int) as int16_t;
            }
        } else if kind as ::core::ffi::c_uint
            == EcsQueryTreeUpPost as ::core::ffi::c_int as ::core::ffi::c_uint
            || kind as ::core::ffi::c_uint
                == EcsQueryTreeSelfUpPost as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if cache_op == -(1 as int32_t) {
                return -(1 as ::core::ffi::c_int) as int16_t;
            }
        } else if kind as ::core::ffi::c_uint
            == EcsQueryYield as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if i != count - 1 as int32_t {
                return -(1 as ::core::ffi::c_int) as int16_t;
            }
        } else {
            return -(1 as ::core::ffi::c_int) as int16_t;
        }
        i += 1;
    }
    if cache_op == -(1 as int32_t) || cache_op == count - 2 as int32_t {
        return -(1 as ::core::ffi::c_int) as int16_t;
    }
    let mut cache: *mut ecs_query_cache_t = (*query).cache as *mut ecs_query_cache_t;
    let mut f: int32_t = 0;
    let mut field_count: int32_t = (*(*cache).query).field_count as int32_t;
    if !(field_count == (*query).pub_0.field_count as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"field_count == query->pub.field_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                as *const ::core::ffi::c_char,
            950 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if field_count == (*query).pub_0.field_count as int32_t {
        } else {
            __assert_fail(
                b"field_count == query->pub.field_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                950 as ::core::ffi::c_uint,
                b"int16_t flecs_query_find_tree_cache_op(ecs_query_impl_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    f = 0 as ::core::ffi::c_int as int32_t;
    while f < field_count {
        if !(*(*cache).field_map.offset(f as isize) as int32_t == f) {
            ecs_assert_log_(
                7 as int32_t,
                b"cache->field_map[f] == f\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                952 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if *(*cache).field_map.offset(f as isize) as int32_t == f {
            } else {
                __assert_fail(
                    b"cache->field_map[f] == f\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    952 as ::core::ffi::c_uint,
                    b"int16_t flecs_query_find_tree_cache_op(ecs_query_impl_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        f += 1;
    }
    return flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        cache_op < 0 as int32_t,
        cache_op as uint64_t,
        b"illegal conversion from value (cache_op) to type int16_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int16_t;
}
unsafe extern "C" fn flecs_query_op_has_ctx(mut kind: ecs_query_op_kind_t) -> bool {
    match kind as ::core::ffi::c_uint {
        5 | 6 | 15 | 20 | 55 | 56 | 58 | 59 | 60 | 61 | 62 | 26 | 27 | 29 | 63 | 64 => {
            return false_0 != 0;
        }
        _ => return true_0 != 0,
    };
}
unsafe extern "C" fn flecs_query_op_has_ctx_fini(mut kind: ecs_query_op_kind_t) -> bool {
    match kind as ::core::ffi::c_uint {
        11 | 7 | 8 | 47 | 48 | 49 | 50 | 51 | 52 | 40 | 39 => return true_0 != 0,
        _ => return false_0 != 0,
    };
}
unsafe extern "C" fn flecs_query_compute_op_ctx_ranges(mut query: *mut ecs_query_impl_t) {
    let mut i: int32_t = 0;
    let mut count: int32_t = (*query).op_count;
    let mut zero_first: int32_t = -(1 as int32_t);
    let mut zero_last: int32_t = -(1 as int32_t);
    let mut fini_first: int32_t = -(1 as int32_t);
    let mut fini_last: int32_t = -(1 as int32_t);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut kind: ecs_query_op_kind_t =
            (*(*query).ops.offset(i as isize)).kind as ecs_query_op_kind_t;
        if flecs_query_op_has_ctx(kind) {
            if zero_first == -(1 as int32_t) {
                zero_first = i;
            }
            zero_last = i;
        }
        if flecs_query_op_has_ctx_fini(kind) {
            if fini_first == -(1 as int32_t) {
                fini_first = i;
            }
            fini_last = i;
        }
        i += 1;
    }
    if zero_first == -(1 as int32_t) {
        (*query).op_ctx_zero_first = 0 as int16_t;
        (*query).op_ctx_zero_count = 0 as int16_t;
    } else {
        (*query).op_ctx_zero_first = flecs_ito_(
            ::core::mem::size_of::<int16_t>() as size_t,
            flecs_signed_int16_t__ != 0,
            zero_first < 0 as int32_t,
            zero_first as uint64_t,
            b"illegal conversion from value (zero_first) to type int16_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int16_t;
        (*query).op_ctx_zero_count = flecs_ito_(
            ::core::mem::size_of::<int16_t>() as size_t,
            flecs_signed_int16_t__ != 0,
            (zero_last - zero_first + 1 as int32_t) < 0 as int32_t,
            (zero_last - zero_first + 1 as int32_t) as uint64_t,
            b"illegal conversion from value (zero_last - zero_first + 1) to type int16_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int16_t;
    }
    if fini_first == -(1 as int32_t) {
        (*query).op_ctx_fini_first = 0 as int16_t;
        (*query).op_ctx_fini_count = 0 as int16_t;
    } else {
        (*query).op_ctx_fini_first = flecs_ito_(
            ::core::mem::size_of::<int16_t>() as size_t,
            flecs_signed_int16_t__ != 0,
            fini_first < 0 as int32_t,
            fini_first as uint64_t,
            b"illegal conversion from value (fini_first) to type int16_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int16_t;
        (*query).op_ctx_fini_count = flecs_ito_(
            ::core::mem::size_of::<int16_t>() as size_t,
            flecs_signed_int16_t__ != 0,
            (fini_last - fini_first + 1 as int32_t) < 0 as int32_t,
            (fini_last - fini_first + 1 as int32_t) as uint64_t,
            b"illegal conversion from value (fini_last - fini_first + 1) to type int16_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int16_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_compile(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut query: *mut ecs_query_impl_t,
) -> ::core::ffi::c_int {
    (*query).tree_cache_op = -(1 as ::core::ffi::c_int) as int16_t;
    (*query).op_ctx_zero_first = 0 as int16_t;
    (*query).op_ctx_zero_count = 1 as int16_t;
    (*query).op_ctx_fini_first = 0 as int16_t;
    (*query).op_ctx_fini_count = 0 as int16_t;
    if !flecs_query_needs_plan(query) {
        flecs_query_compile_trivial(query);
        return 0 as ::core::ffi::c_int;
    }
    let mut q: *mut ecs_query_t = &raw mut (*query).pub_0;
    let mut terms: *mut ecs_term_t = (*q).terms;
    let mut ctx: ecs_query_compile_ctx_t = ecs_query_compile_ctx_t {
        ops: ::core::ptr::null_mut::<ecs_vec_t>(),
        written: 0,
        cond_written: 0,
        ctrlflow: [ecs_query_compile_ctrlflow_t {
            lbl_query: 0,
            lbl_begin: 0,
            lbl_cond_eval: 0,
            written_or: 0,
            cond_written_or: 0,
            src_or: ::core::mem::transmute::<_, ecs_query_ref_t>(
                [0u8; ::core::mem::size_of::<ecs_query_ref_t>()],
            ),
            src_written_or: false,
            in_or: false,
        }; 8],
        cur: ::core::ptr::null_mut::<ecs_query_compile_ctrlflow_t>(),
        scope: 0,
        scope_is_not: 0,
        oper: EcsAnd,
        skipped: 0,
    };
    ecs_vec_reset(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*stage).operations,
        ::core::mem::size_of::<ecs_query_op_t>() as ecs_size_t,
    );
    ctx.ops = &raw mut (*stage).operations;
    ctx.cur = &raw mut ctx.ctrlflow as *mut ecs_query_compile_ctrlflow_t;
    (*ctx.cur).lbl_begin = -(1 as ::core::ffi::c_int) as ecs_query_lbl_t;
    ecs_vec_clear(ctx.ops);
    if flecs_query_discover_vars(stage, query) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut i: int32_t = 0;
    let mut term_count: int32_t = (*q).term_count as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < term_count {
        let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        if (*term).src.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
            let mut set_fixed: ecs_query_op_t = ecs_query_op_t {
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
            set_fixed.kind = EcsQuerySetFixed as ::core::ffi::c_int as uint8_t;
            flecs_query_op_insert(&raw mut set_fixed, &raw mut ctx);
            break;
        } else {
            i += 1;
        }
    }
    if (*q).cache_kind as ::core::ffi::c_uint
        != EcsQueryCacheAll as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < term_count {
            let mut term_0: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
            if flecs_term_is_fixed_id(q, term_0) as ::core::ffi::c_int != 0
                || (*term_0).src.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
                    && (*term_0).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags == 0
            {
                let mut set_ids: ecs_query_op_t = ecs_query_op_t {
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
                set_ids.kind = EcsQuerySetIds as ::core::ffi::c_int as uint8_t;
                flecs_query_op_insert(&raw mut set_ids, &raw mut ctx);
                break;
            } else {
                i += 1;
            }
        }
    }
    let mut compiled: ecs_flags64_t = 0 as ecs_flags64_t;
    flecs_query_insert_fixed_src_terms(world, query, &raw mut compiled, &raw mut ctx);
    flecs_query_insert_cache_search(query, &raw mut compiled, &raw mut ctx);
    flecs_query_insert_trivial_search(query, &raw mut compiled, &raw mut ctx);
    let mut start_term: int32_t = 0 as int32_t;
    while start_term < term_count {
        if (*terms.offset(start_term as isize)).oper as ::core::ffi::c_int
            != EcsOptional as ::core::ffi::c_int
        {
            break;
        }
        start_term += 1;
    }
    loop {
        i = start_term;
        while i < term_count {
            let mut term_1: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
            let mut compile: int32_t = i;
            if !(compiled as ::core::ffi::c_ulonglong & (1 as ::core::ffi::c_ulonglong) << i != 0) {
                if (*term_1).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int
                    && start_term != 0
                {
                    break;
                }
                let mut can_reorder: bool = true_0 != 0;
                if (*term_1).oper as ::core::ffi::c_int != EcsAnd as ::core::ffi::c_int
                    || flecs_term_is_or(q, term_1) as ::core::ffi::c_int != 0
                {
                    can_reorder = false_0 != 0;
                }
                if can_reorder as ::core::ffi::c_int != 0
                    && ctx.written != 0
                    && flecs_query_term_is_unknown(query, term_1, &raw mut ctx)
                        as ::core::ffi::c_int
                        != 0
                {
                    let mut term_index: int32_t = flecs_query_term_next_known(
                        query,
                        &raw mut ctx,
                        i + 1 as int32_t,
                        compiled,
                    );
                    if term_index != -(1 as int32_t) {
                        term_1 = (*q).terms.offset(term_index as isize) as *mut ecs_term_t;
                        compile = term_index;
                        i -= 1;
                    }
                }
                if flecs_query_compile_term(world, query, term_1, &raw mut ctx) != 0 {
                    return -(1 as ::core::ffi::c_int);
                }
                compiled = (compiled as ::core::ffi::c_ulonglong
                    | (1 as ::core::ffi::c_ulonglong) << compile)
                    as ecs_flags64_t;
            }
            i += 1;
        }
        if !(start_term != 0) {
            break;
        }
        start_term = 0 as ::core::ffi::c_int as int32_t;
    }
    if term_count == 1 as int32_t && ecs_vec_count(ctx.ops) != 0 {
        let mut op: *mut ecs_query_op_t = ecs_vec_last(
            ctx.ops,
            ::core::mem::size_of::<ecs_query_op_t>() as ecs_size_t,
        ) as *mut ecs_query_op_t;
        if op.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"op != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1201 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !op.is_null() {
            } else {
                __assert_fail(
                    b"op != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1201 as ::core::ffi::c_uint,
                    b"int flecs_query_compile(ecs_world_t *, ecs_stage_t *, ecs_query_impl_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*op).flags as ::core::ffi::c_int & EcsQueryIsVar << EcsQuerySrc != 0
            && (*op).src.var as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
            if (*op).kind as ::core::ffi::c_int == EcsQueryTree as ::core::ffi::c_int {
                (*op).kind = EcsQueryChildren as ::core::ffi::c_int as uint8_t;
            } else if (*op).kind as ::core::ffi::c_int == EcsQueryTreeWildcard as ::core::ffi::c_int
            {
                (*op).kind = EcsQueryChildrenWc as ::core::ffi::c_int as uint8_t;
            }
        }
    }
    let mut this_id: ecs_var_id_t = flecs_query_find_var_id(
        query,
        b"this\0" as *const u8 as *const ::core::ffi::c_char,
        EcsVarEntity,
    );
    if this_id as ::core::ffi::c_int != EcsVarNone as ::core::ffi::c_int {
        if ctx.written as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << this_id as ::core::ffi::c_int
            != 0
        {
            let mut set_this: ecs_query_op_t = ecs_query_op_t {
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
            set_this.kind = EcsQuerySetThis as ::core::ffi::c_int as uint8_t;
            set_this.flags = (set_this.flags as ::core::ffi::c_int | EcsQueryIsVar << EcsQueryFirst)
                as ecs_flags8_t;
            set_this.first.var = this_id;
            flecs_query_op_insert(&raw mut set_this, &raw mut ctx);
        }
    }
    if !(*query).vars.is_null() {
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < (*query).var_count {
            let mut var: *mut ecs_query_var_t =
                (*query).vars.offset(i as isize) as *mut ecs_query_var_t;
            if (*var).id as ::core::ffi::c_int != 0
                && (*var).kind as ::core::ffi::c_int == EcsVarTable as ::core::ffi::c_int
                && !(*var).name.is_null()
            {
                let mut var_id: ecs_var_id_t =
                    flecs_query_find_var_id(query, (*var).name, EcsVarEntity);
                if !flecs_query_is_written(var_id, ctx.written as uint64_t as uint64_t) {
                    if !flecs_query_var_is_anonymous(query, var_id) {
                        flecs_query_insert_each((*var).id, var_id, &raw mut ctx, false_0 != 0);
                    }
                }
            }
            i += 1;
        }
    }
    if !(*query).src_vars.is_null() {
        if (*query).vars.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"query->vars != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1245 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !(*query).vars.is_null() {
            } else {
                __assert_fail(
                    b"query->vars != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1245 as ::core::ffi::c_uint,
                    b"int flecs_query_compile(ecs_world_t *, ecs_stage_t *, ecs_query_impl_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut only_anonymous: bool = true_0 != 0;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < (*q).field_count as int32_t {
            let mut var_id_0: ecs_var_id_t = *(*query).src_vars.offset(i as isize);
            if !(var_id_0 == 0) {
                if !flecs_query_var_is_anonymous(query, var_id_0) {
                    only_anonymous = false_0 != 0;
                    break;
                } else {
                    let mut t: int32_t = 0 as int32_t;
                    while t < (*q).term_count as int32_t {
                        let mut term_2: *mut ecs_term_t =
                            (*q).terms.offset(t as isize) as *mut ecs_term_t;
                        if (*term_2).field_index as int32_t == i {
                            (*term_2).inout = EcsInOutNone as ::core::ffi::c_int as int16_t;
                        }
                        t += 1;
                    }
                }
            }
            i += 1;
        }
        if !only_anonymous {
            let mut set_vars: ecs_query_op_t = ecs_query_op_t {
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
            set_vars.kind = EcsQuerySetVars as ::core::ffi::c_int as uint8_t;
            flecs_query_op_insert(&raw mut set_vars, &raw mut ctx);
        }
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < (*q).field_count as int32_t {
            let mut var_id_1: ecs_var_id_t = *(*query).src_vars.offset(i as isize);
            if !(var_id_1 == 0) {
                if (*(*query).vars.offset(var_id_1 as isize)).kind as ::core::ffi::c_int
                    == EcsVarTable as ::core::ffi::c_int
                {
                    var_id_1 = flecs_query_find_var_id(
                        query,
                        (*(*query).vars.offset(var_id_1 as isize)).name,
                        EcsVarEntity,
                    );
                    if !(var_id_1 as ::core::ffi::c_int
                        != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int)
                    {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"var_id != EcsVarNone\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            1291 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_1: {
                        if var_id_1 as ::core::ffi::c_int
                            != -(1 as ::core::ffi::c_int) as ecs_var_id_t as ::core::ffi::c_int
                        {
                        } else {
                            __assert_fail(
                                b"var_id != ((ecs_var_id_t)-1)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                1291 as ::core::ffi::c_uint,
                                b"int flecs_query_compile(ecs_world_t *, ecs_stage_t *, ecs_query_impl_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                }
                *(*query).src_vars.offset(i as isize) = var_id_1;
            }
            i += 1;
        }
    }
    if !(term_count - ctx.skipped >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"(term_count - ctx.skipped) >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1298 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if term_count - ctx.skipped >= 0 as int32_t {
        } else {
            __assert_fail(
                b"(term_count - ctx.skipped) >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/compiler/compiler.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1298 as ::core::ffi::c_uint,
                b"int flecs_query_compile(ecs_world_t *, ecs_stage_t *, ecs_query_impl_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if term_count - ctx.skipped == 0 {
        ecs_vec_clear(ctx.ops);
        let mut nothing: ecs_query_op_t = ecs_query_op_t {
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
        nothing.kind = EcsQueryNothing as ::core::ffi::c_int as uint8_t;
        flecs_query_op_insert(&raw mut nothing, &raw mut ctx);
    } else {
        if (*q).flags & EcsQueryTableOnly as ecs_flags32_t == 0 {
            flecs_query_insert_toggle(query, &raw mut ctx);
        }
        let mut yield_0: ecs_query_op_t = ecs_query_op_t {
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
        yield_0.kind = EcsQueryYield as ::core::ffi::c_int as uint8_t;
        flecs_query_op_insert(&raw mut yield_0, &raw mut ctx);
    }
    let mut op_count: int32_t = ecs_vec_count(ctx.ops);
    if op_count != 0 {
        (*query).op_count = op_count;
        (*query).ops = flecs_balloc_w_dbg_info(
            flecs_allocator_get(
                &raw mut (*stage).allocator,
                ::core::mem::size_of::<ecs_query_op_t>() as ecs_size_t
                    * op_count as ecs_size_t as ecs_size_t,
            ),
            b"ecs_query_op_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ecs_query_op_t;
        let mut query_ops: *mut ecs_query_op_t = ecs_vec_first(ctx.ops) as *mut ecs_query_op_t;
        memcpy(
            (*query).ops as *mut ::core::ffi::c_void,
            query_ops as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_query_op_t>() as ecs_size_t as size_t)
                .wrapping_mul(op_count as size_t),
        );
        (*query).tree_cache_op = flecs_query_find_tree_cache_op(query);
        flecs_query_compute_op_ctx_ranges(query);
    }
    return 0 as ::core::ffi::c_int;
}

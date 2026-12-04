use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type ecs_script_runtime_t;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn abort() -> !;
    fn ecs_map_get_deref_(
        map: *const ecs_map_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    fn ecs_strbuf_append(
        buffer: *mut ecs_strbuf_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendint(buffer: *mut ecs_strbuf_t, v: int64_t);
    fn ecs_strbuf_appendflt(
        buffer: *mut ecs_strbuf_t,
        v: ::core::ffi::c_double,
        nan_delim: ::core::ffi::c_char,
    );
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_list_push(
        buffer: *mut ecs_strbuf_t,
        list_open: *const ::core::ffi::c_char,
        separator: *const ::core::ffi::c_char,
    );
    fn ecs_strbuf_list_pop(
        buffer: *mut ecs_strbuf_t,
        list_close: *const ::core::ffi::c_char,
    );
    fn ecs_strbuf_list_appendstr(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
    );
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_chresc(
        out: *mut ::core::ffi::c_char,
        in_0: ::core::ffi::c_char,
        delimiter: ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn flecs_stresc(
        out: *mut ::core::ffi::c_char,
        size: ecs_size_t,
        delimiter: ::core::ffi::c_char,
        in_0: *const ::core::ffi::c_char,
    ) -> ecs_size_t;
    static ECS_PAIR: ecs_id_t;
    static FLECS_IDEcsComponentID_: ecs_entity_t;
    static EcsConstant: ecs_entity_t;
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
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
    fn ecs_get_symbol(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_lookup_child(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_get_path_w_sep_buf(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
        buf: *mut ecs_strbuf_t,
        escape: bool,
    );
    fn ecs_id_str_buf(
        world: *const ecs_world_t,
        component: ecs_id_t,
        buf: *mut ecs_strbuf_t,
    );
    fn ecs_log_(
        level: int32_t,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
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
    static FLECS_IDEcsPrimitiveID_: ecs_entity_t;
    static FLECS_IDecs_bool_tID_: ecs_entity_t;
    static FLECS_IDecs_char_tID_: ecs_entity_t;
    static FLECS_IDecs_byte_tID_: ecs_entity_t;
    static FLECS_IDecs_u8_tID_: ecs_entity_t;
    static FLECS_IDecs_u16_tID_: ecs_entity_t;
    static FLECS_IDecs_u32_tID_: ecs_entity_t;
    static FLECS_IDecs_u64_tID_: ecs_entity_t;
    static FLECS_IDecs_uptr_tID_: ecs_entity_t;
    static FLECS_IDecs_i8_tID_: ecs_entity_t;
    static FLECS_IDecs_i16_tID_: ecs_entity_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_i64_tID_: ecs_entity_t;
    static FLECS_IDecs_iptr_tID_: ecs_entity_t;
    static FLECS_IDecs_f32_tID_: ecs_entity_t;
    static FLECS_IDecs_f64_tID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    static FLECS_IDecs_id_tID_: ecs_entity_t;
    fn ecs_meta_cursor(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ecs_meta_cursor_t;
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
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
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
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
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
pub type intptr_t = isize;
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
    pub cmd: C2RustUnnamed_0,
    pub name_prefix: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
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
    pub parent: C2RustUnnamed_1,
    pub name_column: int16_t,
    pub doc_name_column: int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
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
    pub iter: C2RustUnnamed_2,
    pub entity_iter: *mut ::core::ffi::c_void,
    pub stack_cursor: *mut ecs_stack_cursor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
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
    pub is: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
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
    pub is: C2RustUnnamed_4,
    pub tgt: ecs_entity_t,
    pub range: ecs_table_range_t,
    pub cur: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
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
    pub is: C2RustUnnamed_5,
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
pub union C2RustUnnamed_5 {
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
    pub is: C2RustUnnamed_6,
    pub state: ecs_query_tree_iter_state_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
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
pub struct ecs_strbuf_list_elem {
    pub count: int32_t,
    pub separator: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_strbuf_t {
    pub content: *mut ::core::ffi::c_char,
    pub length: ecs_size_t,
    pub size: ecs_size_t,
    pub list_stack: [ecs_strbuf_list_elem; 32],
    pub list_sp: int32_t,
    pub small_string: [::core::ffi::c_char; 512],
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_value_t {
    pub type_0: ecs_entity_t,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsComponent {
    pub size: ecs_size_t,
    pub alignment: ecs_size_t,
}
pub type ecs_u32_t = uint32_t;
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
pub struct ecs_bitmask_constant_t {
    pub name: *const ::core::ffi::c_char,
    pub value: ecs_flags64_t,
    pub _unused: int64_t,
    pub constant: ecs_entity_t,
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
    pub is: C2RustUnnamed_7,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const flecs_signed_int64_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_meta_ser_scalar(
    mut world: *const ecs_world_t,
    mut op_kind: ecs_meta_op_kind_t,
    mut ptr: *const ::core::ffi::c_void,
    mut str: *mut ecs_strbuf_t,
    mut is_expr: bool,
) -> ::core::ffi::c_int {
    match op_kind as ::core::ffi::c_uint {
        15 => {
            if *(ptr as *const bool) {
                ecs_strbuf_appendstrn(
                    str,
                    b"true\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            } else {
                ecs_strbuf_appendstrn(
                    str,
                    b"false\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
        }
        16 => {
            let mut chbuf: [::core::ffi::c_char; 3] = [0; 3];
            let mut ch: ::core::ffi::c_char = *(ptr as *const ::core::ffi::c_char);
            if ch != 0 {
                flecs_chresc(
                    &raw mut chbuf as *mut ::core::ffi::c_char,
                    *(ptr as *const ::core::ffi::c_char),
                    '"' as i32 as ::core::ffi::c_char,
                );
                if is_expr {
                    ecs_strbuf_appendch(str, '"' as i32 as ::core::ffi::c_char);
                }
                ecs_strbuf_appendstr(str, &raw mut chbuf as *mut ::core::ffi::c_char);
                if is_expr {
                    ecs_strbuf_appendch(str, '"' as i32 as ::core::ffi::c_char);
                }
            } else {
                ecs_strbuf_appendch(str, '0' as i32 as ::core::ffi::c_char);
            }
        }
        17 => {
            ecs_strbuf_appendint(
                str,
                flecs_ito_(
                    ::core::mem::size_of::<int64_t>() as size_t,
                    flecs_signed_int64_t__ != 0,
                    false_0 != 0,
                    *(ptr as *const uint8_t) as uint64_t,
                    b"illegal conversion from value (*(const uint8_t*)ptr) to type int64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int64_t,
            );
        }
        18 => {
            ecs_strbuf_appendint(
                str,
                flecs_ito_(
                    ::core::mem::size_of::<int64_t>() as size_t,
                    flecs_signed_int64_t__ != 0,
                    false_0 != 0,
                    *(ptr as *const uint8_t) as uint64_t,
                    b"illegal conversion from value (*(const uint8_t*)ptr) to type int64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int64_t,
            );
        }
        19 => {
            ecs_strbuf_appendint(
                str,
                flecs_ito_(
                    ::core::mem::size_of::<int64_t>() as size_t,
                    flecs_signed_int64_t__ != 0,
                    false_0 != 0,
                    *(ptr as *const uint16_t) as uint64_t,
                    b"illegal conversion from value (*(const uint16_t*)ptr) to type int64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int64_t,
            );
        }
        20 => {
            ecs_strbuf_appendint(
                str,
                flecs_ito_(
                    ::core::mem::size_of::<int64_t>() as size_t,
                    flecs_signed_int64_t__ != 0,
                    false_0 != 0,
                    *(ptr as *const uint32_t) as uint64_t,
                    b"illegal conversion from value (*(const uint32_t*)ptr) to type int64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int64_t,
            );
        }
        21 => {
            ecs_strbuf_append(
                str,
                b"%llu\0" as *const u8 as *const ::core::ffi::c_char,
                *(ptr as *const uint64_t),
            );
        }
        22 => {
            ecs_strbuf_appendint(
                str,
                flecs_ito_(
                    ::core::mem::size_of::<int64_t>() as size_t,
                    flecs_signed_int64_t__ != 0,
                    (*(ptr as *const int8_t) as ::core::ffi::c_int)
                        < 0 as ::core::ffi::c_int,
                    *(ptr as *const int8_t) as uint64_t,
                    b"illegal conversion from value (*(const int8_t*)ptr) to type int64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int64_t,
            );
        }
        23 => {
            ecs_strbuf_appendint(
                str,
                flecs_ito_(
                    ::core::mem::size_of::<int64_t>() as size_t,
                    flecs_signed_int64_t__ != 0,
                    (*(ptr as *const int16_t) as ::core::ffi::c_int)
                        < 0 as ::core::ffi::c_int,
                    *(ptr as *const int16_t) as uint64_t,
                    b"illegal conversion from value (*(const int16_t*)ptr) to type int64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int64_t,
            );
        }
        24 => {
            ecs_strbuf_appendint(
                str,
                flecs_ito_(
                    ::core::mem::size_of::<int64_t>() as size_t,
                    flecs_signed_int64_t__ != 0,
                    *(ptr as *const int32_t) < 0 as int32_t,
                    *(ptr as *const int32_t) as uint64_t,
                    b"illegal conversion from value (*(const int32_t*)ptr) to type int64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int64_t,
            );
        }
        25 => {
            ecs_strbuf_appendint(str, *(ptr as *const int64_t));
        }
        26 => {
            ecs_strbuf_appendflt(
                str,
                *(ptr as *const ::core::ffi::c_float) as ::core::ffi::c_double,
                0 as ::core::ffi::c_char,
            );
        }
        27 => {
            ecs_strbuf_appendflt(
                str,
                *(ptr as *const ::core::ffi::c_double),
                0 as ::core::ffi::c_char,
            );
        }
        29 => {
            ecs_strbuf_appendint(
                str,
                flecs_ito_(
                    ::core::mem::size_of::<int64_t>() as size_t,
                    flecs_signed_int64_t__ != 0,
                    *(ptr as *const intptr_t) < 0 as intptr_t,
                    *(ptr as *const intptr_t) as uint64_t,
                    b"illegal conversion from value (*(const intptr_t*)ptr) to type int64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int64_t,
            );
        }
        28 => {
            ecs_strbuf_append(
                str,
                b"%llu\0" as *const u8 as *const ::core::ffi::c_char,
                *(ptr as *const uintptr_t) as ::core::ffi::c_ulonglong,
            );
        }
        30 => {
            let mut value: *const ::core::ffi::c_char = *(ptr as uintptr_t
                as *mut *const ::core::ffi::c_char);
            if !value.is_null() {
                if !is_expr {
                    ecs_strbuf_appendstr(str, value);
                } else {
                    let mut length: ecs_size_t = flecs_stresc(
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        0 as ecs_size_t,
                        '"' as i32 as ::core::ffi::c_char,
                        value,
                    );
                    if length == strlen(value) as ecs_size_t {
                        ecs_strbuf_appendch(str, '"' as i32 as ::core::ffi::c_char);
                        ecs_strbuf_appendstrn(str, value, length as int32_t);
                        ecs_strbuf_appendch(str, '"' as i32 as ::core::ffi::c_char);
                    } else {
                        let mut out: *mut ::core::ffi::c_char = ecs_os_api
                            .malloc_
                            .expect(
                                "non-null function pointer",
                            )(length + 3 as ecs_size_t) as *mut ::core::ffi::c_char;
                        flecs_stresc(
                            out.offset(1 as ::core::ffi::c_int as isize),
                            length,
                            '"' as i32 as ::core::ffi::c_char,
                            value,
                        );
                        *out.offset(0 as ::core::ffi::c_int as isize) = '"' as i32
                            as ::core::ffi::c_char;
                        *out.offset((length + 1 as ecs_size_t) as isize) = '"' as i32
                            as ::core::ffi::c_char;
                        *out.offset((length + 2 as ecs_size_t) as isize) = '\0' as i32
                            as ::core::ffi::c_char;
                        ecs_strbuf_appendstr(str, out);
                        ecs_os_api
                            .free_
                            .expect(
                                "non-null function pointer",
                            )(out as *mut ::core::ffi::c_void);
                    }
                }
            } else {
                ecs_strbuf_appendstrn(
                    str,
                    b"null\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
        }
        31 => {
            let mut e: ecs_entity_t = *(ptr as *const ecs_entity_t);
            if e == 0 {
                ecs_strbuf_appendstrn(
                    str,
                    b"#0\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            } else {
                ecs_get_path_w_sep_buf(
                    world,
                    0 as ecs_entity_t,
                    e,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    str,
                    false_0 != 0,
                );
            }
        }
        32 => {
            let mut id: ecs_id_t = *(ptr as *const ecs_id_t);
            if id == 0 {
                ecs_strbuf_appendstrn(
                    str,
                    b"#0\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            } else {
                ecs_id_str_buf(world, id, str);
            }
        }
        12 | 13 | 9 | 0 | 1 | 2 | 3 | 4 | 11 | 6 | 7 | 8 | 5 | 14 | 10 => {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                142 as int32_t,
                b"invalid primitive kind\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_primitive_type(
    mut kind: ecs_primitive_kind_t,
) -> ecs_entity_t {
    static mut types: [*const ecs_entity_t; 19] = unsafe {
        [
            ::core::ptr::null::<ecs_entity_t>(),
            &raw const FLECS_IDecs_bool_tID_,
            &raw const FLECS_IDecs_char_tID_,
            &raw const FLECS_IDecs_byte_tID_,
            &raw const FLECS_IDecs_u8_tID_,
            &raw const FLECS_IDecs_u16_tID_,
            &raw const FLECS_IDecs_u32_tID_,
            &raw const FLECS_IDecs_u64_tID_,
            &raw const FLECS_IDecs_i8_tID_,
            &raw const FLECS_IDecs_i16_tID_,
            &raw const FLECS_IDecs_i32_tID_,
            &raw const FLECS_IDecs_i64_tID_,
            &raw const FLECS_IDecs_f32_tID_,
            &raw const FLECS_IDecs_f64_tID_,
            &raw const FLECS_IDecs_uptr_tID_,
            &raw const FLECS_IDecs_iptr_tID_,
            &raw const FLECS_IDecs_string_tID_,
            &raw const FLECS_IDecs_entity_tID_,
            &raw const FLECS_IDecs_id_tID_,
        ]
    };
    if (kind as ::core::ffi::c_uint)
        < EcsBool as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint
            > EcsPrimitiveKindLast as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ecs_entity_t;
    }
    return *types[kind as usize];
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_primitive_to_op_kind(
    mut kind: ecs_primitive_kind_t,
) -> ecs_meta_op_kind_t {
    if (kind as ::core::ffi::c_uint)
        < EcsBool as ::core::ffi::c_int as ::core::ffi::c_uint
        || kind as ::core::ffi::c_uint
            > EcsPrimitiveKindLast as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ecs_abort_(
            7 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            183 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
        abort();
    }
    return (EcsOpPrimitive as ::core::ffi::c_int + kind as ::core::ffi::c_int)
        as ecs_meta_op_kind_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_op_kind_to_type(
    mut kind: ecs_meta_op_kind_t,
) -> ecs_entity_t {
    if kind as ::core::ffi::c_uint
        == EcsOpI32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        kind = EcsOpU32;
    } else if kind as ::core::ffi::c_uint
        == EcsOpI64 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        kind = EcsOpU64;
    }
    let mut type_0: ecs_entity_t = flecs_meta_primitive_type(
        (kind as ::core::ffi::c_uint)
            .wrapping_sub(EcsOpPrimitive as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ecs_primitive_kind_t,
    );
    if type_0 == 0 {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            201 as int32_t,
            b"cannot convert kind to type\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return type_0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_op_kind_str(
    mut kind: ecs_meta_op_kind_t,
) -> *const ::core::ffi::c_char {
    match kind as ::core::ffi::c_uint {
        12 => return b"Enum\0" as *const u8 as *const ::core::ffi::c_char,
        13 => return b"Bitmask\0" as *const u8 as *const ::core::ffi::c_char,
        9 => return b"Forward\0" as *const u8 as *const ::core::ffi::c_char,
        0 => return b"Push\0" as *const u8 as *const ::core::ffi::c_char,
        1 => return b"PushArray\0" as *const u8 as *const ::core::ffi::c_char,
        2 => return b"PushVector\0" as *const u8 as *const ::core::ffi::c_char,
        3 => return b"PushMap\0" as *const u8 as *const ::core::ffi::c_char,
        4 => return b"PushValue\0" as *const u8 as *const ::core::ffi::c_char,
        11 => return b"OpaqueValue\0" as *const u8 as *const ::core::ffi::c_char,
        6 => return b"OpaqueStruct\0" as *const u8 as *const ::core::ffi::c_char,
        7 => return b"OpaqueArray\0" as *const u8 as *const ::core::ffi::c_char,
        8 => return b"OpaqueVector\0" as *const u8 as *const ::core::ffi::c_char,
        5 => return b"Pop\0" as *const u8 as *const ::core::ffi::c_char,
        14 => return b"Primitive\0" as *const u8 as *const ::core::ffi::c_char,
        15 => return b"Bool\0" as *const u8 as *const ::core::ffi::c_char,
        16 => return b"Char\0" as *const u8 as *const ::core::ffi::c_char,
        17 => return b"Byte\0" as *const u8 as *const ::core::ffi::c_char,
        18 => return b"U8\0" as *const u8 as *const ::core::ffi::c_char,
        19 => return b"U16\0" as *const u8 as *const ::core::ffi::c_char,
        20 => return b"U32\0" as *const u8 as *const ::core::ffi::c_char,
        21 => return b"U64\0" as *const u8 as *const ::core::ffi::c_char,
        22 => return b"I8\0" as *const u8 as *const ::core::ffi::c_char,
        23 => return b"I16\0" as *const u8 as *const ::core::ffi::c_char,
        24 => return b"I32\0" as *const u8 as *const ::core::ffi::c_char,
        25 => return b"I64\0" as *const u8 as *const ::core::ffi::c_char,
        26 => return b"F32\0" as *const u8 as *const ::core::ffi::c_char,
        27 => return b"F64\0" as *const u8 as *const ::core::ffi::c_char,
        28 => return b"UPtr\0" as *const u8 as *const ::core::ffi::c_char,
        29 => return b"IPtr\0" as *const u8 as *const ::core::ffi::c_char,
        30 => return b"String\0" as *const u8 as *const ::core::ffi::c_char,
        31 => return b"Entity\0" as *const u8 as *const ::core::ffi::c_char,
        32 => return b"Id\0" as *const u8 as *const ::core::ffi::c_char,
        10 => return b"Scope\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"<< invalid kind >>\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_valid_digit(
    mut str: *const ::core::ffi::c_char,
) -> bool {
    return *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '-' as i32
        || *(*__ctype_b_loc())
            .offset(
                *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    as isize,
            ) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_type_is_integer(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
) -> bool {
    let mut prim: *const EcsPrimitive = ecs_get_id(
        world,
        type_0,
        FLECS_IDEcsPrimitiveID_ as ecs_id_t,
    ) as *const EcsPrimitive;
    if prim.is_null() {
        return false_0 != 0;
    }
    match (*prim).kind as ::core::ffi::c_uint {
        4 | 5 | 6 | 7 | 14 | 8 | 9 | 10 | 11 | 15 => return true_0 != 0,
        1 | 2 | 3 | 12 | 13 | 16 | 17 | 18 => return false_0 != 0,
        _ => {}
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_value_blit_u64(
    mut world: *const ecs_world_t,
    mut value: *const ecs_value_t,
    mut out: *mut ecs_map_key_t,
) -> ::core::ffi::c_int {
    let mut comp: *const EcsComponent = ecs_get_id(
        world,
        (*value).type_0,
        FLECS_IDEcsComponentID_ as ecs_id_t,
    ) as *const EcsComponent;
    if comp.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            298 as int32_t,
            b"entity '%s' is not a type\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    (*value).type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*comp).size > ::core::mem::size_of::<ecs_map_key_t>() as ecs_size_t {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            304 as int32_t,
            b"type '%s' is too large for a u64\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    (*value).type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    *out = 0 as ecs_map_key_t;
    memcpy(out as *mut ::core::ffi::c_void, (*value).ptr, (*comp).size as size_t);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_value_type_str(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
    mut str: *mut ecs_strbuf_t,
) -> ::core::ffi::c_int {
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            319 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if type_0 != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                319 as ::core::ffi::c_uint,
                b"int flecs_meta_value_type_str(const ecs_world_t *, ecs_entity_t, ecs_strbuf_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut symbol: *const ::core::ffi::c_char = ecs_get_symbol(world, type_0);
    if !symbol.is_null() {
        ecs_strbuf_appendstr(str, symbol);
        return 0 as ::core::ffi::c_int;
    }
    let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
        world,
        0 as ecs_entity_t,
        type_0,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if path.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            329 as int32_t,
            b"cannot serialize value type without name\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    ecs_strbuf_appendstr(str, path);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_ser_enum(
    mut world: *const ecs_world_t,
    mut enum_type: ecs_entity_t,
    mut op_kind: ecs_meta_op_kind_t,
    mut constants: *mut ecs_map_t,
    mut ptr: *const ::core::ffi::c_void,
    mut str: *mut ecs_strbuf_t,
) -> ::core::ffi::c_int {
    let mut value: ecs_map_key_t = 0;
    if op_kind as ::core::ffi::c_uint
        == EcsOpU8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const uint8_t) as ecs_map_key_t;
    } else if op_kind as ::core::ffi::c_uint
        == EcsOpI8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const int8_t) as int64_t as ecs_map_key_t;
    } else if op_kind as ::core::ffi::c_uint
        == EcsOpU16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const uint16_t) as ecs_map_key_t;
    } else if op_kind as ::core::ffi::c_uint
        == EcsOpI16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const int16_t) as int64_t as ecs_map_key_t;
    } else if op_kind as ::core::ffi::c_uint
        == EcsOpU32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const uint32_t) as ecs_map_key_t;
    } else if op_kind as ::core::ffi::c_uint
        == EcsOpI32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const int32_t) as int64_t as ecs_map_key_t;
    } else if op_kind as ::core::ffi::c_uint
        == EcsOpUPtr as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const uintptr_t) as ecs_map_key_t;
    } else if op_kind as ::core::ffi::c_uint
        == EcsOpIPtr as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const intptr_t) as int64_t as ecs_map_key_t;
    } else if op_kind as ::core::ffi::c_uint
        == EcsOpU64 as ::core::ffi::c_int as ::core::ffi::c_uint
        || op_kind as ::core::ffi::c_uint
            == EcsOpI64 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        value = *(ptr as *const uint64_t) as ecs_map_key_t;
    } else {
        ecs_abort_(
            7 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            368 as int32_t,
            b"invalid underlying type\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
        abort();
    }
    let mut constant: *mut ecs_enum_constant_t = ecs_map_get_deref_(constants, value)
        as *mut ecs_enum_constant_t;
    if constant.is_null() {
        let mut name: *mut ::core::ffi::c_char = if enum_type != 0 {
            ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                enum_type,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            376 as int32_t,
            b"enumeration value '%d' of type '%s' is not a valid constant\0" as *const u8
                as *const ::core::ffi::c_char,
            value,
            if !name.is_null() {
                name as *const ::core::ffi::c_char
            } else {
                b"unknown\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(name as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    ecs_strbuf_appendstr(str, ecs_get_name(world, (*constant).constant));
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_ser_bitmask(
    mut world: *const ecs_world_t,
    mut bitmask_type: ecs_entity_t,
    mut constants: *mut ecs_map_t,
    mut ptr: *const ::core::ffi::c_void,
    mut delim: *const ::core::ffi::c_char,
    mut str: *mut ecs_strbuf_t,
) -> ::core::ffi::c_int {
    let mut value: uint32_t = *(ptr as *const uint32_t);
    if value == 0 {
        ecs_strbuf_appendstr(str, b"0\0" as *const u8 as *const ::core::ffi::c_char);
        return 0 as ::core::ffi::c_int;
    }
    ecs_strbuf_list_push(str, delim, b"|\0" as *const u8 as *const ::core::ffi::c_char);
    let mut it: ecs_map_iter_t = ecs_map_iter(constants);
    while ecs_map_next(&raw mut it) {
        let mut c: *mut ecs_bitmask_constant_t = *it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_bitmask_constant_t;
        let mut key: ecs_map_key_t = *it.res.offset(0 as ::core::ffi::c_int as isize)
            as ecs_map_key_t;
        if value as ecs_map_key_t & key == key {
            ecs_strbuf_list_appendstr(str, ecs_get_name(world, (*c).constant));
            value = value.wrapping_sub(key as uint32_t);
        }
    }
    if value != 0 as uint32_t {
        let mut name: *mut ::core::ffi::c_char = if bitmask_type != 0 {
            ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                bitmask_type,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0" as *const u8
                as *const ::core::ffi::c_char,
            415 as int32_t,
            b"value for bitmask %s contains bits (%u) that cannot be mapped to a constant\0"
                as *const u8 as *const ::core::ffi::c_char,
            if !name.is_null() {
                name as *const ::core::ffi::c_char
            } else {
                b"unknown\0" as *const u8 as *const ::core::ffi::c_char
            },
            value,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(name as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    } else {
        ecs_strbuf_list_pop(str, delim);
        return 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_ser_map_key(
    mut world: *const ecs_world_t,
    mut op: *const ecs_meta_op_t,
    mut key: ecs_map_key_t,
    mut str: *mut ecs_strbuf_t,
) -> ::core::ffi::c_int {
    if (*op).underlying_kind as ::core::ffi::c_uint
        == EcsOpEnum as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if flecs_meta_ser_enum(
            world,
            0 as ecs_entity_t,
            EcsOpU64,
            (*op).is.constants,
            &raw mut key as *const ::core::ffi::c_void,
            str,
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if (*op).underlying_kind as ::core::ffi::c_uint
        == EcsOpBitmask as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut value: uint32_t = key as uint32_t;
        if value == 0 {
            ecs_strbuf_appendch(str, '0' as i32 as ::core::ffi::c_char);
            return 0 as ::core::ffi::c_int;
        }
        ecs_strbuf_list_push(
            str,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"|\0" as *const u8 as *const ::core::ffi::c_char,
        );
        let mut it: ecs_map_iter_t = ecs_map_iter((*op).is.constants);
        while ecs_map_next(&raw mut it) {
            let mut constant: *mut ecs_bitmask_constant_t = *it
                .res
                .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void as *mut ecs_bitmask_constant_t;
            let mut constant_key: ecs_map_key_t = *it
                .res
                .offset(0 as ::core::ffi::c_int as isize) as ecs_map_key_t;
            if value as ecs_map_key_t & constant_key == constant_key {
                ecs_strbuf_list_appendstr(
                    str,
                    ecs_get_name(world, (*constant).constant),
                );
                value = value.wrapping_sub(constant_key as uint32_t);
            }
        }
        ecs_strbuf_list_pop(str, b"\0" as *const u8 as *const ::core::ffi::c_char);
        if value != 0 as uint32_t {
            let mut name: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                (*op).type_0,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                463 as int32_t,
                b"map key '%llu' of type '%s' contains invalid/unknown bits\0"
                    as *const u8 as *const ::core::ffi::c_char,
                key as ::core::ffi::c_ulonglong,
                name,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(name as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        return flecs_meta_ser_scalar(
            world,
            (*op).underlying_kind,
            &raw mut key as *const ::core::ffi::c_void,
            str,
            false_0 != 0,
        )
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_ser_primitive(
    mut world: *const ecs_world_t,
    mut kind: ecs_primitive_kind_t,
    mut ptr: *const ::core::ffi::c_void,
    mut str: *mut ecs_strbuf_t,
    mut is_expr: bool,
) -> ::core::ffi::c_int {
    return flecs_meta_ser_scalar(
        world,
        flecs_meta_primitive_to_op_kind(kind),
        ptr,
        str,
        is_expr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_find_constant(
    mut world: *const ecs_world_t,
    mut constants: *const ecs_map_t,
    mut name: *const ::core::ffi::c_char,
    mut value_out: *mut uint64_t,
) -> ::core::ffi::c_int {
    let mut it: ecs_map_iter_t = ecs_map_iter(constants);
    while ecs_map_next(&raw mut it) {
        let mut constant: *mut ecs_enum_constant_t = *it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_enum_constant_t;
        if strcmp(ecs_get_name(world, (*constant).constant), name) == 0 {
            *value_out = *it.res.offset(0 as ::core::ffi::c_int as isize) as uint64_t;
            return 0 as ::core::ffi::c_int;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_meta_add_bitmask_constant(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
    mut constants: *mut ecs_map_t,
    mut out: *mut ::core::ffi::c_void,
    mut value: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if strcmp(value, b"0\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    let mut v: uint32_t = 0;
    if type_0 != 0 {
        let mut c: ecs_entity_t = ecs_lookup_child(world, type_0, value);
        if c == 0 {
            let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                type_0,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                523 as int32_t,
                b"unresolved bitmask constant '%s' for type '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                value,
                path,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
        let mut vptr: *const uint32_t = ecs_get_id(
            world,
            c,
            ECS_PAIR
                | (EcsConstant << 32 as ::core::ffi::c_int)
                    .wrapping_add(FLECS_IDecs_u32_tID_ as uint32_t as ecs_id_t),
        ) as *const uint32_t;
        if vptr.is_null() {
            let mut path_0: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                type_0,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                533 as int32_t,
                b"'%s' is not a bitmask constant for type '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                value,
                path_0,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(path_0 as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
        v = *vptr;
    } else {
        let mut constant: uint64_t = 0 as uint64_t;
        flecs_meta_find_constant(world, constants, value, &raw mut constant);
        v = constant as uint32_t;
    }
    let ref mut fresh0 = *(out as *mut ecs_u32_t);
    *fresh0 |= v;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_parse_bitmask(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
    mut constants: *mut ecs_map_t,
    mut out: *mut ::core::ffi::c_void,
    mut value: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut token: [::core::ffi::c_char; 256] = [0; 256];
    let mut prev: *const ::core::ffi::c_char = value;
    let mut ptr: *const ::core::ffi::c_char = value;
    *(out as *mut ecs_u32_t) = 0 as ecs_u32_t;
    loop {
        ptr = strchr(ptr, '|' as i32);
        if ptr.is_null() {
            current_block = 2473556513754201174;
            break;
        }
        memcpy(
            &raw mut token as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            prev as *const ::core::ffi::c_void,
            ptr.offset_from(prev) as ::core::ffi::c_long as size_t,
        );
        token[ptr.offset_from(prev) as ::core::ffi::c_long as usize] = '\0' as i32
            as ::core::ffi::c_char;
        if flecs_meta_add_bitmask_constant(
            world,
            type_0,
            constants,
            out,
            &raw mut token as *mut ::core::ffi::c_char,
        ) != 0
        {
            current_block = 13698553363341042506;
            break;
        }
        ptr = ptr.offset(1);
        prev = ptr;
    }
    match current_block {
        2473556513754201174 => {
            if !(flecs_meta_add_bitmask_constant(world, type_0, constants, out, prev)
                != 0)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_meta_parse_enum(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
    mut constants: *mut ecs_map_t,
    mut out: *mut ::core::ffi::c_void,
    mut value: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut cur: ecs_meta_cursor_t = ecs_meta_cursor_t {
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
    let mut v: ecs_value_t = ecs_value_t {
        type_0: 0,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if type_0 == 0 {
        if constants.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"constants != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                593 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !constants.is_null() {} else {
                __assert_fail(
                    b"constants != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    593 as ::core::ffi::c_uint,
                    b"int flecs_meta_parse_enum(const ecs_world_t *, ecs_entity_t, ecs_map_t *, void *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut constant: uint64_t = 0 as uint64_t;
        if !(flecs_meta_find_constant(world, constants, value, &raw mut constant) != 0) {
            *(out as *mut uint64_t) = constant;
            return 0 as ::core::ffi::c_int;
        }
    } else {
        let mut c: ecs_entity_t = ecs_lookup_child(world, type_0, value);
        if c == 0 {
            let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                type_0,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                608 as int32_t,
                b"unresolved enum constant '%s' for type '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                value,
                path,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
        } else {
            let mut underlying: ecs_entity_t = ecs_get_target(
                world,
                c,
                EcsConstant,
                0 as int32_t,
            );
            if underlying == 0 {
                let mut path_0: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    616 as int32_t,
                    b"'%s' is not an enum constant for type '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    value,
                    path_0,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(path_0 as *mut ::core::ffi::c_void);
            } else {
                let mut cptr: *const ::core::ffi::c_void = ecs_get_id(
                    world,
                    c,
                    ECS_PAIR
                        | (EcsConstant << 32 as ::core::ffi::c_int)
                            .wrapping_add(underlying as uint32_t as ecs_id_t),
                );
                if cptr.is_null() {
                    let mut path_1: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        type_0,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/meta/meta_utils.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        625 as int32_t,
                        b"constant '%s' enum '%s' is of an invalid underlying type\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        value,
                        path_1,
                    );
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(path_1 as *mut ::core::ffi::c_void);
                } else {
                    v = ecs_value_t {
                        type_0: underlying,
                        ptr: cptr as uintptr_t as *mut ::core::ffi::c_void,
                    };
                    cur = ecs_meta_cursor(world, type_0, out);
                    ecs_meta_set_value(&raw mut cur, &raw mut v);
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}

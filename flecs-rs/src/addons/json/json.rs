use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type ecs_script_runtime_t;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    static mut stdout: *mut FILE;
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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn abort() -> !;
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_ensure(map: *mut ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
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
    fn ecs_strbuf_mergebuff(
        dst_buffer: *mut ecs_strbuf_t,
        src_buffer: *mut ecs_strbuf_t,
    );
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    fn ecs_strbuf_reset(buffer: *mut ecs_strbuf_t);
    fn ecs_strbuf_list_push(
        buffer: *mut ecs_strbuf_t,
        list_open: *const ::core::ffi::c_char,
        separator: *const ::core::ffi::c_char,
    );
    fn ecs_strbuf_list_pop(
        buffer: *mut ecs_strbuf_t,
        list_close: *const ::core::ffi::c_char,
    );
    fn ecs_strbuf_list_next(buffer: *mut ecs_strbuf_t);
    fn ecs_strbuf_list_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_written(buffer: *const ecs_strbuf_t) -> int32_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_chrparse(
        in_0: *const ::core::ffi::c_char,
        out: *mut ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn flecs_stresc(
        out: *mut ::core::ffi::c_char,
        size: ecs_size_t,
        delimiter: ::core::ffi::c_char,
        in_0: *const ::core::ffi::c_char,
    ) -> ecs_size_t;
    fn flecs_parse_ws_eol(ptr: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_parse_digit(
        ptr: *const ::core::ffi::c_char,
        token: *mut ::core::ffi::c_char,
        token_size: int32_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_dump_backtrace(stream: *mut ::core::ffi::c_void);
    static ECS_PAIR: ecs_id_t;
    static ECS_AUTO_OVERRIDE: ecs_id_t;
    static ECS_TOGGLE: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_path_w_sep_buf(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
        buf: *mut ecs_strbuf_t,
        escape: bool,
    );
    fn ecs_query_has(
        query: *const ecs_query_t,
        entity: ecs_entity_t,
        it: *mut ecs_iter_t,
    ) -> bool;
    fn ecs_iter_fini(it: *mut ecs_iter_t);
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
    fn ecs_parser_error_(
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        column: int64_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_type_info_to_json_buf(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        buf_out: *mut ecs_strbuf_t,
    ) -> ::core::ffi::c_int;
    fn ecs_doc_get_name(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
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
pub struct ecs_from_json_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub expr: *const ::core::ffi::c_char,
    pub lookup_action: Option<
        unsafe extern "C" fn(
            *mut ecs_world_t,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_void,
        ) -> ecs_entity_t,
    >,
    pub lookup_ctx: *mut ::core::ffi::c_void,
    pub strict: bool,
}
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
pub struct EcsTypeSerializer {
    pub kind: ecs_type_kind_t,
    pub ops: ecs_vec_t,
}
pub type ecs_json_token_t = ::core::ffi::c_uint;
pub const JsonInvalid: ecs_json_token_t = 14;
pub const JsonLargeString: ecs_json_token_t = 13;
pub const JsonLargeInt: ecs_json_token_t = 12;
pub const JsonNull: ecs_json_token_t = 11;
pub const JsonFalse: ecs_json_token_t = 10;
pub const JsonTrue: ecs_json_token_t = 9;
pub const JsonBoolean: ecs_json_token_t = 8;
pub const JsonString: ecs_json_token_t = 7;
pub const JsonNumber: ecs_json_token_t = 6;
pub const JsonComma: ecs_json_token_t = 5;
pub const JsonColon: ecs_json_token_t = 4;
pub const JsonArrayClose: ecs_json_token_t = 3;
pub const JsonArrayOpen: ecs_json_token_t = 2;
pub const JsonObjectClose: ecs_json_token_t = 1;
pub const JsonObjectOpen: ecs_json_token_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_json_value_ser_ctx_t {
    pub type_0: ecs_entity_t,
    pub ser: *const EcsTypeSerializer,
    pub id_label: *mut ::core::ffi::c_char,
    pub id: ecs_id_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_json_ser_ctx_t {
    pub cr_doc_name: *mut ecs_component_record_t,
    pub cr_doc_color: *mut ecs_component_record_t,
    pub value_ctx: [ecs_json_value_ser_ctx_t; 64],
    pub serialized: ecs_map_t,
    pub type_info_buf: *mut ecs_strbuf_t,
    pub type_info_seen: ecs_map_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_COMPONENT_MASK: ::core::ffi::c_ulonglong = !ECS_ID_FLAGS_MASK;
pub const ECS_STRBUF_INIT: ecs_strbuf_t = ecs_strbuf_t {
    content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    length: 0,
    size: 0,
    list_stack: [ecs_strbuf_list_elem {
        count: 0,
        separator: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 32],
    list_sp: 0,
    small_string: [0; 512],
};
pub const ECS_MAX_TOKEN_SIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const flecs_signed_int64_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_json_token_str(
    mut token_kind: ecs_json_token_t,
) -> *const ::core::ffi::c_char {
    match token_kind as ::core::ffi::c_uint {
        0 => return b"{\0" as *const u8 as *const ::core::ffi::c_char,
        1 => return b"}\0" as *const u8 as *const ::core::ffi::c_char,
        2 => return b"[\0" as *const u8 as *const ::core::ffi::c_char,
        3 => return b"]\0" as *const u8 as *const ::core::ffi::c_char,
        4 => return b":\0" as *const u8 as *const ::core::ffi::c_char,
        5 => return b",\0" as *const u8 as *const ::core::ffi::c_char,
        6 => return b"number\0" as *const u8 as *const ::core::ffi::c_char,
        12 => return b"large integer\0" as *const u8 as *const ::core::ffi::c_char,
        13 | 7 => return b"string\0" as *const u8 as *const ::core::ffi::c_char,
        8 => return b"bool\0" as *const u8 as *const ::core::ffi::c_char,
        9 => return b"true\0" as *const u8 as *const ::core::ffi::c_char,
        10 => return b"false\0" as *const u8 as *const ::core::ffi::c_char,
        11 => return b"null\0" as *const u8 as *const ::core::ffi::c_char,
        14 => return b"invalid\0" as *const u8 as *const ::core::ffi::c_char,
        _ => {
            ecs_abort_(
                7 as int32_t,
                b"/home/runner/work/flecs/flecs/src/addons/json/json.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                36 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_parse(
    mut json: *const ::core::ffi::c_char,
    mut token_kind: *mut ecs_json_token_t,
    mut token: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if json.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"json != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/json/json.c\0" as *const u8
                as *const ::core::ffi::c_char,
            47 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !json.is_null() {} else {
            __assert_fail(
                b"json != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/json/json.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                47 as ::core::ffi::c_uint,
                b"const char *flecs_json_parse(const char *, ecs_json_token_t *, char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    json = flecs_parse_ws_eol(json);
    let mut ch: ::core::ffi::c_char = *json.offset(0 as ::core::ffi::c_int as isize);
    match ch as ::core::ffi::c_int {
        123 => {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonObjectOpen;
            return json.offset(1 as ::core::ffi::c_int as isize);
        }
        125 => {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonObjectClose;
            return json.offset(1 as ::core::ffi::c_int as isize);
        }
        91 => {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonArrayOpen;
            return json.offset(1 as ::core::ffi::c_int as isize);
        }
        93 => {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonArrayClose;
            return json.offset(1 as ::core::ffi::c_int as isize);
        }
        58 => {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonColon;
            return json.offset(1 as ::core::ffi::c_int as isize);
        }
        44 => {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonComma;
            return json.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => {}
    }
    if ch as ::core::ffi::c_int == '"' as i32 {
        let mut start: *const ::core::ffi::c_char = json;
        let mut token_ptr: *mut ::core::ffi::c_char = token;
        json = json.offset(1);
        loop {
            ch = *json.offset(0 as ::core::ffi::c_int as isize);
            if !(ch != 0) {
                break;
            }
            if token_ptr.offset_from(token) as ::core::ffi::c_long
                >= ECS_MAX_TOKEN_SIZE as ::core::ffi::c_long
            {
                *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonLargeString;
                return start;
            }
            if ch as ::core::ffi::c_int == '"' as i32 {
                json = json.offset(1);
                *token_ptr.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                break;
            } else {
                let fresh0 = token_ptr;
                token_ptr = token_ptr.offset(1);
                json = flecs_chrparse(json, fresh0);
                if json.is_null() {
                    *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonInvalid;
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
            }
        }
        if ch == 0 {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonInvalid;
            return ::core::ptr::null::<::core::ffi::c_char>();
        } else {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonString;
            return json;
        }
    } else if *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0 || ch as ::core::ffi::c_int == '-' as i32
    {
        *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonNumber;
        let mut result: *const ::core::ffi::c_char = flecs_parse_digit(
            json,
            token,
            ECS_MAX_TOKEN_SIZE as int32_t,
        );
        if result.is_null() {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonInvalid;
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        if result.offset_from(json) as ::core::ffi::c_long > 15 as ::core::ffi::c_long {
            if strchr(token, '.' as i32).is_null() {
                *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonLargeInt;
            }
        }
        return result;
    } else if *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        if strncmp(
            json,
            b"null\0" as *const u8 as *const ::core::ffi::c_char,
            4 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonNull;
            json = json.offset(4 as ::core::ffi::c_int as isize);
        } else if strncmp(
            json,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            4 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonTrue;
            json = json.offset(4 as ::core::ffi::c_int as isize);
        } else if strncmp(
            json,
            b"false\0" as *const u8 as *const ::core::ffi::c_char,
            5 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonFalse;
            json = json.offset(5 as ::core::ffi::c_int as isize);
        }
        if *(*__ctype_b_loc())
            .offset(
                *json.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    as isize,
            ) as ::core::ffi::c_int
            & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
            || *(*__ctype_b_loc())
                .offset(
                    *json.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        as isize,
                ) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
        {
            *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonInvalid;
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        return json;
    } else {
        *token_kind.offset(0 as ::core::ffi::c_int as isize) = JsonInvalid;
        return ::core::ptr::null::<::core::ffi::c_char>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_parse_large_string(
    mut json: *const ::core::ffi::c_char,
    mut buf: *mut ecs_strbuf_t,
) -> *const ::core::ffi::c_char {
    if *json.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '"' as i32
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut ch: ::core::ffi::c_char = 0;
    let mut ch_out: ::core::ffi::c_char = 0;
    json = json.offset(1);
    loop {
        ch = *json.offset(0 as ::core::ffi::c_int as isize);
        if !(ch != 0) {
            break;
        }
        if ch as ::core::ffi::c_int == '"' as i32 {
            json = json.offset(1);
            break;
        } else {
            json = flecs_chrparse(json, &raw mut ch_out);
            if json.is_null() {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            ecs_strbuf_appendch(buf, ch_out);
        }
    }
    return if ch as ::core::ffi::c_int != 0 {
        json
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_parse_next_member(
    mut json: *const ::core::ffi::c_char,
    mut token: *mut ::core::ffi::c_char,
    mut token_kind: *mut ecs_json_token_t,
    mut desc: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    json = flecs_json_parse(json, token_kind, token);
    if *token_kind as ::core::ffi::c_uint
        == JsonObjectClose as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return json;
    }
    if *token_kind as ::core::ffi::c_uint
        != JsonComma as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            json.offset_from((*desc).expr) as int64_t,
            b"expected } or ,\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    json = flecs_json_parse(json, token_kind, token);
    if *token_kind as ::core::ffi::c_uint
        != JsonString as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            json.offset_from((*desc).expr) as int64_t,
            b"expected member name\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut temp_token: [::core::ffi::c_char; 256] = [0; 256];
    let mut temp_token_kind: ecs_json_token_t = JsonObjectOpen;
    json = flecs_json_parse(
        json,
        &raw mut temp_token_kind,
        &raw mut temp_token as *mut ::core::ffi::c_char,
    );
    if temp_token_kind as ::core::ffi::c_uint
        != JsonColon as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            json.offset_from((*desc).expr) as int64_t,
            b"expected :\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return json;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_expect(
    mut json: *const ::core::ffi::c_char,
    mut token_kind: ecs_json_token_t,
    mut token: *mut ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    if !(token_kind as ::core::ffi::c_uint
        != JsonString as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"token_kind != JsonString\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/json/json.c\0" as *const u8
                as *const ::core::ffi::c_char,
            207 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if token_kind as ::core::ffi::c_uint
            != JsonString as ::core::ffi::c_int as ::core::ffi::c_uint
        {} else {
            __assert_fail(
                b"token_kind != JsonString\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/json/json.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                207 as ::core::ffi::c_uint,
                b"const char *flecs_json_expect(const char *, ecs_json_token_t, char *, const ecs_from_json_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut kind: ecs_json_token_t = JsonObjectOpen;
    let mut lah: *const ::core::ffi::c_char = flecs_json_parse(
        json,
        &raw mut kind,
        token,
    );
    if kind as ::core::ffi::c_uint
        == JsonInvalid as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            json.offset_from((*desc).expr) as int64_t,
            b"invalid json\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else if kind as ::core::ffi::c_uint != token_kind as ::core::ffi::c_uint {
        if token_kind as ::core::ffi::c_uint
            == JsonBoolean as ::core::ffi::c_int as ::core::ffi::c_uint
            && (kind as ::core::ffi::c_uint
                == JsonTrue as ::core::ffi::c_int as ::core::ffi::c_uint
                || kind as ::core::ffi::c_uint
                    == JsonFalse as ::core::ffi::c_int as ::core::ffi::c_uint)
        {} else {
            ecs_parser_error_(
                (*desc).name,
                (*desc).expr,
                json.offset_from((*desc).expr) as int64_t,
                b"expected %s, got %s\0" as *const u8 as *const ::core::ffi::c_char,
                flecs_json_token_str(token_kind),
                flecs_json_token_str(kind),
            );
            flecs_dump_backtrace(stdout as *mut ::core::ffi::c_void);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    }
    return lah;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_expect_string(
    mut json: *const ::core::ffi::c_char,
    mut token: *mut ::core::ffi::c_char,
    mut out: *mut *mut ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    let mut token_kind: ecs_json_token_t = JsonObjectOpen;
    json = flecs_json_parse(json, &raw mut token_kind, token);
    if token_kind as ::core::ffi::c_uint
        == JsonInvalid as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            json.offset_from((*desc).expr) as int64_t,
            b"invalid json\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else if token_kind as ::core::ffi::c_uint
        != JsonString as ::core::ffi::c_int as ::core::ffi::c_uint
        && token_kind as ::core::ffi::c_uint
            != JsonLargeString as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            json.offset_from((*desc).expr) as int64_t,
            b"expected string\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if token_kind as ::core::ffi::c_uint
        == JsonLargeString as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut large_token: ecs_strbuf_t = ECS_STRBUF_INIT;
        json = flecs_json_parse_large_string(json, &raw mut large_token);
        if json.is_null() {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        if !out.is_null() {
            *out = ecs_strbuf_get(&raw mut large_token);
        } else {
            ecs_strbuf_reset(&raw mut large_token);
        }
    } else if !out.is_null() {
        *out = token;
    }
    return json;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_expect_member(
    mut json: *const ::core::ffi::c_char,
    mut token: *mut ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    let mut out: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    json = flecs_json_expect_string(json, token, &raw mut out, desc);
    if json.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if out != token {
        ecs_os_api
            .free_
            .expect("non-null function pointer")(out as *mut ::core::ffi::c_void);
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            json.offset_from((*desc).expr) as int64_t,
            b"member name exceeds maximum length (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            256 as ::core::ffi::c_int,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    json = flecs_json_expect(json, JsonColon, token, desc);
    if json.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return json;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_expect_member_name(
    mut json: *const ::core::ffi::c_char,
    mut token: *mut ::core::ffi::c_char,
    mut member_name: *const ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    json = flecs_json_expect_member(json, token, desc);
    if json.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if strcmp(token, member_name) != 0 {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            json.offset_from((*desc).expr) as int64_t,
            b"expected member '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            member_name,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return json;
}
unsafe extern "C" fn flecs_json_skip_string(
    mut json: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if *json.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '"' as i32
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut ch: ::core::ffi::c_char = 0;
    let mut ch_out: ::core::ffi::c_char = 0;
    json = json.offset(1);
    loop {
        ch = *json.offset(0 as ::core::ffi::c_int as isize);
        if !(ch != 0) {
            break;
        }
        if ch as ::core::ffi::c_int == '"' as i32 {
            json = json.offset(1);
            break;
        } else {
            json = flecs_chrparse(json, &raw mut ch_out);
            if json.is_null() {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
        }
    }
    return if ch as ::core::ffi::c_int != 0 {
        json
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
}
unsafe extern "C" fn flecs_json_skip_scope(
    mut json: *const ::core::ffi::c_char,
    mut token: *mut ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
    mut close_kind: ecs_json_token_t,
) -> *const ::core::ffi::c_char {
    if json.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"json != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/json/json.c\0" as *const u8
                as *const ::core::ffi::c_char,
            346 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !json.is_null() {} else {
            __assert_fail(
                b"json != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/json/json.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                346 as ::core::ffi::c_uint,
                b"const char *flecs_json_skip_scope(const char *, char *, const ecs_from_json_desc_t *, ecs_json_token_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut expect: *const ::core::ffi::c_char = if close_kind as ::core::ffi::c_uint
        == JsonObjectClose as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        b"}\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"]\0" as *const u8 as *const ::core::ffi::c_char
    };
    let mut token_kind: ecs_json_token_t = JsonObjectOpen;
    loop {
        json = flecs_json_parse(json, &raw mut token_kind, token);
        if json.is_null() {
            break;
        }
        if token_kind as ::core::ffi::c_uint
            == JsonObjectOpen as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            json = flecs_json_skip_scope(json, token, desc, JsonObjectClose);
        } else if token_kind as ::core::ffi::c_uint
            == JsonArrayOpen as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            json = flecs_json_skip_scope(json, token, desc, JsonArrayClose);
        } else if token_kind as ::core::ffi::c_uint
            == JsonLargeString as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            json = flecs_json_skip_string(json);
        } else if token_kind as ::core::ffi::c_uint == close_kind as ::core::ffi::c_uint
        {
            return json
        } else if token_kind as ::core::ffi::c_uint
            == JsonObjectClose as ::core::ffi::c_int as ::core::ffi::c_uint
            || token_kind as ::core::ffi::c_uint
                == JsonArrayClose as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            ecs_parser_error_(
                (*desc).name,
                (*desc).expr,
                json.offset_from((*desc).expr) as int64_t,
                b"expected %s\0" as *const u8 as *const ::core::ffi::c_char,
                expect,
            );
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        if json.is_null() {
            break;
        }
    }
    ecs_parser_error_(
        (*desc).name,
        (*desc).expr,
        if !json.is_null() {
            json.offset_from((*desc).expr) as int64_t
        } else {
            0 as int64_t
        },
        b"expected %s, got end of string\0" as *const u8 as *const ::core::ffi::c_char,
        expect,
    );
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_skip_object(
    mut json: *const ::core::ffi::c_char,
    mut token: *mut ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    return flecs_json_skip_scope(json, token, desc, JsonObjectClose);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_next(mut buf: *mut ecs_strbuf_t) {
    ecs_strbuf_list_next(buf);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_number(
    mut buf: *mut ecs_strbuf_t,
    mut value: ::core::ffi::c_double,
) {
    ecs_strbuf_appendflt(buf, value, '"' as i32 as ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_u32(
    mut buf: *mut ecs_strbuf_t,
    mut value: uint32_t,
) {
    ecs_strbuf_appendint(
        buf,
        flecs_ito_(
            ::core::mem::size_of::<int64_t>() as size_t,
            flecs_signed_int64_t__ != 0,
            false_0 != 0,
            value as uint64_t,
            b"illegal conversion from value (value) to type int64_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int64_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_true(mut buf: *mut ecs_strbuf_t) {
    ecs_strbuf_appendstrn(
        buf,
        b"true\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_false(mut buf: *mut ecs_strbuf_t) {
    ecs_strbuf_appendstrn(
        buf,
        b"false\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_bool(mut buf: *mut ecs_strbuf_t, mut value: bool) {
    if value {
        flecs_json_true(buf);
    } else {
        flecs_json_false(buf);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_null(mut buf: *mut ecs_strbuf_t) {
    ecs_strbuf_appendstrn(
        buf,
        b"null\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_array_push(mut buf: *mut ecs_strbuf_t) {
    ecs_strbuf_list_push(
        buf,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b", \0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_array_pop(mut buf: *mut ecs_strbuf_t) {
    ecs_strbuf_list_pop(buf, b"]\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_object_push(mut buf: *mut ecs_strbuf_t) {
    ecs_strbuf_list_push(
        buf,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b", \0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_object_pop(mut buf: *mut ecs_strbuf_t) {
    ecs_strbuf_list_pop(buf, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_string(
    mut buf: *mut ecs_strbuf_t,
    mut value: *const ::core::ffi::c_char,
) {
    flecs_json_string_escape(buf, value);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_string_escape(
    mut buf: *mut ecs_strbuf_t,
    mut value: *const ::core::ffi::c_char,
) {
    if value.is_null() {
        ecs_strbuf_appendstrn(
            buf,
            b"null\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        return;
    }
    let mut length: ecs_size_t = flecs_stresc(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as ecs_size_t,
        '"' as i32 as ::core::ffi::c_char,
        value,
    );
    if length == strlen(value) as ecs_size_t {
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
        ecs_strbuf_appendstrn(buf, value, length as int32_t);
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
    } else {
        let mut out: *mut ::core::ffi::c_char = ecs_os_api
            .malloc_
            .expect("non-null function pointer")(length + 3 as ecs_size_t)
            as *mut ::core::ffi::c_char;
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
        ecs_strbuf_appendstr(buf, out);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(out as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_string_escape_ctrl(
    mut buf: *mut ecs_strbuf_t,
    mut value: *const ::core::ffi::c_char,
) {
    if value.is_null() {
        ecs_strbuf_appendstrn(
            buf,
            b"null\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        return;
    }
    ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    ptr = value;
    while *ptr.offset(0 as ::core::ffi::c_int as isize) != 0 {
        let mut ch: ::core::ffi::c_char = *ptr.offset(0 as ::core::ffi::c_int as isize);
        match ch as ::core::ffi::c_int {
            34 => {
                ecs_strbuf_appendstrn(
                    buf,
                    b"\\\"\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            92 => {
                ecs_strbuf_appendstrn(
                    buf,
                    b"\\\\\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            8 => {
                ecs_strbuf_appendstrn(
                    buf,
                    b"\\b\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            12 => {
                ecs_strbuf_appendstrn(
                    buf,
                    b"\\f\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            10 => {
                ecs_strbuf_appendstrn(
                    buf,
                    b"\\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            13 => {
                ecs_strbuf_appendstrn(
                    buf,
                    b"\\r\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            9 => {
                ecs_strbuf_appendstrn(
                    buf,
                    b"\\t\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            _ => {
                if (ch as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    < 0x20 as ::core::ffi::c_int
                {
                    ecs_strbuf_append(
                        buf,
                        b"\\u%04x\0" as *const u8 as *const ::core::ffi::c_char,
                        ch as ::core::ffi::c_uchar as ::core::ffi::c_int,
                    );
                } else {
                    ecs_strbuf_appendch(buf, ch);
                }
            }
        }
        ptr = ptr.offset(1);
    }
    ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_member(
    mut buf: *mut ecs_strbuf_t,
    mut name: *const ::core::ffi::c_char,
) {
    flecs_json_membern(buf, name, strlen(name) as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_membern(
    mut buf: *mut ecs_strbuf_t,
    mut name: *const ::core::ffi::c_char,
    mut name_len: int32_t,
) {
    ecs_strbuf_list_appendch(buf, '"' as i32 as ::core::ffi::c_char);
    ecs_strbuf_appendstrn(buf, name, name_len);
    ecs_strbuf_appendstrn(
        buf,
        b"\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_path(
    mut buf: *mut ecs_strbuf_t,
    mut world: *const ecs_world_t,
    mut e: ecs_entity_t,
) {
    ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
    ecs_get_path_w_sep_buf(
        world,
        0 as ecs_entity_t,
        e,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        buf,
        true_0 != 0,
    );
    ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_json_entity_label(
    mut world: *const ecs_world_t,
    mut e: ecs_entity_t,
) -> *const ::core::ffi::c_char {
    let mut lbl: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if e == 0 {
        return b"#0\0" as *const u8 as *const ::core::ffi::c_char;
    }
    lbl = ecs_doc_get_name(world, e);
    return lbl;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_label(
    mut buf: *mut ecs_strbuf_t,
    mut world: *const ecs_world_t,
    mut e: ecs_entity_t,
) {
    let mut lbl: *const ::core::ffi::c_char = flecs_json_entity_label(world, e);
    if !lbl.is_null() {
        flecs_json_string_escape(buf, lbl);
    } else {
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
        ecs_strbuf_appendch(buf, '#' as i32 as ::core::ffi::c_char);
        ecs_strbuf_appendint(buf, e as uint32_t as int64_t);
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_path_or_label(
    mut buf: *mut ecs_strbuf_t,
    mut world: *const ecs_world_t,
    mut e: ecs_entity_t,
    mut path: bool,
) {
    if !path {
        flecs_json_label(buf, world, e);
    } else {
        flecs_json_path(buf, world, e);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_id(
    mut buf: *mut ecs_strbuf_t,
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
) {
    ecs_strbuf_appendch(buf, '[' as i32 as ::core::ffi::c_char);
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        let mut first: ecs_entity_t = ecs_get_alive(
            world,
            ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t,
        );
        let mut second: ecs_entity_t = ecs_get_alive(
            world,
            id as uint32_t as ecs_entity_t,
        );
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
        ecs_get_path_w_sep_buf(
            world,
            0 as ecs_entity_t,
            first,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            buf,
            true_0 != 0,
        );
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
        ecs_strbuf_appendch(buf, ',' as i32 as ::core::ffi::c_char);
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
        if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            ecs_strbuf_appendch(buf, '@' as i32 as ::core::ffi::c_char);
            ecs_strbuf_appendint(buf, id as uint32_t as int64_t);
        } else {
            ecs_get_path_w_sep_buf(
                world,
                0 as ecs_entity_t,
                second,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                buf,
                true_0 != 0,
            );
        }
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
    } else {
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
        ecs_get_path_w_sep_buf(
            world,
            0 as ecs_entity_t,
            (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            buf,
            true_0 != 0,
        );
        ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
    }
    ecs_strbuf_appendch(buf, ']' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_json_id_member_fullpath(
    mut buf: *mut ecs_strbuf_t,
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
) {
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        ecs_strbuf_appendch(buf, '(' as i32 as ::core::ffi::c_char);
        let mut first: ecs_entity_t = ecs_get_alive(
            world,
            ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t,
        );
        let mut second: ecs_entity_t = ecs_get_alive(
            world,
            id as uint32_t as ecs_entity_t,
        );
        ecs_get_path_w_sep_buf(
            world,
            0 as ecs_entity_t,
            first,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            buf,
            true_0 != 0,
        );
        ecs_strbuf_appendch(buf, ',' as i32 as ::core::ffi::c_char);
        ecs_get_path_w_sep_buf(
            world,
            0 as ecs_entity_t,
            second,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            buf,
            true_0 != 0,
        );
        ecs_strbuf_appendch(buf, ')' as i32 as ::core::ffi::c_char);
    } else {
        ecs_get_path_w_sep_buf(
            world,
            0 as ecs_entity_t,
            (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            buf,
            true_0 != 0,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_id_member(
    mut buf: *mut ecs_strbuf_t,
    mut world: *const ecs_world_t,
    mut id: ecs_id_t,
    mut fullpath: bool,
) {
    let mut flags: ecs_id_t = (id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK)
        as ecs_id_t;
    if flags & ECS_AUTO_OVERRIDE != 0 {
        ecs_strbuf_appendstrn(
            buf,
            b"auto_override|\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        id &= !ECS_AUTO_OVERRIDE;
    }
    if flags & ECS_TOGGLE != 0 {
        ecs_strbuf_appendstrn(
            buf,
            b"toggle|\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        id &= !ECS_TOGGLE;
    }
    if fullpath {
        flecs_json_id_member_fullpath(buf, world, id);
        return;
    }
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        ecs_strbuf_appendch(buf, '(' as i32 as ::core::ffi::c_char);
        let mut first: ecs_entity_t = ecs_get_alive(
            world,
            ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t,
        );
        let mut second: ecs_entity_t = ecs_get_alive(
            world,
            id as uint32_t as ecs_entity_t,
        );
        let mut lbl: *const ::core::ffi::c_char = flecs_json_entity_label(world, first);
        if !lbl.is_null() {
            ecs_strbuf_appendstr(buf, lbl);
        }
        ecs_strbuf_appendch(buf, ',' as i32 as ::core::ffi::c_char);
        let mut lbl_0: *const ::core::ffi::c_char = flecs_json_entity_label(
            world,
            second,
        );
        if !lbl_0.is_null() {
            ecs_strbuf_appendstr(buf, lbl_0);
        }
        ecs_strbuf_appendch(buf, ')' as i32 as ::core::ffi::c_char);
    } else {
        let mut lbl_1: *const ::core::ffi::c_char = flecs_json_entity_label(
            world,
            (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t,
        );
        if !lbl_1.is_null() {
            ecs_strbuf_appendstr(buf, lbl_1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_op_to_primitive_kind(
    mut kind: ecs_meta_op_kind_t,
) -> ecs_primitive_kind_t {
    return (kind as ::core::ffi::c_uint)
        .wrapping_sub(EcsOpPrimitive as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ecs_primitive_kind_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_should_serialize(
    mut entity: ecs_entity_t,
    mut it: *const ecs_iter_t,
    mut ser_ctx: *const ecs_json_ser_ctx_t,
) -> bool {
    if if !(&raw const (*ser_ctx).serialized).is_null() {
        ((*ser_ctx).serialized.bucket_shift() as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    } else {
        false_0
    } == 0
    {
        return true_0 != 0;
    }
    if !ecs_map_get(&raw const (*ser_ctx).serialized, entity as ecs_map_key_t).is_null()
    {
        return false_0 != 0;
    }
    if !(*it).query.is_null() {
        let mut temp_it: ecs_iter_t = ecs_iter_t {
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
                iter: C2RustUnnamed_2 {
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
        let mut result: bool = ecs_query_has((*it).query, entity, &raw mut temp_it);
        if result {
            ecs_iter_fini(&raw mut temp_it);
        } else {
            return false_0 != 0
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_mark_serialized(
    mut entity: ecs_entity_t,
    mut ser_ctx: *mut ecs_json_ser_ctx_t,
) {
    if if !(&raw mut (*ser_ctx).serialized).is_null() {
        ((*ser_ctx).serialized.bucket_shift() as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    } else {
        false_0
    } != 0
    {
        ecs_map_ensure(&raw mut (*ser_ctx).serialized, entity as ecs_map_key_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_accum_type_info(
    mut world: *const ecs_world_t,
    mut typeid: ecs_entity_t,
    mut ser_ctx: *mut ecs_json_ser_ctx_t,
) {
    if typeid == 0 || ser_ctx.is_null() || (*ser_ctx).type_info_buf.is_null() {
        return;
    }
    if !ecs_map_get(&raw mut (*ser_ctx).type_info_seen, typeid as ecs_map_key_t)
        .is_null()
    {
        return;
    }
    ecs_map_ensure(&raw mut (*ser_ctx).type_info_seen, typeid as ecs_map_key_t);
    let mut buf: *mut ecs_strbuf_t = (*ser_ctx).type_info_buf;
    flecs_json_next(buf);
    ecs_strbuf_appendch(buf, '"' as i32 as ::core::ffi::c_char);
    ecs_get_path_w_sep_buf(
        world,
        0 as ecs_entity_t,
        typeid,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        buf,
        true_0 != 0,
    );
    ecs_strbuf_appendstrn(
        buf,
        b"\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    if ecs_type_info_to_json_buf(world, typeid, buf) != 0 as ::core::ffi::c_int {
        ecs_strbuf_appendstrn(
            buf,
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_type_info_accum_init(
    mut ser_ctx: *mut ecs_json_ser_ctx_t,
    mut type_info_buf: *mut ecs_strbuf_t,
    mut world: *const ecs_world_t,
) {
    (*ser_ctx).type_info_buf = type_info_buf;
    ecs_map_init(
        &raw mut (*ser_ctx).type_info_seen,
        &raw mut (*(world as uintptr_t as *mut ecs_world_t)).allocator,
    );
    flecs_json_object_push(type_info_buf);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_type_info_accum_fini(
    mut ser_ctx: *mut ecs_json_ser_ctx_t,
    mut type_info_buf: *mut ecs_strbuf_t,
) {
    if !(*ser_ctx).type_info_buf.is_null() {
        flecs_json_object_pop(type_info_buf);
        ecs_map_fini(&raw mut (*ser_ctx).type_info_seen);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_json_assemble_output(
    mut out: *mut ecs_strbuf_t,
    mut type_info_buf: *mut ecs_strbuf_t,
    mut body_buf: *mut ecs_strbuf_t,
) {
    flecs_json_object_push(out);
    if !type_info_buf.is_null() {
        flecs_json_membern(
            out,
            b"type_info\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_mergebuff(out, type_info_buf);
    }
    let mut body_len: int32_t = ecs_strbuf_written(body_buf);
    if body_len > 2 as int32_t {
        ecs_strbuf_list_next(out);
        ecs_strbuf_appendstrn(
            out,
            (*body_buf).content.offset(1 as ::core::ffi::c_int as isize),
            body_len - 2 as int32_t,
        );
    }
    flecs_json_object_pop(out);
    ecs_strbuf_reset(body_buf);
}

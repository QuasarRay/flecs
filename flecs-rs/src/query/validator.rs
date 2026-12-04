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
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn flecs_balloc(allocator: *mut ecs_block_allocator_t) -> *mut ::core::ffi::c_void;
    fn flecs_bfree(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
    );
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_vasprintf(
        fmt: *const ::core::ffi::c_char,
        args: ::core::ffi::VaList,
    ) -> *mut ::core::ffi::c_char;
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_flags(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> ecs_flags32_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsThis: ecs_entity_t;
    static EcsVariable: ecs_entity_t;
    static EcsTransitive: ecs_entity_t;
    static EcsReflexive: ecs_entity_t;
    static EcsTraversable: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsPrefab: ecs_entity_t;
    static EcsDisabled: ecs_entity_t;
    static EcsDontFragment: ecs_entity_t;
    static EcsPredEq: ecs_entity_t;
    static EcsPredMatch: ecs_entity_t;
    static EcsPredLookup: ecs_entity_t;
    static EcsScopeOpen: ecs_entity_t;
    static EcsScopeClose: ecs_entity_t;
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_get_name(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_lookup(
        world: *const ecs_world_t,
        path: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_lookup_child(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_lookup_symbol(
        world: *const ecs_world_t,
        symbol: *const ::core::ffi::c_char,
        lookup_as_path: bool,
        recursive: bool,
    ) -> ecs_entity_t;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_is_any(component: ecs_id_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_table_has_id(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
    ) -> bool;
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
    static EcsFinal: ecs_entity_t;
    static EcsAcyclic: ecs_entity_t;
    static EcsRelationship: ecs_entity_t;
    static FLECS_IDEcsMemberID_: ecs_entity_t;
    fn flecs_entity_index_get_alive(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> uint64_t;
    fn flecs_table_bloom_filter_add(filter: uint64_t, value: uint64_t) -> uint64_t;
    fn flecs_term_to_buf(
        world: *const ecs_world_t,
        term: *const ecs_term_t,
        buf: *mut ecs_strbuf_t,
        t: int32_t,
    );
    fn flecs_query_copy_arrays(q: *mut ecs_query_t);
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_component_lock(world: *mut ecs_world_t, component: ecs_id_t);
    fn flecs_get_oneof(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_determine_type_info_for_component(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_terms_parse(
        world: *mut ecs_world_t,
        name: *const ::core::ffi::c_char,
        code: *const ::core::ffi::c_char,
        token_buffer: *mut ::core::ffi::c_char,
        terms: *mut ecs_term_t,
        term_count_out: *mut int32_t,
    ) -> ::core::ffi::c_int;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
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
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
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
pub struct ecs_query_validator_ctx_t {
    pub world: *const ecs_world_t,
    pub desc: *const ecs_query_desc_t,
    pub query: *mut ecs_query_t,
    pub term: *mut ecs_term_t,
    pub term_index: int32_t,
}
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const FLECS_TERM_COUNT_MAX: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const FLECS_QUERY_SCOPE_NESTING_MAX: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_int;
pub const EcsIdExclusive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsIdCanToggle: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 13 as ::core::ffi::c_int;
pub const EcsIdInheritable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 15 as ::core::ffi::c_int;
pub const EcsIdSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsIdSingleton: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_int;
pub const EcsQueryHasComponentInheritance: ::core::ffi::c_uint = (1
    as ::core::ffi::c_uint) << 0 as ::core::ffi::c_uint;
pub const EcsQueryMatchThis: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_uint;
pub const EcsQueryMatchOnlyThis: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_uint;
pub const EcsQueryMatchOnlySelf: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 13 as ::core::ffi::c_uint;
pub const EcsQueryMatchWildcards: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 14 as ::core::ffi::c_uint;
pub const EcsQueryMatchNothing: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 15 as ::core::ffi::c_uint;
pub const EcsQueryHasPred: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_uint;
pub const EcsQueryHasScopes: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 18 as ::core::ffi::c_uint;
pub const EcsQueryHasRefs: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 19 as ::core::ffi::c_uint;
pub const EcsQueryHasOutTerms: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 20 as ::core::ffi::c_uint;
pub const EcsQueryHasNonThisOutTerms: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_uint;
pub const EcsQueryIsTrivial: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 23 as ::core::ffi::c_uint;
pub const EcsQueryHasCacheable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_uint;
pub const EcsQueryIsCacheable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_uint;
pub const EcsQueryHasTableThisVar: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_uint;
pub const EcsQueryValid: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_uint;
pub const EcsTermMatchAny: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsTermMatchAnySrc: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsTermTransitive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsTermReflexive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_int;
pub const EcsTermIdInherited: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_int;
pub const EcsTermIsTrivial: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_int;
pub const EcsTermIsCacheable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_int;
pub const EcsTermIsScope: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_int;
pub const EcsTermIsMember: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_int;
pub const EcsTermIsToggle: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsTermIsSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_int;
pub const EcsTermIsOr: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_int;
pub const EcsTermDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_int;
pub const EcsTermNonFragmentingChildOf: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 13 as ::core::ffi::c_int;
pub const EcsTableHasIsA: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_GENERATION_MASK: ::core::ffi::c_ulonglong = (0xffff
    as ::core::ffi::c_ulonglong) << 32 as ::core::ffi::c_int;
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
pub const EcsQueryMatchPrefab: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsQueryMatchDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const EcsQueryAllowUnresolvedByName: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_uint;
pub const EcsQueryTableOnly: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_uint;
pub const EcsQueryDetectChanges: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_uint;
pub const flecs_signed_int8_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
unsafe extern "C" fn flecs_query_validator_error(
    mut ctx: *const ecs_query_validator_ctx_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    if !(*ctx).desc.is_null() && !(*(*ctx).desc).expr.is_null() {
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"expr: \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendstr(&raw mut buf, (*(*ctx).desc).expr);
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if !(*ctx).query.is_null() {
        let mut query: *mut ecs_query_t = (*ctx).query;
        let mut terms: *const ecs_term_t = (*query).terms;
        let mut i: int32_t = 0;
        let mut count: int32_t = (*query).term_count as int32_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut term: *const ecs_term_t = terms.offset(i as isize)
                as *const ecs_term_t;
            if (*ctx).term_index == i {
                ecs_strbuf_appendstrn(
                    &raw mut buf,
                    b" > \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            } else {
                ecs_strbuf_appendstrn(
                    &raw mut buf,
                    b"   \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            flecs_term_to_buf((*ctx).world, term, &raw mut buf, i);
            if (*term).oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int {
                ecs_strbuf_appendstrn(
                    &raw mut buf,
                    b" ||\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            } else if i != count - 1 as int32_t {
                ecs_strbuf_appendstrn(
                    &raw mut buf,
                    b",\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            ecs_strbuf_appendstrn(
                &raw mut buf,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
            i += 1;
        }
    } else {
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b" > \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        flecs_term_to_buf((*ctx).world, (*ctx).term, &raw mut buf, 0 as int32_t);
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    let mut expr: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut buf);
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if !(*ctx).query.is_null() && (*(*ctx).query).entity != 0 {
        name = ecs_get_name((*(*ctx).query).stage, (*(*ctx).query).entity);
    }
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    let mut msg: *mut ::core::ffi::c_char = flecs_vasprintf(fmt, args_0.as_va_list());
    ecs_parser_error_(
        name,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as int64_t,
        b"%s\n%s\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
        expr,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(msg as *mut ::core::ffi::c_void);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(expr as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_term_ref_finalize_flags(
    mut ref_0: *mut ecs_term_ref_t,
    mut ctx: *mut ecs_query_validator_ctx_t,
    mut refname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
        && (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
    {
        flecs_query_validator_error(
            ctx,
            b"cannot set both EcsIsEntity and EcsIsVariable for term.%s\0" as *const u8
                as *const ::core::ffi::c_char,
            refname,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !(*ref_0).name.is_null()
        && *(*ref_0).name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '$' as i32
    {
        if *(*ref_0).name.offset(1 as ::core::ffi::c_int as isize) == 0 {
            if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsName == 0 {
                flecs_query_validator_error(
                    ctx,
                    b"invalid variable name for term.%s ('$' syntax support is removed, use new Singleton trait)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    refname,
                );
                return -(1 as ::core::ffi::c_int);
            }
        } else {
            (*ref_0).name = (*ref_0).name.offset(1 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
            (*ref_0).id = ((*ref_0).id as ::core::ffi::c_ulonglong | EcsIsVariable)
                as ecs_entity_t;
        }
    }
    if (*ref_0).id as ::core::ffi::c_ulonglong
        & (EcsIsEntity | EcsIsVariable | EcsIsName) == 0
    {
        if (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags != 0
            || !(*ref_0).name.is_null()
        {
            if (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                == EcsThis as ::core::ffi::c_ulonglong
                || (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                    == EcsWildcard as ::core::ffi::c_ulonglong
                || (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                    == EcsAny as ::core::ffi::c_ulonglong
                || (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                    == EcsVariable as ::core::ffi::c_ulonglong
            {
                (*ref_0).id = ((*ref_0).id as ::core::ffi::c_ulonglong | EcsIsVariable)
                    as ecs_entity_t;
            } else {
                (*ref_0).id = ((*ref_0).id as ::core::ffi::c_ulonglong | EcsIsEntity)
                    as ecs_entity_t;
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_identifier_is_0(mut id: *const ::core::ffi::c_char) -> bool {
    return *id.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '#' as i32
        && *id.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '0' as i32 && *id.offset(2 as ::core::ffi::c_int as isize) == 0;
}
unsafe extern "C" fn flecs_term_ref_lookup(
    mut world: *const ecs_world_t,
    mut scope: ecs_entity_t,
    mut ref_0: *mut ecs_term_ref_t,
    mut ctx: *mut ecs_query_validator_ctx_t,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = (*ref_0).name;
    if name.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 {
        if strcmp(name, b"this\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            (*ref_0).id = (EcsThis as ::core::ffi::c_ulonglong
                | (*ref_0).id as ::core::ffi::c_ulonglong & EcsTermRefFlags)
                as ecs_entity_t;
            (*ref_0).name = ::core::ptr::null::<::core::ffi::c_char>();
            return 0 as ::core::ffi::c_int;
        }
        let mut name_len: ecs_size_t = strlen(name) as ecs_size_t;
        if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '.' as i32
            || *name.offset((name_len - 1 as ecs_size_t) as isize) as ::core::ffi::c_int
                == '.' as i32
            || !strstr(name, b"..\0" as *const u8 as *const ::core::ffi::c_char)
                .is_null()
        {
            flecs_query_validator_error(
                ctx,
                b"invalid variable name '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        return 0 as ::core::ffi::c_int;
    } else if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsName != 0 {
        return 0 as ::core::ffi::c_int
    }
    if (*ref_0).id as ::core::ffi::c_ulonglong
        & (1 as ::core::ffi::c_ulonglong) << 57 as ::core::ffi::c_int == 0
    {
        ecs_assert_log_(
            7 as int32_t,
            b"ref->id & EcsIsEntity\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            153 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*ref_0).id as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << 57 as ::core::ffi::c_int != 0
        {} else {
            __assert_fail(
                b"ref->id & (1llu << 57)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                153 as ::core::ffi::c_uint,
                b"int flecs_term_ref_lookup(const ecs_world_t *, ecs_entity_t, ecs_term_ref_t *, ecs_query_validator_ctx_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_identifier_is_0(name) {
        if (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags != 0 {
            flecs_query_validator_error(
                ctx,
                b"name '0' does not match entity id\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        (*ref_0).name = ::core::ptr::null::<::core::ffi::c_char>();
        return 0 as ::core::ffi::c_int;
    }
    let mut e: ecs_entity_t = 0 as ecs_entity_t;
    if scope != 0 {
        e = ecs_lookup_child(world, scope, name);
    }
    if e == 0 {
        e = ecs_lookup(world, name);
    }
    if e == 0 {
        e = ecs_lookup_symbol(world, name, false_0 != 0, false_0 != 0);
    }
    if e == 0 {
        if !(*ctx).query.is_null()
            && (*(*ctx).query).flags & EcsQueryAllowUnresolvedByName as ecs_flags32_t
                != 0
        {
            (*ref_0).id = ((*ref_0).id as ::core::ffi::c_ulonglong | EcsIsName)
                as ecs_entity_t;
            (*ref_0).id = ((*ref_0).id as ::core::ffi::c_ulonglong & !EcsIsEntity)
                as ecs_entity_t;
            return 0 as ::core::ffi::c_int;
        } else {
            flecs_query_validator_error(
                ctx,
                b"unresolved identifier '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut ref_id: ecs_entity_t = ((*ref_0).id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    if ref_id != 0 && ref_id != e {
        let mut e_str: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            ref_id,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        flecs_query_validator_error(
            ctx,
            b"name '%s' does not match term.id '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
            e_str,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(e_str as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    (*ref_0).id = (e as ::core::ffi::c_ulonglong
        | (*ref_0).id as ::core::ffi::c_ulonglong & EcsTermRefFlags) as ecs_entity_t;
    if strcmp(name, b"*\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(name, b"_\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(name, b"$\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        (*ref_0).id = ((*ref_0).id as ::core::ffi::c_ulonglong & !EcsIsEntity)
            as ecs_entity_t;
        (*ref_0).id = ((*ref_0).id as ::core::ffi::c_ulonglong | EcsIsVariable)
            as ecs_entity_t;
    }
    if !ecs_is_alive(world, e) {
        flecs_query_validator_error(
            ctx,
            b"identifier '%s' is not alive\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*ref_0).name = ::core::ptr::null::<::core::ffi::c_char>();
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_term_refs_finalize(
    mut world: *const ecs_world_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_validator_ctx_t,
) -> ::core::ffi::c_int {
    let mut src: *mut ecs_term_ref_t = &raw mut (*term).src;
    let mut first: *mut ecs_term_ref_t = &raw mut (*term).first;
    let mut second: *mut ecs_term_ref_t = &raw mut (*term).second;
    if (*first).id as ::core::ffi::c_ulonglong & EcsTraverseFlags == 0 {
        (*first).id = ((*first).id as ::core::ffi::c_ulonglong | EcsSelf)
            as ecs_entity_t;
    }
    if (*second).id as ::core::ffi::c_ulonglong & EcsTraverseFlags == 0 {
        if (*second).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags != 0
            || !(*second).name.is_null()
            || (*second).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
        {
            (*second).id = ((*second).id as ::core::ffi::c_ulonglong | EcsSelf)
                as ecs_entity_t;
        }
    }
    if (*src).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags == 0
        && (*src).name.is_null()
        && (*src).id as ::core::ffi::c_ulonglong & EcsIsEntity == 0
    {
        (*src).id = (EcsThis as ::core::ffi::c_ulonglong
            | (*src).id as ::core::ffi::c_ulonglong & EcsTermRefFlags) as ecs_entity_t;
        (*src).id = ((*src).id as ::core::ffi::c_ulonglong | EcsIsVariable)
            as ecs_entity_t;
    }
    let mut refs: [*mut ecs_term_ref_t; 3] = [src, first, second];
    let mut names: [*const ::core::ffi::c_char; 3] = [
        b"src\0" as *const u8 as *const ::core::ffi::c_char,
        b"first\0" as *const u8 as *const ::core::ffi::c_char,
        b"second\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    let mut i: int32_t = 0 as int32_t;
    while i < 3 as int32_t {
        if flecs_term_ref_finalize_flags(refs[i as usize], ctx, names[i as usize]) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    if flecs_term_ref_lookup(world, 0 as ecs_entity_t, src, ctx) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_term_ref_lookup(world, 0 as ecs_entity_t, first, ctx) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut first_id: ecs_entity_t = 0 as ecs_entity_t;
    let mut oneof: ecs_entity_t = 0 as ecs_entity_t;
    if (*first).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
        first_id = ((*first).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags)
            as ecs_entity_t;
        if first_id == 0 {
            flecs_query_validator_error(
                ctx,
                b"invalid \"0\" for first.name\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        oneof = flecs_get_oneof(world, first_id);
    }
    if flecs_term_ref_lookup(world, oneof, &raw mut (*term).second, ctx) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if (*src).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == 0 as ::core::ffi::c_ulonglong
        && (*src).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
    {
        (*src).id = ((*src).id as ::core::ffi::c_ulonglong & !EcsTraverseFlags)
            as ecs_entity_t;
        (*term).trav = 0 as ecs_entity_t;
    }
    if (*src).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && ecs_id_is_wildcard(
            ((*src).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags) as ecs_id_t,
        ) as ::core::ffi::c_int != 0
    {
        (*term).inout = EcsInOutNone as ::core::ffi::c_int as int16_t;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_term_ref_get_entity(
    mut ref_0: *const ecs_term_ref_t,
) -> ecs_entity_t {
    if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
        return ((*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags)
            as ecs_entity_t
    } else if (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 {
        if (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            != EcsAny as ::core::ffi::c_ulonglong
        {
            return EcsWildcard
        } else {
            return EcsAny
        }
    } else {
        return 0 as ecs_entity_t
    };
}
unsafe extern "C" fn flecs_term_decode_id(
    mut world: *const ecs_world_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_validator_ctx_t,
) -> ::core::ffi::c_int {
    let mut pair: bool = (*term).id & ECS_PAIR != 0;
    let mut ids: [ecs_entity_t; 2] = [
        (if pair as ::core::ffi::c_int != 0 {
            (((*term).id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ::core::ffi::c_ulonglong
        } else {
            (*term).id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK
        }) as ecs_entity_t,
        (if pair as ::core::ffi::c_int != 0 {
            (*term).id as uint32_t
        } else {
            0 as uint32_t
        }) as ecs_entity_t,
    ];
    let mut refs: [*mut ecs_term_ref_t; 2] = [
        &raw mut (*term).first,
        &raw mut (*term).second,
    ];
    let mut i: int32_t = 0 as int32_t;
    while i < 2 as int32_t {
        let mut ref_0: *mut ecs_term_ref_t = refs[i as usize];
        let mut id: ecs_entity_t = ids[i as usize];
        let mut existing: ecs_entity_t = flecs_term_ref_get_entity(ref_0);
        if existing != 0 {
            if existing as uint32_t != id as uint32_t {
                flecs_query_validator_error(
                    ctx,
                    b"mismatch between term.id and term.%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if i != 0 {
                        b"second\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"first\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                return -(1 as ::core::ffi::c_int);
            }
        } else if id != 0 {
            let mut alive: ecs_entity_t = ecs_get_alive(world, id);
            (*ref_0).id = ((if alive != 0 { alive } else { id })
                as ::core::ffi::c_ulonglong
                | (*ref_0).id as ::core::ffi::c_ulonglong & EcsTermRefFlags)
                as ecs_entity_t;
        } else if i != 0 && pair as ::core::ffi::c_int != 0 {
            (*ref_0).id = EcsIsEntity as ecs_entity_t;
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_term_encode_id(
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_validator_ctx_t,
) -> ::core::ffi::c_int {
    let mut first: ecs_entity_t = flecs_term_ref_get_entity(&raw mut (*term).first);
    let mut second: ecs_entity_t = flecs_term_ref_get_entity(&raw mut (*term).second);
    let mut flags: ecs_id_t = ((*term).id as ::core::ffi::c_ulonglong
        & ECS_ID_FLAGS_MASK) as ecs_id_t;
    let mut pair: bool = flags & ECS_PAIR != 0 || second != 0
        || (*term).second.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0;
    let mut predicate: bool = first == EcsPredEq || first == EcsPredMatch
        || first == EcsPredLookup;
    if first == 0 || first as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0
        || second as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0
        || !predicate
            && (pair as ::core::ffi::c_int != 0 && second == 0 && first != EcsChildOf
                && !((*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                || !pair
                    && ecs_term_ref_is_set(&raw mut (*term).second) as ::core::ffi::c_int
                        != 0)
    {
        flecs_query_validator_error(
            ctx,
            b"invalid component or pair id\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut id: ecs_id_t = if pair as ::core::ffi::c_int != 0 {
        ECS_PAIR
            | (first << 32 as ::core::ffi::c_int)
                .wrapping_add(second as uint32_t as ecs_id_t) | flags
    } else {
        first as ecs_id_t | flags
    };
    if (*term).id as ::core::ffi::c_ulonglong & !ECS_ID_FLAGS_MASK != 0 {
        let mut mask: ecs_id_t = (if pair as ::core::ffi::c_int != 0 {
            UINT64_MAX as ::core::ffi::c_ulonglong
        } else {
            !ECS_GENERATION_MASK
        }) as ecs_id_t;
        if id & mask != (*term).id & mask {
            flecs_query_validator_error(
                ctx,
                b"mismatch between term.id and term references\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        (*term).id = id;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_term_verify_eq_pred(
    mut term: *const ecs_term_t,
    mut ctx: *mut ecs_query_validator_ctx_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut second: *const ecs_term_ref_t = &raw const (*term).second;
    let mut src: *const ecs_term_ref_t = &raw const (*term).src;
    let mut first_id: ecs_entity_t = ((*term).first.id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    let mut second_id: ecs_entity_t = ((*term).second.id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    let mut src_id: ecs_entity_t = ((*term).src.id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    if (*term).oper as ::core::ffi::c_int != EcsAnd as ::core::ffi::c_int
        && (*term).oper as ::core::ffi::c_int != EcsNot as ::core::ffi::c_int
        && (*term).oper as ::core::ffi::c_int != EcsOr as ::core::ffi::c_int
    {
        flecs_query_validator_error(
            ctx,
            b"invalid operator combination\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if (*src).id as ::core::ffi::c_ulonglong & EcsIsName != 0
        && (*second).id as ::core::ffi::c_ulonglong & EcsIsName != 0
    {
        flecs_query_validator_error(
            ctx,
            b"both sides of operator cannot be a name\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else if (*src).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
        && (*second).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
    {
        flecs_query_validator_error(
            ctx,
            b"both sides of operator cannot be an entity\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else if (*src).id as ::core::ffi::c_ulonglong & EcsIsVariable == 0 {
        flecs_query_validator_error(
            ctx,
            b"left-hand of operator must be a variable\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else if first_id == EcsPredMatch
        && (*second).id as ::core::ffi::c_ulonglong & EcsIsName == 0
    {
        flecs_query_validator_error(
            ctx,
            b"right-hand of match operator must be a string\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        if (*src).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
            && (*second).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        {
            if src_id != 0 && src_id == second_id {
                flecs_query_validator_error(
                    ctx,
                    b"both sides of operator are equal\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                current_block = 9643995677863749216;
            } else if !(*src).name.is_null() && !(*second).name.is_null()
                && strcmp((*src).name, (*second).name) == 0
            {
                flecs_query_validator_error(
                    ctx,
                    b"both sides of operator are equal\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                current_block = 9643995677863749216;
            } else {
                current_block = 4956146061682418353;
            }
        } else {
            current_block = 4956146061682418353;
        }
        match current_block {
            9643995677863749216 => {}
            _ => {
                if first_id == EcsPredEq {
                    if second_id == EcsPredEq || second_id == EcsPredMatch {
                        flecs_query_validator_error(
                            ctx,
                            b"invalid right-hand side for equality operator\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        current_block = 9643995677863749216;
                    } else {
                        current_block = 11584701595673473500;
                    }
                } else {
                    current_block = 11584701595673473500;
                }
                match current_block {
                    9643995677863749216 => {}
                    _ => return 0 as ::core::ffi::c_int,
                }
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn flecs_term_ref_same(
    mut a: *const ecs_term_ref_t,
    mut b: *const ecs_term_ref_t,
    mut match_this: bool,
) -> bool {
    let mut mask: ecs_flags64_t = (EcsIsEntity | EcsIsVariable) as ecs_flags64_t;
    if (*a).id & mask as ecs_entity_t != (*b).id & mask as ecs_entity_t {
        return false_0 != 0;
    }
    let mut a_id: ecs_entity_t = ((*a).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags)
        as ecs_entity_t;
    let mut b_id: ecs_entity_t = ((*b).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags)
        as ecs_entity_t;
    if a_id != b_id {
        return false_0 != 0;
    }
    if a_id != 0 {
        if a_id == EcsWildcard || a_id == EcsAny {
            return false_0 != 0;
        }
        if (*a).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 {
            return match_this;
        }
        return true_0 != 0;
    }
    return !(*a).name.is_null() && !(*b).name.is_null()
        && strcmp((*a).name, (*b).name) == 0;
}
unsafe extern "C" fn flecs_term_verify(
    mut world: *const ecs_world_t,
    mut term: *const ecs_term_t,
    mut ctx: *mut ecs_query_validator_ctx_t,
) -> ::core::ffi::c_int {
    let mut first: *const ecs_term_ref_t = &raw const (*term).first;
    let mut second: *const ecs_term_ref_t = &raw const (*term).second;
    let mut src: *const ecs_term_ref_t = &raw const (*term).src;
    let mut first_id: ecs_entity_t = 0 as ecs_entity_t;
    let mut second_id: ecs_entity_t = 0 as ecs_entity_t;
    let mut id: ecs_id_t = (*term).id;
    if (*src).id as ::core::ffi::c_ulonglong & EcsIsName != 0
        && (*second).id as ::core::ffi::c_ulonglong & EcsIsName != 0
    {
        flecs_query_validator_error(
            ctx,
            b"mismatch between term.cr_flags & term.id\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*first).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
        first_id = ((*first).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags)
            as ecs_entity_t;
    }
    if (*second).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
        second_id = ((*second).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags)
            as ecs_entity_t;
    }
    if first_id == EcsPredEq || first_id == EcsPredMatch || first_id == EcsPredLookup {
        return flecs_term_verify_eq_pred(term, ctx);
    }
    if !ecs_term_ref_is_set(src) {
        flecs_query_validator_error(
            ctx,
            b"term.src is not initialized\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong) && !ecs_id_is_wildcard(id)
        && ecs_has_id(
            world,
            (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t,
            EcsRelationship as ecs_id_t,
        ) as ::core::ffi::c_int != 0
    {
        flecs_query_validator_error(
            ctx,
            b"cannot query for relationship '%s' as component\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    (id as ::core::ffi::c_ulonglong
                        & !((0xff as ::core::ffi::c_ulonglong)
                            << 60 as ::core::ffi::c_int)) as ecs_entity_t,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    if first_id != 0 {
        if ecs_term_ref_is_set(second) {
            if flecs_term_ref_same(src, second, false_0 != 0) as ::core::ffi::c_int != 0
                && ecs_has_id(world, first_id, EcsAcyclic as ecs_id_t)
                    as ::core::ffi::c_int != 0
                && (*term).flags_ as ::core::ffi::c_uint & EcsTermReflexive == 0
            {
                flecs_query_validator_error(
                    ctx,
                    b"term with acyclic relationship cannot have the same source and target\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if second_id != 0 && !ecs_id_is_wildcard(second_id as ecs_id_t) {
            let mut oneof: ecs_entity_t = flecs_get_oneof(world, first_id);
            if oneof != 0 {
                if !ecs_has_id(
                    world,
                    second_id,
                    ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add(oneof as uint32_t as ecs_id_t),
                ) {
                    let mut second_str: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        second_id,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    let mut oneof_str: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                        world,
                        0 as ecs_entity_t,
                        oneof,
                        b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    let mut id_str: *mut ::core::ffi::c_char = ecs_id_str(
                        world,
                        (*term).id,
                    );
                    flecs_query_validator_error(
                        ctx,
                        b"invalid target '%s' for %s: must be child of '%s'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        second_str,
                        id_str,
                        oneof_str,
                    );
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(second_str as *mut ::core::ffi::c_void);
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(oneof_str as *mut ::core::ffi::c_void);
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(id_str as *mut ::core::ffi::c_void);
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    if (*term).trav != 0 {
        if !ecs_has_id(world, (*term).trav, EcsTraversable as ecs_id_t) {
            let mut r_str: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                (*term).trav,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            flecs_query_validator_error(
                ctx,
                b"cannot traverse non-traversable relationship '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                r_str,
            );
            ecs_os_api
                .free_
                .expect("non-null function pointer")(r_str as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_table_can_isa(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
) -> bool {
    if table.is_null() || (*table).flags & EcsTableHasIsA as ecs_flags32_t == 0 {
        return false_0 != 0;
    }
    return !ecs_table_has_id(world, table, EcsFinal as ecs_id_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_term_finalize(
    mut world: *const ecs_world_t,
    mut term: *mut ecs_term_t,
    mut ctx: *mut ecs_query_validator_ctx_t,
) -> ::core::ffi::c_int {
    (*ctx).term = term;
    let mut src: *mut ecs_term_ref_t = &raw mut (*term).src;
    let mut first: *mut ecs_term_ref_t = &raw mut (*term).first;
    let mut second: *mut ecs_term_ref_t = &raw mut (*term).second;
    let mut second_flags: ecs_flags64_t = ((*second).id as ::core::ffi::c_ulonglong
        & EcsTermRefFlags) as ecs_flags64_t;
    let mut refs: [*mut ecs_term_ref_t; 3] = [src, first, second];
    let mut names: [*const ::core::ffi::c_char; 3] = [
        b"src\0" as *const u8 as *const ::core::ffi::c_char,
        b"first\0" as *const u8 as *const ::core::ffi::c_char,
        b"second\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    let mut i: int32_t = 0 as int32_t;
    while i < 3 as int32_t {
        if !(*refs[i as usize]).name.is_null()
            && (*refs[i as usize]).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags != 0
        {
            flecs_query_validator_error(
                ctx,
                b"%s.name (%s) and %s.id have competing values\0" as *const u8
                    as *const ::core::ffi::c_char,
                names[i as usize],
                (*refs[i as usize]).name,
                names[i as usize],
            );
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    if (*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong && !ecs_term_ref_is_set(second)
    {
        (*second).id = ((*second).id as ::core::ffi::c_ulonglong | EcsIsEntity)
            as ecs_entity_t;
    }
    if (*term).id as ::core::ffi::c_ulonglong & !ECS_ID_FLAGS_MASK != 0 {
        if flecs_term_decode_id(world, term, ctx) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if flecs_term_refs_finalize(world, term, ctx) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut first_id: ecs_entity_t = ((*first).id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    let mut second_id: ecs_entity_t = ((*second).id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    let mut src_id: ecs_entity_t = ((*src).id as ::core::ffi::c_ulonglong
        & !EcsTermRefFlags) as ecs_entity_t;
    if (*first).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 && first_id == EcsAny
    {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint | EcsTermMatchAny)
            as ecs_flags16_t;
    }
    if (*second).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && second_id == EcsAny
    {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint | EcsTermMatchAny)
            as ecs_flags16_t;
    }
    if (*src).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0 && src_id == EcsAny {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint | EcsTermMatchAnySrc)
            as ecs_flags16_t;
    }
    let mut ent_var_mask: ecs_flags64_t = (EcsIsEntity | EcsIsVariable) as ecs_flags64_t;
    if (*src).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == EcsVariable as ::core::ffi::c_ulonglong
        && (*src).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
    {
        (*src).id = ((*first).id as ::core::ffi::c_ulonglong
            | (*src).id as ::core::ffi::c_ulonglong & EcsTermRefFlags) as ecs_entity_t;
        (*src).id &= !ent_var_mask as uint64_t;
        (*src).id |= ((*first).id & ent_var_mask as ecs_entity_t) as uint64_t;
        (*src).name = (*first).name;
    }
    if (*second).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == EcsVariable as ::core::ffi::c_ulonglong
        && (*second).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
    {
        (*second).id = ((*first).id as ::core::ffi::c_ulonglong
            | (*second).id as ::core::ffi::c_ulonglong & EcsTermRefFlags)
            as ecs_entity_t;
        (*second).id &= !ent_var_mask as uint64_t;
        (*second).id |= ((*first).id & ent_var_mask as ecs_entity_t) as uint64_t;
        (*second).name = (*first).name;
    }
    if flecs_term_encode_id(term, ctx) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if (*term).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
        && ((*term).id
            == ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsAny as uint32_t as ecs_id_t)
            || (*term).id
                == ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t))
    {
        if !((*term).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsAny as ::core::ffi::c_ulonglong
            && (*term).src.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0)
        {
            (*term).oper = EcsAnd as ::core::ffi::c_int as int16_t;
            (*term).id = ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as ::core::ffi::c_int as uint32_t as ecs_id_t);
            (*second).id = 0 as ecs_entity_t;
            (*second).id = ((*second).id as ::core::ffi::c_ulonglong
                | (EcsSelf | EcsIsEntity)) as ecs_entity_t;
        }
    }
    if (*term).id
        == ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(0 as ::core::ffi::c_int as uint32_t as ecs_id_t)
    {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint | EcsTermMatchAny)
            as ecs_flags16_t;
    }
    let mut first_entity: ecs_entity_t = 0 as ecs_entity_t;
    if (*first).id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
        first_entity = first_id;
    }
    let mut cr_flags: ecs_flags32_t = 0 as ecs_flags32_t;
    if (*term).id != 0 {
        cr_flags = flecs_component_get_flags(world, (*term).id);
    }
    if src_id != 0 || !(*src).name.is_null() {
        if (*term).src.id as ::core::ffi::c_ulonglong & EcsTraverseFlags == 0 {
            if cr_flags & EcsIdOnInstantiateInherit as ecs_flags32_t != 0 {
                (*term).src.id = ((*term).src.id as ::core::ffi::c_ulonglong
                    | (EcsSelf | EcsUp)) as ecs_entity_t;
                if (*term).trav == 0 {
                    (*term).trav = EcsIsA;
                }
            } else {
                (*term).src.id = ((*term).src.id as ::core::ffi::c_ulonglong | EcsSelf)
                    as ecs_entity_t;
                if (*term).trav != 0 {
                    let mut idstr: *mut ::core::ffi::c_char = ecs_id_str(
                        world,
                        (*term).id,
                    );
                    flecs_query_validator_error(
                        ctx,
                        b"traversal relationship (term::trav) '%s' specified for component '%s' which can't be inherited\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        flecs_errstr(ecs_id_str(world, (*term).trav as ecs_id_t)),
                        idstr,
                    );
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(idstr as *mut ::core::ffi::c_void);
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        if ((*first).id | (*second).id) as ::core::ffi::c_ulonglong
            & (EcsCascade | EcsDesc) != 0
        {
            flecs_query_validator_error(
                ctx,
                b"cascade and desc modifiers are only valid for term.src\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*term).src.id as ::core::ffi::c_ulonglong & EcsDesc != 0
            && (*term).src.id as ::core::ffi::c_ulonglong & EcsCascade == 0
        {
            flecs_query_validator_error(
                ctx,
                b"desc modifier invalid without cascade\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*term).src.id as ::core::ffi::c_ulonglong & EcsCascade != 0 {
            (*term).src.id = ((*term).src.id as ::core::ffi::c_ulonglong | EcsUp)
                as ecs_entity_t;
        }
        if (*src).id as ::core::ffi::c_ulonglong & EcsUp != 0 && (*term).trav == 0 {
            (*term).trav = EcsChildOf;
        }
    }
    if cr_flags & EcsIdOnInstantiateInherit as ecs_flags32_t == 0
        && (*term).trav == EcsIsA
    {
        if (*src).id as ::core::ffi::c_ulonglong & EcsUp != 0 {
            let mut idstr_0: *mut ::core::ffi::c_char = ecs_id_str(world, (*term).id);
            flecs_query_validator_error(
                ctx,
                b"IsA traversal not allowed for '%s' because the component doesn't have the (OnInstantiate, Inherit) trait\0"
                    as *const u8 as *const ::core::ffi::c_char,
                idstr_0,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(idstr_0 as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
    }
    if first_entity != 0 && !ecs_term_match_0(term) {
        let mut first_record: *mut ecs_record_t = flecs_entities_get(
            world,
            first_entity,
        );
        let mut first_table: *mut ecs_table_t = if !first_record.is_null() {
            (*first_record).table
        } else {
            ::core::ptr::null_mut::<ecs_table_t>()
        };
        if !flecs_components_get(
                world,
                ECS_PAIR
                    | (EcsIsA << 32 as ::core::ffi::c_int)
                        .wrapping_add((*first).id as uint32_t as ecs_id_t),
            )
            .is_null() || cr_flags & EcsIdInheritable as ecs_flags32_t != 0
            || flecs_table_can_isa(world, first_table) as ::core::ffi::c_int != 0
        {
            (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint | EcsTermIdInherited)
                as ecs_flags16_t;
        } else if (*first).id as ::core::ffi::c_ulonglong & EcsTermRefFlags
            & EcsTraverseFlags != EcsSelf
        {
            let mut q: *mut ecs_query_impl_t = (*ctx).query as uintptr_t
                as *mut ecs_query_impl_t;
            if !q.is_null() {
                (*q).final_terms
                    |= ((1 as ::core::ffi::c_uint) << (*ctx).term_index)
                        as ecs_flags32_t;
            }
        }
        if !first_table.is_null() {
            if ecs_term_ref_is_set(second) {
                if !(second_flags as ::core::ffi::c_ulonglong & EcsTraverseFlags
                    == EcsSelf)
                {
                    if !((*src).id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
                        && src_id == EcsAny)
                    {
                        if !((*second).id as ::core::ffi::c_ulonglong & EcsIsVariable
                            != 0 && second_id == EcsAny)
                        {
                            if !(second_id == EcsWildcard
                                && (*term).oper as ::core::ffi::c_int
                                    == EcsNot as ::core::ffi::c_int)
                            {
                                if ecs_table_has_id(
                                    world,
                                    first_table,
                                    EcsTransitive as ecs_id_t,
                                ) {
                                    (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint
                                        | EcsTermTransitive) as ecs_flags16_t;
                                }
                                if ecs_table_has_id(
                                    world,
                                    first_table,
                                    EcsReflexive as ecs_id_t,
                                ) {
                                    (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint
                                        | EcsTermReflexive) as ecs_flags16_t;
                                }
                            }
                        }
                    }
                }
            }
            if ecs_table_has_id(world, first_table, EcsDontFragment as ecs_id_t) {
                (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint
                    | EcsTermDontFragment) as ecs_flags16_t;
            }
        }
        if cr_flags & EcsIdCanToggle as ecs_flags32_t != 0 {
            if (*term).src.id as ::core::ffi::c_ulonglong != EcsIsEntity {
                (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint
                    | EcsTermIsToggle) as ecs_flags16_t;
            }
        }
        if FLECS_IDEcsMemberID_ != 0 as ecs_entity_t {
            if first_entity != 0 {
                if ecs_has_id(world, first_entity, FLECS_IDEcsMemberID_ as ecs_id_t) {
                    (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint
                        | EcsTermIsMember) as ecs_flags16_t;
                }
            }
        }
    }
    if (*first).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        == EcsVariable as ::core::ffi::c_ulonglong
    {
        flecs_query_validator_error(
            ctx,
            b"invalid $ for term.first\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*term).oper as ::core::ffi::c_int == EcsAndFrom as ::core::ffi::c_int
        || (*term).oper as ::core::ffi::c_int == EcsOrFrom as ::core::ffi::c_int
        || (*term).oper as ::core::ffi::c_int == EcsNotFrom as ::core::ffi::c_int
    {
        if (*term).inout as ::core::ffi::c_int != EcsInOutDefault as ::core::ffi::c_int
            && (*term).inout as ::core::ffi::c_int != EcsInOutNone as ::core::ffi::c_int
        {
            flecs_query_validator_error(
                ctx,
                b"invalid inout value for AndFrom/OrFrom/NotFrom term\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || (*term).id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
            || ecs_id_is_wildcard((*term).id) as ::core::ffi::c_int != 0
        {
            flecs_query_validator_error(
                ctx,
                b"invalid AndFrom/OrFrom/NotFrom term: id must be a regular entity\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut childof: bool = (*term).id & ECS_PAIR != 0
        && (((*term).id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf;
    if childof as ::core::ffi::c_int != 0
        && (*term).oper as ::core::ffi::c_int == EcsAnd as ::core::ffi::c_int
    {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint
            | EcsTermNonFragmentingChildOf) as ecs_flags16_t;
    }
    let mut table_match: bool = (*term).flags_ as ::core::ffi::c_uint
        & (EcsTermTransitive | EcsTermReflexive | EcsTermIsMember | EcsTermDontFragment)
        == 0
        && !(first_entity == EcsPredEq || first_entity == EcsPredMatch
            || first_entity == EcsPredLookup);
    let mut cacheable_term: bool = table_match as ::core::ffi::c_int != 0
        && (*src).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsThis as ::core::ffi::c_ulonglong
        && (*term).id
            != ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as ::core::ffi::c_int as uint32_t as ecs_id_t);
    let mut trivial_term: bool = table_match as ::core::ffi::c_int != 0
        && (*term).flags_ as ::core::ffi::c_uint & EcsTermIdInherited == 0
        && (*term).oper as ::core::ffi::c_int == EcsAnd as ::core::ffi::c_int
        && (*term).flags_ as ::core::ffi::c_uint & (EcsTermIsOr | EcsTermIsToggle) == 0
        && ecs_term_match_this(term) as ::core::ffi::c_int != 0
        && (*src).id as ::core::ffi::c_ulonglong & EcsSelf != 0
        && ((*term).trav == 0 || (*term).trav == EcsIsA)
        && !(childof as ::core::ffi::c_int != 0 && (*term).id as uint32_t != 0);
    if ecs_id_is_wildcard((*term).id) {
        let mut first_variable: bool = (*first).id as ::core::ffi::c_ulonglong
            & EcsIsVariable != 0 && first_id != EcsWildcard;
        let mut second_variable: bool = (*second).id as ::core::ffi::c_ulonglong
            & EcsIsVariable != 0 && second_id != EcsWildcard;
        let mut dynamic_id: bool = (((*term).id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWildcard
            || first_variable as ::core::ffi::c_int != 0;
        cacheable_term = (cacheable_term as ::core::ffi::c_int
            & (!dynamic_id
                && !(second_variable as ::core::ffi::c_int != 0 && second_id != EcsAny))
                as ::core::ffi::c_int) as bool;
        trivial_term = (trivial_term as ::core::ffi::c_int
            & (!dynamic_id && !second_variable
                && cr_flags & EcsIdExclusive as ecs_flags32_t != 0)
                as ::core::ffi::c_int) as bool;
    }
    if trivial_term as ::core::ffi::c_int != 0 {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_int) as ecs_flags16_t;
    } else {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_int
            & !((1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_int) as ecs_flags16_t
                as ::core::ffi::c_int) as ecs_flags16_t;
    };
    if cacheable_term as ::core::ffi::c_int != 0 {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int) as ecs_flags16_t;
    } else {
        (*term).flags_ = ((*term).flags_ as ::core::ffi::c_int
            & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int) as ecs_flags16_t
                as ::core::ffi::c_int) as ecs_flags16_t;
    };
    if flecs_term_verify(world, term, ctx) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_ref_is_set(mut ref_0: *const ecs_term_ref_t) -> bool {
    return (*ref_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
        != 0 as ::core::ffi::c_ulonglong || !(*ref_0).name.is_null()
        || (*ref_0).id as ::core::ffi::c_ulonglong & EcsIsEntity
            != 0 as ::core::ffi::c_ulonglong;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_is_initialized(mut term: *const ecs_term_t) -> bool {
    return (*term).id != 0 as ecs_id_t
        || ecs_term_ref_is_set(&raw const (*term).first) as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_match_this(mut term: *const ecs_term_t) -> bool {
    return (*term).src.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
        && (*term).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsThis as ::core::ffi::c_ulonglong;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_match_0(mut term: *const ecs_term_t) -> bool {
    return (*term).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags == 0
        && (*term).src.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0;
}
unsafe extern "C" fn flecs_query_or_other_type(
    mut q: *mut ecs_query_t,
    mut t: int32_t,
) -> *mut ecs_term_t {
    let mut term: *mut ecs_term_t = (*q).terms.offset(t as isize) as *mut ecs_term_t;
    let mut first: *mut ecs_term_t = ::core::ptr::null_mut::<ecs_term_t>();
    loop {
        let fresh2 = t;
        t = t - 1;
        if !(fresh2 != 0) {
            break;
        }
        if (*(*q).terms.offset(t as isize)).oper as ::core::ffi::c_int
            != EcsOr as ::core::ffi::c_int
        {
            break;
        }
        first = (*q).terms.offset(t as isize) as *mut ecs_term_t;
    }
    if !first.is_null() {
        let mut world: *mut ecs_world_t = (*q).stage;
        let mut first_type: *const ecs_type_info_t = ecs_get_type_info(
            world,
            (*first).id,
        );
        let mut term_type: *const ecs_type_info_t = ecs_get_type_info(world, (*term).id);
        if first_type == term_type {
            return ::core::ptr::null_mut::<ecs_term_t>();
        }
        return first;
    } else {
        return ::core::ptr::null_mut::<ecs_term_t>()
    };
}
unsafe extern "C" fn flecs_normalize_term_name(mut ref_0: *mut ecs_term_ref_t) {
    if !(*ref_0).name.is_null()
        && *(*ref_0).name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '$' as i32
        && *(*ref_0).name.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0
    {
        if (*ref_0).id as ::core::ffi::c_ulonglong
            & (1 as ::core::ffi::c_ulonglong) << 58 as ::core::ffi::c_int == 0
        {
            ecs_assert_log_(
                7 as int32_t,
                b"ref->id & EcsIsVariable\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                927 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*ref_0).id as ::core::ffi::c_ulonglong
                & (1 as ::core::ffi::c_ulonglong) << 58 as ::core::ffi::c_int != 0
            {} else {
                __assert_fail(
                    b"ref->id & (1llu << 58)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    927 as ::core::ffi::c_uint,
                    b"void flecs_normalize_term_name(ecs_term_ref_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        let mut old: *const ::core::ffi::c_char = (*ref_0).name;
        (*ref_0).name = old.offset(1 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_char;
        if strcmp((*ref_0).name, b"this\0" as *const u8 as *const ::core::ffi::c_char)
            == 0
        {
            (*ref_0).name = ::core::ptr::null::<::core::ffi::c_char>();
            (*ref_0).id |= EcsThis;
        }
    }
}
unsafe extern "C" fn flecs_query_set_self_trivial(mut q: *mut ecs_query_t) {
    let mut self_trivial: bool = (*q).term_count as ::core::ffi::c_int != 0
        && (*q).row_fields == 0
        && (*q).flags
            & (EcsQueryHasPred as ecs_flags32_t | EcsQueryHasScopes as ecs_flags32_t
                | EcsQueryHasRefs as ecs_flags32_t
                | EcsQueryMatchNothing as ecs_flags32_t
                | EcsQueryMatchWildcards as ecs_flags32_t) == 0;
    let mut i: int32_t = 0 as int32_t;
    while self_trivial as ::core::ffi::c_int != 0 && i < (*q).term_count as int32_t {
        let mut term: *const ecs_term_t = (*q).terms.offset(i as isize)
            as *mut ecs_term_t;
        if (*term).oper as ::core::ffi::c_int != EcsAnd as ::core::ffi::c_int
            && (*term).oper as ::core::ffi::c_int != EcsNot as ::core::ffi::c_int
            || (*term).flags_ as ::core::ffi::c_uint
                & (EcsTermIsOr | EcsTermIsToggle | EcsTermDontFragment | EcsTermIsSparse
                    | EcsTermTransitive | EcsTermReflexive | EcsTermIsMember
                    | EcsTermIsScope | EcsTermMatchAny | EcsTermMatchAnySrc) != 0
            || !ecs_term_match_this(term)
            || (*term).src.id as ::core::ffi::c_ulonglong & EcsSelf == 0
            || (*term).trav != 0 && (*term).trav != EcsIsA
            || ecs_id_is_wildcard((*term).id) as ::core::ffi::c_int != 0
            || (*term).id & ECS_PAIR != 0
                && (((*term).id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
                    == EcsChildOf && (*term).id as uint32_t != 0
        {
            self_trivial = false_0 != 0;
        }
        i += 1;
    }
    if self_trivial as ::core::ffi::c_int != 0 {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
}
unsafe extern "C" fn flecs_query_finalize_terms(
    mut world: *mut ecs_world_t,
    mut q: *mut ecs_query_t,
    mut desc: *const ecs_query_desc_t,
) -> ::core::ffi::c_int {
    let mut i: int8_t = 0;
    let mut term_count: int8_t = (*q).term_count;
    let mut field_count: int8_t = 0 as int8_t;
    let mut terms: *mut ecs_term_t = (*q).terms;
    let mut scope_nesting: int32_t = 0 as int32_t;
    let mut cacheable_terms: int32_t = 0 as int32_t;
    let mut cond_set: bool = false_0 != 0;
    let mut ctx: ecs_query_validator_ctx_t = ecs_query_validator_ctx_t {
        world: ::core::ptr::null::<ecs_world_t>(),
        desc: ::core::ptr::null::<ecs_query_desc_t>(),
        query: ::core::ptr::null_mut::<ecs_query_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        term_index: 0,
    };
    ctx.world = world;
    ctx.query = q;
    ctx.desc = desc;
    (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryMatchOnlyThis)
        as ecs_flags32_t;
    i = 0 as int8_t;
    while (i as ::core::ffi::c_int) < term_count as ::core::ffi::c_int {
        let mut term: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        if (*term).oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int {
            (*term).flags_ = ((*term).flags_ as ::core::ffi::c_uint | EcsTermIsOr)
                as ecs_flags16_t;
            if i as ::core::ffi::c_int
                != term_count as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            {
                let ref mut fresh0 = (*term.offset(1 as ::core::ffi::c_int as isize))
                    .flags_;
                *fresh0 = (*fresh0 as ::core::ffi::c_uint | EcsTermIsOr)
                    as ecs_flags16_t;
            }
        }
        i += 1;
    }
    let mut cacheable: bool = true_0 != 0;
    let mut match_nothing: bool = true_0 != 0;
    let mut has_childof: bool = false_0 != 0;
    i = 0 as int8_t;
    while (i as ::core::ffi::c_int) < term_count as ::core::ffi::c_int {
        let mut term_0: *mut ecs_term_t = terms.offset(i as isize) as *mut ecs_term_t;
        let mut prev_is_or: bool = i as ::core::ffi::c_int != 0
            && (*term_0.offset(-(1 as ::core::ffi::c_int) as isize)).oper
                as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int;
        let mut nodata_term: bool = false_0 != 0;
        let mut default_src: bool = (*term_0).src.id == 0 as ecs_entity_t
            && (*term_0).src.name.is_null();
        ctx.term_index = i as int32_t;
        if flecs_term_finalize(world, term_0, &raw mut ctx) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        let mut is_sparse: bool = false_0 != 0;
        let mut cr: *mut ecs_component_record_t = flecs_components_get(
            world,
            (*term_0).id,
        );
        let mut cr_flags: ecs_flags32_t = 0 as ecs_flags32_t;
        if !cr.is_null() {
            cr_flags = (*cr).flags;
        } else if (*term_0).id != 0 {
            cr_flags = flecs_component_get_flags(world, (*term_0).id);
        }
        if cr_flags & EcsIdSparse as ecs_flags32_t != 0 {
            is_sparse = true_0 != 0;
        }
        if cr_flags & EcsIdSingleton as ecs_flags32_t != 0
            && default_src as ::core::ffi::c_int != 0
        {
            (*term_0).src.id = ((*term_0).first.id as ::core::ffi::c_ulonglong | EcsSelf
                | EcsIsEntity) as ecs_entity_t;
        }
        if prev_is_or as ::core::ffi::c_int != 0
            && !flecs_term_ref_same(
                &raw mut (*term_0.offset(-(1 as ::core::ffi::c_int) as isize)).src,
                &raw mut (*term_0).src,
                true_0 != 0,
            )
        {
            flecs_query_validator_error(
                &raw mut ctx,
                b"terms in an OR chain must have the same source\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIdInherited != 0 {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint
                | EcsQueryHasComponentInheritance) as ecs_flags32_t;
        }
        if (*term_0).flags_ as ::core::ffi::c_uint & EcsTermNonFragmentingChildOf != 0 {
            if i == 0 {
                (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int)
                        as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
            }
            if (*term_0).id as uint32_t as ecs_entity_t != EcsAny {
                has_childof = true_0 != 0;
            }
        }
        if (*term_0).trav == EcsChildOf
            && ((*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsOr != 0
                || (*term_0).oper as ::core::ffi::c_int == EcsAnd as ::core::ffi::c_int
                || (*term_0).oper as ::core::ffi::c_int
                    == EcsOptional as ::core::ffi::c_int
                || (*term_0).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int)
        {
            has_childof = true_0 != 0;
        }
        if (*term_0).src.id as ::core::ffi::c_ulonglong != EcsIsEntity {
            match_nothing = false_0 != 0;
        }
        if scope_nesting != 0 {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int)
                    as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
        }
        if (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsCacheable != 0 {
            if prev_is_or as ::core::ffi::c_int != 0
                && (*term_0.offset(-(1 as ::core::ffi::c_int) as isize)).flags_
                    as ::core::ffi::c_uint & EcsTermIsCacheable == 0
            {
                (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int)
                        as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
            }
            if (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsToggle != 0 {
                cacheable = false_0 != 0;
            }
        } else if prev_is_or {
            let mut j: int32_t = i as int32_t - 1 as int32_t;
            while j >= 0 as int32_t
                && (*terms.offset(j as isize)).oper as ::core::ffi::c_int
                    == EcsOr as ::core::ffi::c_int
            {
                let ref mut fresh1 = (*terms.offset(j as isize)).flags_;
                *fresh1 = (*fresh1 as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int)
                        as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
                j -= 1;
            }
        }
        if !prev_is_or {
            field_count += 1;
        }
        (*term_0).field_index = flecs_ito_(
            ::core::mem::size_of::<int8_t>() as size_t,
            flecs_signed_int8_t__ != 0,
            (field_count as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                < 0 as ::core::ffi::c_int,
            (field_count as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as uint64_t,
            b"illegal conversion from value (field_count - 1) to type int8_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int8_t;
        if ecs_id_is_wildcard((*term_0).id) {
            if (*term_0).oper as ::core::ffi::c_int != EcsNot as ::core::ffi::c_int
                || ecs_id_is_any((*term_0).id) as ::core::ffi::c_int != 0
            {
                (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryMatchWildcards)
                    as ecs_flags32_t;
            }
        } else if (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsOr == 0 {
            (*q).static_id_fields
                |= ((1 as ::core::ffi::c_uint)
                    << (*term_0).field_index as ::core::ffi::c_int) as ecs_flags32_t;
        }
        if (*term_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsPrefab as ::core::ffi::c_ulonglong
        {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint
                | (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint)
                as ecs_flags32_t;
        }
        if (*term_0).id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            == EcsDisabled as ::core::ffi::c_ulonglong
            && (*term_0).src.id as ::core::ffi::c_ulonglong & EcsSelf != 0
        {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint
                | (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_uint)
                as ecs_flags32_t;
        }
        if (*term_0).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
            && (*term_0).inout as ::core::ffi::c_int
                == EcsInOutDefault as ::core::ffi::c_int
        {
            (*term_0).inout = EcsInOutNone as ::core::ffi::c_int as int16_t;
        }
        if (*term_0).id == EcsWildcard
            || (*term_0).id
                == ECS_PAIR
                    | (EcsWildcard << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
        {
            if (*term_0).inout as ::core::ffi::c_int
                == EcsInOutDefault as ::core::ffi::c_int
            {
                (*term_0).inout = EcsInOutNone as ::core::ffi::c_int as int16_t;
            }
        }
        let mut ti: *const ecs_type_info_t = if !cr.is_null() {
            (*cr).type_info
        } else {
            ecs_get_type_info(world, (*term_0).id)
        };
        let mut other_type: bool = false_0 != 0;
        if (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsOr != 0 {
            other_type = !flecs_query_or_other_type(q, i as int32_t).is_null();
        }
        let mut field: int32_t = (*term_0).field_index as int32_t;
        *(*q).ids.offset(field as isize) = if other_type as ::core::ffi::c_int != 0 {
            0 as ecs_id_t
        } else {
            (*term_0).id
        };
        if other_type {
            *(*q).sizes.offset(field as isize) = 0 as ::core::ffi::c_int as int32_t;
        } else if !ti.is_null()
            && (cr.is_null()
                || !((*cr).id & ECS_PAIR != 0
                    && (((*cr).id as ::core::ffi::c_ulonglong
                        & !((0xff as ::core::ffi::c_ulonglong)
                            << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                        as uint32_t as ecs_entity_t == EcsWildcard))
        {
            *(*q).sizes.offset(field as isize) = (*ti).size as int32_t;
            *(*q).ids.offset(field as isize) = if !cr.is_null() {
                (*cr).id
            } else {
                (*term_0).id
            };
        }
        nodata_term = (*term_0).src.id as ::core::ffi::c_ulonglong == EcsIsEntity
            || (*term_0).inout as ::core::ffi::c_int
                == EcsInOutNone as ::core::ffi::c_int || ti.is_null()
            || (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsMember != 0
            || scope_nesting != 0;
        if !nodata_term
            && (*term_0).inout as ::core::ffi::c_int != EcsIn as ::core::ffi::c_int
            && (*term_0).inout as ::core::ffi::c_int
                != EcsInOutNone as ::core::ffi::c_int
        {
            if ecs_term_match_this(term_0) as ::core::ffi::c_int != 0
                || (*term_0).inout as ::core::ffi::c_int
                    != EcsInOutDefault as ::core::ffi::c_int
            {
                (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryHasOutTerms)
                    as ecs_flags32_t;
            }
            let mut match_non_this: bool = !ecs_term_match_this(term_0)
                || (*term_0).src.id as ::core::ffi::c_ulonglong & EcsUp != 0;
            if match_non_this as ::core::ffi::c_int != 0
                && (*term_0).inout as ::core::ffi::c_int
                    != EcsInOutDefault as ::core::ffi::c_int
            {
                (*q).flags = ((*q).flags as ::core::ffi::c_uint
                    | EcsQueryHasNonThisOutTerms) as ecs_flags32_t;
            }
        }
        if !nodata_term && (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsOr != 0 {
            nodata_term = other_type;
            (*q).data_fields
                &= !((1 as ::core::ffi::c_ulonglong) << field) as ecs_flags32_t;
        }
        if (*term_0).flags_ as ::core::ffi::c_uint & EcsTermIsMember != 0 {
            nodata_term = false_0 != 0;
        }
        if !nodata_term
            && (*term_0).oper as ::core::ffi::c_int != EcsNot as ::core::ffi::c_int
        {
            (*q).data_fields
                |= ((1 as ::core::ffi::c_uint)
                    << (*term_0).field_index as ::core::ffi::c_int) as ecs_flags32_t;
            if (*term_0).inout as ::core::ffi::c_int != EcsIn as ::core::ffi::c_int {
                (*q).write_fields
                    |= ((1 as ::core::ffi::c_uint)
                        << (*term_0).field_index as ::core::ffi::c_int) as ecs_flags32_t;
            }
            if (*term_0).inout as ::core::ffi::c_int != EcsOut as ::core::ffi::c_int {
                (*q).read_fields
                    |= ((1 as ::core::ffi::c_uint)
                        << (*term_0).field_index as ::core::ffi::c_int) as ecs_flags32_t;
            }
            if (*term_0).inout as ::core::ffi::c_int
                == EcsInOutDefault as ::core::ffi::c_int
            {
                (*q).shared_readonly_fields
                    |= ((1 as ::core::ffi::c_uint)
                        << (*term_0).field_index as ::core::ffi::c_int) as ecs_flags32_t;
            }
        }
        if cr_flags & EcsIdSingleton as ecs_flags32_t != 0
            && default_src as ::core::ffi::c_int != 0
        {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_int)
                    as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int)
                    as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
        }
        if (*term_0).src.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0 {
            if (*term_0).id < FLECS_HI_COMPONENT_ID as ecs_id_t {
                (*world).non_trivial_set[(*term_0).id as usize] = true_0 as ecs_flags8_t;
            }
        }
        if ecs_term_match_this(term_0) {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint
                | (1 as ::core::ffi::c_uint) << 11 as ::core::ffi::c_uint)
                as ecs_flags32_t;
        } else {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint
                & !((1 as ::core::ffi::c_uint) << 12 as ::core::ffi::c_uint))
                as ecs_flags32_t;
        }
        if (*term_0).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags != 0
            && (*term_0).src.id as ::core::ffi::c_ulonglong & EcsIsEntity != 0
        {
            (*q).fixed_fields
                |= ((1 as ::core::ffi::c_uint)
                    << (*term_0).field_index as ::core::ffi::c_int) as ecs_flags32_t;
        }
        if (*term_0).src.id as ::core::ffi::c_ulonglong & EcsIsVariable != 0
            && (*term_0).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                != EcsThis as ::core::ffi::c_ulonglong
        {
            (*q).var_fields
                |= ((1 as ::core::ffi::c_uint)
                    << (*term_0).field_index as ::core::ffi::c_int) as ecs_flags32_t;
        }
        if prev_is_or {
            if (*term_0.offset(-(1 as ::core::ffi::c_int) as isize)).src.id
                as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                != (*term_0).src.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
            {
                flecs_query_validator_error(
                    &raw mut ctx,
                    b"mismatching sources in OR expression (all terms in OR expression must have the same source)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*term_0).oper as ::core::ffi::c_int != EcsOr as ::core::ffi::c_int
                && (*term_0).oper as ::core::ffi::c_int != EcsAnd as ::core::ffi::c_int
            {
                flecs_query_validator_error(
                    &raw mut ctx,
                    b"term after OR expression cannot use operators\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if is_sparse {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                | EcsTermIsSparse) as ecs_flags16_t;
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_int)
                    as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int)
                    as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
            if !nodata_term {
                (*q).row_fields
                    |= flecs_ito_(
                        ::core::mem::size_of::<uint32_t>() as size_t,
                        flecs_signed_uint32_t__ != 0,
                        false_0 != 0,
                        ((1 as ::core::ffi::c_ulonglong)
                            << (*term_0).field_index as ::core::ffi::c_int) as uint64_t,
                        b"illegal conversion from value (1llu << term->field_index) to type uint32_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as uint32_t;
            }
        }
        if (*term_0).oper as ::core::ffi::c_int == EcsOptional as ::core::ffi::c_int
            || (*term_0).oper as ::core::ffi::c_int == EcsNot as ::core::ffi::c_int
        {
            cond_set = true_0 != 0;
        }
        let mut first_id: ecs_entity_t = ((*term_0).first.id as ::core::ffi::c_ulonglong
            & !EcsTermRefFlags) as ecs_entity_t;
        if first_id == EcsPredEq || first_id == EcsPredMatch || first_id == EcsPredLookup
        {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryHasPred)
                as ecs_flags32_t;
            (*term_0).src.id = ((*term_0).src.id as ::core::ffi::c_ulonglong
                & !EcsTraverseFlags | EcsSelf) as ecs_entity_t;
            (*term_0).inout = EcsInOutNone as ::core::ffi::c_int as int16_t;
        } else if !ecs_term_match_0(term_0)
            && (*term_0).oper as ::core::ffi::c_int != EcsNot as ::core::ffi::c_int
            && (*term_0).oper as ::core::ffi::c_int != EcsNotFrom as ::core::ffi::c_int
        {
            (*q).set_fields
                |= ((1 as ::core::ffi::c_uint)
                    << (*term_0).field_index as ::core::ffi::c_int) as ecs_flags32_t;
        }
        if first_id == EcsScopeOpen {
            if (*term_0).oper as ::core::ffi::c_int != EcsAnd as ::core::ffi::c_int
                && (*term_0).oper as ::core::ffi::c_int != EcsNot as ::core::ffi::c_int
            {
                flecs_query_validator_error(
                    &raw mut ctx,
                    b"invalid operator for scope\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryHasScopes)
                as ecs_flags32_t;
            scope_nesting += 1;
            if scope_nesting >= FLECS_QUERY_SCOPE_NESTING_MAX as int32_t {
                flecs_query_validator_error(
                    &raw mut ctx,
                    b"query has too many nested scopes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if scope_nesting != 0 {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint | EcsTermIsScope)
                as ecs_flags16_t;
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_int)
                    as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int)
                    as ecs_flags16_t as ::core::ffi::c_int) as ecs_flags16_t;
        }
        if first_id == EcsScopeClose {
            if i as ::core::ffi::c_int != 0
                && (*terms
                    .offset(
                        (i as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize,
                    ))
                    .first
                    .id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                    == EcsScopeOpen as ::core::ffi::c_ulonglong
            {
                flecs_query_validator_error(
                    &raw mut ctx,
                    b"invalid empty scope\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryHasScopes)
                as ecs_flags32_t;
            scope_nesting -= 1;
        }
        if scope_nesting < 0 as int32_t {
            flecs_query_validator_error(
                &raw mut ctx,
                b"'}' without matching '{'\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    if scope_nesting != 0 as int32_t {
        flecs_query_validator_error(
            &raw mut ctx,
            b"missing '}'\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if term_count as ::core::ffi::c_int != 0
        && (*terms
            .offset(
                (term_count as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize,
            ))
            .oper as ::core::ffi::c_int == EcsOr as ::core::ffi::c_int
    {
        flecs_query_validator_error(
            &raw mut ctx,
            b"last term of query can't have OR operator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut cascade_count: int8_t = 0 as int8_t;
    i = 0 as int8_t;
    while (i as ::core::ffi::c_int) < term_count as ::core::ffi::c_int {
        if (*terms.offset(i as isize)).src.id as ::core::ffi::c_ulonglong & EcsCascade
            != 0
        {
            cascade_count += 1;
            if (*terms.offset(i as isize)).flags_ as ::core::ffi::c_uint & EcsTermIsOr
                != 0
            {
                flecs_query_validator_error(
                    &raw mut ctx,
                    b"cascade term cannot be part of an OR chain\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        i += 1;
    }
    if cascade_count as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        flecs_query_validator_error(
            &raw mut ctx,
            b"query can only have one cascade term\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*q).field_count = flecs_ito_(
        ::core::mem::size_of::<int8_t>() as size_t,
        flecs_signed_int8_t__ != 0,
        (field_count as ::core::ffi::c_int) < 0 as ::core::ffi::c_int,
        field_count as uint64_t,
        b"illegal conversion from value (field_count) to type int8_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int8_t;
    let mut is_trivial: bool = term_count as ::core::ffi::c_int
        != 0 as ::core::ffi::c_int;
    let mut match_only_self: bool = true_0 != 0;
    if field_count != 0 {
        i = 0 as int8_t;
        while (i as ::core::ffi::c_int) < term_count as ::core::ffi::c_int {
            let mut term_1: *mut ecs_term_t = terms.offset(i as isize)
                as *mut ecs_term_t;
            cacheable_terms = (cacheable_terms as ::core::ffi::c_int
                + ((*term_1).flags_ as ::core::ffi::c_uint & EcsTermIsCacheable
                    != 0 as ::core::ffi::c_uint) as ::core::ffi::c_int) as int32_t;
            match_only_self = (match_only_self as ::core::ffi::c_int
                & ((*term_1).src.id as ::core::ffi::c_ulonglong & EcsUp == 0)
                    as ::core::ffi::c_int) as bool;
            is_trivial = (is_trivial as ::core::ffi::c_int
                & ((*term_1).flags_ as ::core::ffi::c_uint & EcsTermIsTrivial
                    != 0 as ::core::ffi::c_uint) as ::core::ffi::c_int) as bool;
            if (*term_1).first.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                == EcsChildOf as ::core::ffi::c_ulonglong
                && (*term_1).second.id as ::core::ffi::c_ulonglong & !EcsTermRefFlags
                    != 0 as ::core::ffi::c_ulonglong
            {
                is_trivial = false_0 != 0;
            }
            if (*term_1).flags_ as ::core::ffi::c_uint & EcsTermIsTrivial != 0
                && (*term_1).src.id as ::core::ffi::c_ulonglong & EcsTraverseFlags
                    == EcsSelf && !ecs_id_is_wildcard((*term_1).id)
            {
                (*q).bloom_filter = flecs_table_bloom_filter_add(
                    (*q).bloom_filter,
                    (*term_1).id as uint64_t,
                );
            }
            if !ecs_term_match_0(term_1) {
                flecs_component_lock(world, (*term_1).id);
            }
            i += 1;
        }
    }
    if cond_set as ::core::ffi::c_int != 0 {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
    if (*q).flags & EcsQueryMatchOnlyThis as ecs_flags32_t != 0
        && (*q).flags
            & (EcsQueryHasPred as ecs_flags32_t | EcsQueryMatchDisabled as ecs_flags32_t
                | EcsQueryMatchPrefab as ecs_flags32_t) == 0
    {
        if match_only_self as ::core::ffi::c_int != 0 {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint
                | (1 as ::core::ffi::c_uint) << 13 as ::core::ffi::c_uint)
                as ecs_flags32_t;
        } else {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint
                & !((1 as ::core::ffi::c_uint) << 13 as ::core::ffi::c_uint))
                as ecs_flags32_t;
        };
        if is_trivial {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryIsTrivial)
                as ecs_flags32_t;
        }
    }
    if cacheable_terms != 0 as int32_t {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
    if cacheable as ::core::ffi::c_int != 0 && cacheable_terms == term_count as int32_t
        && (*desc).order_by_callback.is_none() && !has_childof
    {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
    if has_childof as ::core::ffi::c_int != 0 {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
    if match_nothing as ::core::ffi::c_int != 0 {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 15 as ::core::ffi::c_uint) as ecs_flags32_t;
    } else {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 15 as ::core::ffi::c_uint))
            as ecs_flags32_t;
    };
    flecs_query_set_self_trivial(q);
    i = 0 as int8_t;
    while (i as ::core::ffi::c_int) < (*q).term_count as ::core::ffi::c_int {
        let mut term_2: *mut ecs_term_t = (*q).terms.offset(i as isize)
            as *mut ecs_term_t;
        flecs_normalize_term_name(&raw mut (*term_2).first);
        flecs_normalize_term_name(&raw mut (*term_2).second);
        flecs_normalize_term_name(&raw mut (*term_2).src);
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_query_query_populate_terms(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut q: *mut ecs_query_t,
    mut desc: *const ecs_query_desc_t,
) -> ::core::ffi::c_int {
    let mut i: int32_t = 0;
    let mut term_count: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < FLECS_TERM_COUNT_MAX as int32_t {
        if !ecs_term_is_initialized(
            (&raw const (*desc).terms as *const ecs_term_t).offset(i as isize)
                as *const ecs_term_t,
        ) {
            break;
        }
        term_count += 1;
        i += 1;
    }
    if term_count != 0 {
        memcpy(
            (*q).terms as *mut ::core::ffi::c_void,
            &raw const (*desc).terms as *const ecs_term_t as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_term_t>() as ecs_size_t as size_t)
                .wrapping_mul(term_count as size_t),
        );
    }
    let mut expr: *const ::core::ffi::c_char = (*desc).expr;
    if !expr.is_null()
        && *expr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
    {
        let mut name: *const ::core::ffi::c_char = if (*desc).entity != 0 {
            ecs_get_name(world, (*desc).entity)
        } else {
            ::core::ptr::null::<::core::ffi::c_char>()
        };
        let mut token_buffer_size: ecs_size_t = strlen(expr) as ecs_size_t
            * 2 as ecs_size_t + 1 as ecs_size_t;
        let mut token_buffer: *mut ::core::ffi::c_char = flecs_balloc(
            flecs_allocator_get(
                &raw mut (*(*(q as uintptr_t as *mut ecs_query_impl_t)).stage).allocator,
                token_buffer_size,
            ),
        ) as *mut ::core::ffi::c_char;
        if flecs_terms_parse(
            world,
            name,
            expr,
            token_buffer,
            (*q).terms.offset(term_count as isize) as *mut ecs_term_t,
            &raw mut term_count,
        ) != 0
        {
            flecs_bfree(
                if !token_buffer.is_null() {
                    flecs_allocator_get(&raw mut (*stage).allocator, token_buffer_size)
                } else {
                    ::core::ptr::null_mut::<ecs_block_allocator_t>()
                },
                token_buffer as *mut ::core::ffi::c_void,
            );
            return -(1 as ::core::ffi::c_int);
        } else {
            let ref mut fresh3 = (*(q as uintptr_t as *mut ecs_query_impl_t)).tokens;
            *fresh3 = token_buffer;
            (*(q as uintptr_t as *mut ecs_query_impl_t)).tokens_len = token_buffer_size
                as int32_t;
        }
    }
    (*q).term_count = flecs_ito_(
        ::core::mem::size_of::<int8_t>() as size_t,
        flecs_signed_int8_t__ != 0,
        term_count < 0 as int32_t,
        term_count as uint64_t,
        b"illegal conversion from value (term_count) to type int8_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int8_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_finalize_simple(
    mut world: *mut ecs_world_t,
    mut q: *mut ecs_query_t,
    mut desc: *const ecs_query_desc_t,
) -> bool {
    if (*q).terms.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"q->terms != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1470 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*q).terms.is_null() {} else {
            __assert_fail(
                b"q->terms != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1470 as ::core::ffi::c_uint,
                b"_Bool flecs_query_finalize_simple(ecs_world_t *, ecs_query_t *, const ecs_query_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*q).sizes.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"q->sizes != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1471 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*q).sizes.is_null() {} else {
            __assert_fail(
                b"q->sizes != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1471 as ::core::ffi::c_uint,
                b"_Bool flecs_query_finalize_simple(ecs_world_t *, ecs_query_t *, const ecs_query_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*q).ids.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"q->ids != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1472 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(*q).ids.is_null() {} else {
            __assert_fail(
                b"q->ids != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1472 as ::core::ffi::c_uint,
                b"_Bool flecs_query_finalize_simple(ecs_world_t *, ecs_query_t *, const ecs_query_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*desc).expr.is_null() {
        return false_0 != 0;
    }
    if (*desc).order_by_callback.is_some() || (*desc).group_by_callback.is_some() {
        return false_0 != 0;
    }
    let mut i: int8_t = 0;
    let mut term_count: int8_t = 0;
    i = 0 as int8_t;
    while (i as ::core::ffi::c_int) < FLECS_TERM_COUNT_MAX {
        let mut term: *const ecs_term_t = (&raw const (*desc).terms as *const ecs_term_t)
            .offset(i as isize) as *const ecs_term_t;
        if !ecs_term_is_initialized(
            (&raw const (*desc).terms as *const ecs_term_t).offset(i as isize)
                as *const ecs_term_t,
        ) {
            break;
        }
        let mut id: ecs_id_t = (*term).id;
        if ecs_id_is_wildcard(id) {
            return false_0 != 0;
        }
        if id == EcsThis
            || ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsThis
            || id as uint32_t as ecs_entity_t == EcsThis
        {
            return false_0 != 0;
        }
        if id == EcsVariable
            || ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsVariable
            || id as uint32_t as ecs_entity_t == EcsVariable
        {
            return false_0 != 0;
        }
        if id == EcsPrefab {
            return false_0 != 0;
        }
        if id == EcsDisabled {
            return false_0 != 0;
        }
        let mut component: ecs_entity_t = (id as ::core::ffi::c_ulonglong
            & ECS_COMPONENT_MASK) as ecs_entity_t;
        if component != 0
            && !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_PAIR as ::core::ffi::c_ulonglong
                || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
            && ecs_is_alive(world, component) as ::core::ffi::c_int != 0
            && ecs_has_id(world, component, EcsRelationship as ecs_id_t)
                as ::core::ffi::c_int != 0
        {
            return false_0 != 0;
        }
        if (*term).src.id != 0 as ecs_entity_t
            && (*term).src.id as ::core::ffi::c_ulonglong != EcsSelf
            && (*term).src.id as ::core::ffi::c_ulonglong
                != EcsThis as ::core::ffi::c_ulonglong | EcsSelf | EcsIsVariable
        {
            return false_0 != 0;
        }
        if (*term).first.id != 0 as ecs_entity_t
            && (*term).first.id as ::core::ffi::c_ulonglong
                != (*term).id as ::core::ffi::c_ulonglong | EcsSelf | EcsIsEntity
        {
            return false_0 != 0;
        }
        if (*term).second.id != 0 || (*term).trav != 0
            || (*term).inout as ::core::ffi::c_int != 0
            || (*term).oper as ::core::ffi::c_int != 0
        {
            return false_0 != 0;
        }
        if !(*term).src.name.is_null() || !(*term).first.name.is_null()
            || !(*term).second.name.is_null()
        {
            return false_0 != 0;
        }
        i += 1;
    }
    if i == 0 {
        return false_0 != 0;
    }
    term_count = i;
    memcpy(
        (*q).terms as *mut ::core::ffi::c_void,
        &raw const (*desc).terms as *const ecs_term_t as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_term_t>() as ecs_size_t as size_t)
            .wrapping_mul(term_count as size_t),
    );
    (*q).write_fields = (UINT32_MAX
        >> 32 as ::core::ffi::c_int - term_count as ::core::ffi::c_int) as ecs_flags32_t;
    let mut has_this: bool = false_0 != 0;
    let mut has_only_this: bool = true_0 != 0;
    let mut cacheable_count: int8_t = 0 as int8_t;
    let mut trivial_count: int8_t = 0 as int8_t;
    let mut up_count: int8_t = 0 as int8_t;
    let mut inherited_count: int8_t = 0 as int8_t;
    i = 0 as int8_t;
    while (i as ::core::ffi::c_int) < term_count as ::core::ffi::c_int {
        let mut term_0: *mut ecs_term_t = (*q).terms.offset(i as isize)
            as *mut ecs_term_t;
        let mut id_0: ecs_id_t = (*term_0).id;
        let mut first: ecs_entity_t = id_0 as ecs_entity_t;
        if id_0 as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id_0 as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            let mut second: ecs_entity_t = flecs_entity_index_get_alive(
                &raw mut (*world).store.entity_index,
                id_0 as uint32_t as uint64_t,
            ) as ecs_entity_t;
            first = flecs_entity_index_get_alive(
                &raw mut (*world).store.entity_index,
                ((id_0 as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as uint64_t,
            ) as ecs_entity_t;
            (*term_0).second.id = (second as ::core::ffi::c_ulonglong | EcsIsEntity
                | EcsSelf) as ecs_entity_t;
        }
        let mut is_self: bool = (*term_0).src.id as ::core::ffi::c_ulonglong & EcsSelf
            != 0 as ::core::ffi::c_ulonglong;
        let mut default_src: bool = (*term_0).src.id == 0 as ecs_entity_t;
        (*term_0).field_index = i;
        (*term_0).first.id = (first as ::core::ffi::c_ulonglong | EcsIsEntity | EcsSelf)
            as ecs_entity_t;
        (*term_0).src.id = (EcsThis as ::core::ffi::c_ulonglong | EcsIsVariable
            | EcsSelf) as ecs_entity_t;
        *(*q).ids.offset(i as isize) = id_0;
        let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
            ecs_component_record_t,
        >();
        cr = flecs_components_get(world, id_0);
        let mut type_info: *const ecs_type_info_t = ::core::ptr::null::<
            ecs_type_info_t,
        >();
        let mut cr_flags: ecs_flags32_t = 0 as ecs_flags32_t;
        if !cr.is_null() {
            cr_flags = (*cr).flags;
            type_info = (*cr).type_info;
        } else {
            cr_flags = flecs_component_get_flags(world, id_0);
            type_info = flecs_determine_type_info_for_component(world, id_0);
        }
        let mut cacheable: bool = true_0 != 0;
        let mut trivial: bool = true_0 != 0;
        if !type_info.is_null() {
            *(*q).sizes.offset(i as isize) = (*type_info).size as int32_t;
            (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryHasOutTerms)
                as ecs_flags32_t;
            (*q).data_fields
                |= ((1 as ::core::ffi::c_ulonglong) << i as ::core::ffi::c_int)
                    as ecs_flags32_t;
        }
        if !is_self && cr_flags & EcsIdOnInstantiateInherit as ecs_flags32_t != 0 {
            (*term_0).src.id = ((*term_0).src.id as ::core::ffi::c_ulonglong | EcsUp)
                as ecs_entity_t;
            (*term_0).trav = EcsIsA;
            up_count += 1;
        }
        if cr_flags & EcsIdCanToggle as ecs_flags32_t != 0 {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                | EcsTermIsToggle) as ecs_flags16_t;
            trivial = false_0 != 0;
        }
        if cr_flags & EcsIdDontFragment as ecs_flags32_t != 0 {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                | EcsTermDontFragment) as ecs_flags16_t;
            trivial = false_0 != 0;
        }
        if cr_flags & EcsIdSparse as ecs_flags32_t != 0 {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                | EcsTermIsSparse) as ecs_flags16_t;
            cacheable = false_0 != 0;
            trivial = false_0 != 0;
            (*q).row_fields
                |= flecs_ito_(
                    ::core::mem::size_of::<uint32_t>() as size_t,
                    flecs_signed_uint32_t__ != 0,
                    false_0 != 0,
                    ((1 as ::core::ffi::c_ulonglong) << i as ::core::ffi::c_int)
                        as uint64_t,
                    b"illegal conversion from value (1llu << i) to type uint32_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as uint32_t;
        }
        if cr_flags & EcsIdSingleton as ecs_flags32_t != 0 {
            if default_src {
                (*term_0).src.id = ((*term_0).first.id as ::core::ffi::c_ulonglong
                    | EcsSelf | EcsIsEntity) as ecs_entity_t;
                has_only_this = false_0 != 0;
                cacheable = false_0 != 0;
                trivial = false_0 != 0;
            }
        } else {
            has_this = true_0 != 0;
        }
        if id_0 as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id_0 as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            if first == EcsChildOf {
                if (*term_0).oper as ::core::ffi::c_int == EcsAnd as ::core::ffi::c_int {
                    (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                        | EcsTermNonFragmentingChildOf) as ecs_flags16_t;
                }
                let mut second_0: ecs_entity_t = id_0 as uint32_t as ecs_entity_t;
                if second_0 != 0 {
                    trivial = false_0 != 0;
                    if id_0 as uint32_t as ecs_entity_t != EcsAny {
                        if i == 0 {
                            cacheable = false_0 != 0;
                        }
                    }
                }
            }
            if ecs_has_id(world, first, EcsTransitive as ecs_id_t) {
                (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                    | EcsTermTransitive) as ecs_flags16_t;
                trivial = false_0 != 0;
                cacheable = false_0 != 0;
            }
            if ecs_has_id(world, first, EcsReflexive as ecs_id_t) {
                (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                    | EcsTermReflexive) as ecs_flags16_t;
                trivial = false_0 != 0;
                cacheable = false_0 != 0;
            }
        }
        let mut first_r: *mut ecs_record_t = flecs_entities_get(world, first);
        if !flecs_components_get(
                world,
                ECS_PAIR
                    | (EcsIsA << 32 as ::core::ffi::c_int)
                        .wrapping_add(first as uint32_t as ecs_id_t),
            )
            .is_null() || cr_flags & EcsIdInheritable as ecs_flags32_t != 0
            || flecs_table_can_isa(
                world,
                (if !first_r.is_null() {
                    (*first_r).table
                } else {
                    ::core::ptr::null_mut::<ecs_table_t>()
                }),
            ) as ::core::ffi::c_int != 0
        {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                | EcsTermIdInherited) as ecs_flags16_t;
            (*q).flags = ((*q).flags as ::core::ffi::c_uint
                | EcsQueryHasComponentInheritance) as ecs_flags32_t;
            trivial = false_0 != 0;
            inherited_count += 1;
        }
        if cacheable {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                | EcsTermIsCacheable) as ecs_flags16_t;
            cacheable_count += 1;
        }
        if trivial {
            (*term_0).flags_ = ((*term_0).flags_ as ::core::ffi::c_uint
                | EcsTermIsTrivial) as ecs_flags16_t;
            trivial_count += 1;
            if (*term_0).src.id as ::core::ffi::c_ulonglong & EcsTraverseFlags == EcsSelf
            {
                (*q).bloom_filter = flecs_table_bloom_filter_add(
                    (*q).bloom_filter,
                    id_0 as uint64_t,
                );
            }
        }
        flecs_component_lock(world, id_0);
        i += 1;
    }
    (*q).term_count = term_count;
    (*q).field_count = term_count;
    (*q).set_fields = ((1 as ::core::ffi::c_ulonglong) << i as ::core::ffi::c_int)
        .wrapping_sub(1 as ::core::ffi::c_ulonglong) as ecs_flags32_t;
    (*q).static_id_fields = ((1 as ::core::ffi::c_ulonglong) << i as ::core::ffi::c_int)
        .wrapping_sub(1 as ::core::ffi::c_ulonglong) as ecs_flags32_t;
    if has_this {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint
            | (EcsQueryHasTableThisVar | EcsQueryMatchThis)) as ecs_flags32_t;
    }
    if has_only_this {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryMatchOnlyThis)
            as ecs_flags32_t;
    }
    if cacheable_count != 0 {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryHasCacheable)
            as ecs_flags32_t;
    }
    if cacheable_count as ::core::ffi::c_int == term_count as ::core::ffi::c_int {
        if trivial_count as ::core::ffi::c_int + inherited_count as ::core::ffi::c_int
            == term_count as ::core::ffi::c_int
        {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryIsCacheable)
                as ecs_flags32_t;
        }
        if trivial_count as ::core::ffi::c_int == term_count as ::core::ffi::c_int {
            (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryIsTrivial)
                as ecs_flags32_t;
        }
    }
    if up_count == 0 {
        (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryMatchOnlySelf)
            as ecs_flags32_t;
    }
    flecs_query_set_self_trivial(q);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_query_append_token(
    mut dst: *mut ::core::ffi::c_char,
    mut src: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut len: int32_t = strlen(src) as int32_t;
    memcpy(
        dst as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        (len + 1 as int32_t) as size_t,
    );
    return dst.offset(len as isize).offset(1 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn flecs_query_populate_tokens(mut impl_0: *mut ecs_query_impl_t) {
    let mut q: *mut ecs_query_t = &raw mut (*impl_0).pub_0;
    let mut i: int32_t = 0;
    let mut term_count: int32_t = (*q).term_count as int32_t;
    let mut old_tokens: *mut ::core::ffi::c_char = (*impl_0).tokens;
    let mut old_tokens_len: int32_t = (*impl_0).tokens_len;
    (*impl_0).tokens = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*impl_0).tokens_len = 0 as ::core::ffi::c_int as int32_t;
    let mut len: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < term_count {
        let mut term: *mut ecs_term_t = (*q).terms.offset(i as isize) as *mut ecs_term_t;
        if !(*term).first.name.is_null() {
            len = (len as ::core::ffi::c_int
                + (strlen((*term).first.name) as ecs_size_t + 1 as ecs_size_t)
                    as ::core::ffi::c_int) as int32_t;
        }
        if !(*term).second.name.is_null() {
            len = (len as ::core::ffi::c_int
                + (strlen((*term).second.name) as ecs_size_t + 1 as ecs_size_t)
                    as ::core::ffi::c_int) as int32_t;
        }
        if !(*term).src.name.is_null() {
            len = (len as ::core::ffi::c_int
                + (strlen((*term).src.name) as ecs_size_t + 1 as ecs_size_t)
                    as ::core::ffi::c_int) as int32_t;
        }
        i += 1;
    }
    if len != 0 {
        (*impl_0).tokens = flecs_balloc(
            flecs_allocator_get(&raw mut (*(*impl_0).stage).allocator, len as ecs_size_t),
        ) as *mut ::core::ffi::c_char;
        (*impl_0).tokens_len = len;
        let mut token: *mut ::core::ffi::c_char = (*impl_0).tokens;
        let mut next: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < term_count {
            let mut term_0: *mut ecs_term_t = (*q).terms.offset(i as isize)
                as *mut ecs_term_t;
            if !(*term_0).first.name.is_null() {
                next = flecs_query_append_token(token, (*term_0).first.name);
                (*term_0).first.name = token;
                token = next;
            }
            if !(*term_0).second.name.is_null() {
                next = flecs_query_append_token(token, (*term_0).second.name);
                (*term_0).second.name = token;
                token = next;
            }
            if !(*term_0).src.name.is_null() {
                next = flecs_query_append_token(token, (*term_0).src.name);
                (*term_0).src.name = token;
                token = next;
            }
            i += 1;
        }
    }
    if !old_tokens.is_null() {
        flecs_bfree(
            if !old_tokens.is_null() {
                flecs_allocator_get(
                    &raw mut (*(*impl_0).stage).allocator,
                    old_tokens_len as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            old_tokens as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_query_finalize_query(
    mut world: *mut ecs_world_t,
    mut q: *mut ecs_query_t,
    mut desc: *const ecs_query_desc_t,
) -> ::core::ffi::c_int {
    let mut terms: [ecs_term_t; 32] = [ecs_term_t {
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
    }; 32];
    let mut sizes: [ecs_size_t; 32] = [0; 32];
    let mut ids: [ecs_id_t; 32] = [0; 32];
    let mut current_block: u64;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1825 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1825 as ::core::ffi::c_uint,
                b"int flecs_query_finalize_query(ecs_world_t *, ecs_query_t *, const ecs_query_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1826 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1826 as ::core::ffi::c_uint,
                b"int flecs_query_finalize_query(ecs_world_t *, ecs_query_t *, const ecs_query_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc)._canary == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1828 as int32_t,
            b"ecs_query_desc_t was not initialized to zero\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*desc)._canary == 0 as int32_t {} else {
            __assert_fail(
                b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/query/validator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1828 as ::core::ffi::c_uint,
                b"int flecs_query_finalize_query(ecs_world_t *, ecs_query_t *, const ecs_query_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if (*desc).flags & EcsQueryDetectChanges as ecs_flags32_t != 0
        && ((*desc).order_by != 0 || (*desc).order_by_callback.is_some())
    {
        let mut ctx: ecs_query_validator_ctx_t = ecs_query_validator_ctx_t {
            world: ::core::ptr::null::<ecs_world_t>(),
            desc: ::core::ptr::null::<ecs_query_desc_t>(),
            query: ::core::ptr::null_mut::<ecs_query_t>(),
            term: ::core::ptr::null_mut::<ecs_term_t>(),
            term_index: 0,
        };
        ctx.world = world;
        ctx.query = q;
        ctx.desc = desc;
        flecs_query_validator_error(
            &raw mut ctx,
            b"change detection is not supported for queries with order_by\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        (*q).flags |= (*desc).flags;
        terms = [
            ecs_term_t {
                id: 0 as ecs_id_t,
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
        ];
        sizes = [0 as ::core::ffi::c_int; 32];
        ids = [
            0 as ::core::ffi::c_int as ecs_id_t,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ];
        (*q).terms = &raw mut terms as *mut ecs_term_t;
        (*q).sizes = &raw mut sizes as *mut ecs_size_t as *mut int32_t;
        (*q).ids = &raw mut ids as *mut ecs_id_t;
        if (*q).flags
            & (EcsQueryMatchPrefab as ecs_flags32_t
                | EcsQueryMatchDisabled as ecs_flags32_t) == 0
        {
            if flecs_query_finalize_simple(world, q, desc) {
                current_block = 8641620771926991264;
            } else {
                current_block = 15925075030174552612;
            }
        } else {
            current_block = 15925075030174552612;
        }
        match current_block {
            15925075030174552612 => {
                if flecs_query_query_populate_terms(world, stage, q, desc) != 0 {
                    current_block = 10339607545467774838;
                } else if flecs_query_finalize_terms(world, q, desc) != 0 {
                    current_block = 10339607545467774838;
                } else {
                    flecs_query_populate_tokens(q as uintptr_t as *mut ecs_query_impl_t);
                    current_block = 8641620771926991264;
                }
            }
            _ => {}
        }
        match current_block {
            10339607545467774838 => {}
            _ => {
                flecs_query_copy_arrays(q);
                let mut impl_0: *mut ecs_query_impl_t = q as uintptr_t
                    as *mut ecs_query_impl_t;
                let mut df_fields: ecs_flags32_t = 0 as ecs_flags32_t;
                let mut non_df_fields: ecs_flags32_t = 0 as ecs_flags32_t;
                let mut i: int8_t = 0;
                i = 0 as int8_t;
                while (i as ::core::ffi::c_int) < (*q).term_count as ::core::ffi::c_int {
                    let mut term: *mut ecs_term_t = (*q).terms.offset(i as isize)
                        as *mut ecs_term_t;
                    let mut bit: ecs_flags32_t = ((1 as ::core::ffi::c_uint)
                        << (*term).field_index as ::core::ffi::c_int) as ecs_flags32_t;
                    if (*term).flags_ as ::core::ffi::c_uint & EcsTermDontFragment != 0 {
                        df_fields |= bit;
                    } else {
                        non_df_fields |= bit;
                    }
                    i += 1;
                }
                (*impl_0).dont_fragment_fields = df_fields & !non_df_fields;
                if (*q).term_count as ::core::ffi::c_int != 0
                    && (*q).term_count as ::core::ffi::c_int
                        == (*q).field_count as ::core::ffi::c_int
                    && (*q).flags
                        & (EcsQueryMatchOnlyThis as ecs_flags32_t
                            | EcsQueryMatchOnlySelf as ecs_flags32_t)
                        == EcsQueryMatchOnlyThis as ecs_flags32_t
                            | EcsQueryMatchOnlySelf as ecs_flags32_t
                    && (*q).flags
                        & (EcsQueryHasPred as ecs_flags32_t
                            | EcsQueryHasScopes as ecs_flags32_t
                            | EcsQueryTableOnly as ecs_flags32_t
                            | EcsQueryMatchDisabled as ecs_flags32_t
                            | EcsQueryMatchPrefab as ecs_flags32_t) == 0
                {
                    let mut trivial_sparse: bool = true_0 != 0;
                    let mut i_0: int8_t = 0;
                    i_0 = 0 as int8_t;
                    while (i_0 as ::core::ffi::c_int)
                        < (*q).term_count as ::core::ffi::c_int
                    {
                        let mut term_0: *mut ecs_term_t = (*q).terms.offset(i_0 as isize)
                            as *mut ecs_term_t;
                        if (*term_0).oper as ::core::ffi::c_int
                            != EcsAnd as ::core::ffi::c_int
                        {
                            trivial_sparse = false_0 != 0;
                            break;
                        } else if (*term_0).flags_ as ::core::ffi::c_uint
                            & EcsTermIsSparse == 0
                            || (*term_0).flags_ as ::core::ffi::c_uint
                                & EcsTermDontFragment == 0
                        {
                            trivial_sparse = false_0 != 0;
                            break;
                        } else if (*term_0).flags_ as ::core::ffi::c_uint
                            & (EcsTermMatchAny | EcsTermMatchAnySrc | EcsTermTransitive
                                | EcsTermReflexive | EcsTermIdInherited | EcsTermIsScope
                                | EcsTermIsMember | EcsTermIsToggle | EcsTermIsOr) != 0
                        {
                            trivial_sparse = false_0 != 0;
                            break;
                        } else if ecs_id_is_wildcard((*term_0).id) {
                            trivial_sparse = false_0 != 0;
                            break;
                        } else {
                            i_0 += 1;
                        }
                    }
                    if trivial_sparse as ::core::ffi::c_int != 0 {
                        (*q).flags = ((*q).flags as ::core::ffi::c_uint
                            | (1 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_uint)
                            as ecs_flags32_t;
                    } else {
                        (*q).flags = ((*q).flags as ::core::ffi::c_uint
                            & !((1 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_uint))
                            as ecs_flags32_t;
                    };
                }
                (*q).flags = ((*q).flags as ::core::ffi::c_uint | EcsQueryValid)
                    as ecs_flags32_t;
                return 0 as ::core::ffi::c_int;
            }
        }
    }
    flecs_query_copy_arrays(q);
    return -(1 as ::core::ffi::c_int);
}

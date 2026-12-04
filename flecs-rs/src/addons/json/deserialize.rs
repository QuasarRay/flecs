use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type ecs_script_runtime_t;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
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
    fn atoll(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_longlong;
    fn bsearch(
        __key: *const ::core::ffi::c_void,
        __base: *const ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    ) -> *mut ::core::ffi::c_void;
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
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
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_has(sparse: *const ecs_sparse_t, id: uint64_t) -> bool;
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_ensure(map: *mut ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_parse_ws_eol(ptr: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_commands_end(world: *mut ecs_world_t, stage: *mut ecs_stage_t) -> bool;
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsIdentifierID_: ecs_entity_t;
    static EcsFlecsCore: ecs_entity_t;
    static EcsName: ecs_entity_t;
    static EcsAlias: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    fn ecs_is_stage(world: *const ecs_world_t) -> bool;
    fn ecs_get_stage(world: *const ecs_world_t, stage_id: int32_t) -> *mut ecs_world_t;
    fn ecs_new(world: *mut ecs_world_t) -> ecs_entity_t;
    fn ecs_new_low_id(world: *mut ecs_world_t) -> ecs_entity_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_remove_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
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
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_make_alive(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_exists(world: *const ecs_world_t, entity: ecs_entity_t) -> bool;
    fn ecs_get_target(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        rel: ecs_entity_t,
        index: int32_t,
    ) -> ecs_entity_t;
    fn ecs_get_parent(world: *const ecs_world_t, entity: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_name(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_set_name(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_lookup_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        path: *const ::core::ffi::c_char,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
        recursive: bool,
    ) -> ecs_entity_t;
    fn ecs_set_scope(world: *mut ecs_world_t, scope: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_type_info(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *const ecs_type_info_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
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
    fn ecs_parser_error_(
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        column: int64_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_ptr_from_json(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
        json: *const ::core::ffi::c_char,
        desc: *const ecs_from_json_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_commands_grow(stage: *mut ecs_stage_t);
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_id_qsort_cmp(
        a: *const ::core::ffi::c_void,
        b: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_load_from_file(
        filename: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn flecs_name_is_id(name: *const ::core::ffi::c_char) -> bool;
    fn flecs_json_parse(
        json: *const ::core::ffi::c_char,
        token_kind: *mut ecs_json_token_t,
        token: *mut ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn flecs_json_parse_next_member(
        json: *const ::core::ffi::c_char,
        token: *mut ::core::ffi::c_char,
        token_kind: *mut ecs_json_token_t,
        desc: *const ecs_from_json_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_json_expect(
        json: *const ::core::ffi::c_char,
        token_kind: ecs_json_token_t,
        token: *mut ::core::ffi::c_char,
        desc: *const ecs_from_json_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_json_expect_string(
        json: *const ::core::ffi::c_char,
        token: *mut ::core::ffi::c_char,
        out: *mut *mut ::core::ffi::c_char,
        desc: *const ecs_from_json_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_json_expect_member(
        json: *const ::core::ffi::c_char,
        token: *mut ::core::ffi::c_char,
        desc: *const ecs_from_json_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_json_expect_member_name(
        json: *const ::core::ffi::c_char,
        token: *mut ::core::ffi::c_char,
        member_name: *const ::core::ffi::c_char,
        desc: *const ecs_from_json_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_json_skip_object(
        json: *const ::core::ffi::c_char,
        token: *mut ::core::ffi::c_char,
        desc: *const ecs_from_json_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_term_parse(
        world: *mut ecs_world_t,
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        token_buffer: *mut ::core::ffi::c_char,
        term: *mut ecs_term_t,
    ) -> *const ::core::ffi::c_char;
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
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_from_json_ctx_t {
    pub a: *mut ecs_allocator_t,
    pub ids: ecs_vec_t,
    pub anonymous_ids: ecs_map_t,
    pub missing_reflection: ecs_map_t,
    pub expr: *const ::core::ffi::c_char,
}
pub const JsonObjectClose: ecs_json_token_t = 1;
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
pub const JsonObjectOpen: ecs_json_token_t = 0;
pub const Components: C2RustUnnamed_6 = 7;
pub const Pairs: C2RustUnnamed_6 = 6;
pub const Tags: C2RustUnnamed_6 = 5;
pub const Alerts: C2RustUnnamed_6 = 4;
pub const Version: C2RustUnnamed_6 = 3;
pub const Id: C2RustUnnamed_6 = 2;
pub const Parent: C2RustUnnamed_6 = 0;
pub const Name: C2RustUnnamed_6 = 1;
pub type C2RustUnnamed_6 = ::core::ffi::c_uint;
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const EcsEntityHasDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 28 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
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
pub const flecs_signed_ecs_entity_t__: ::core::ffi::c_int = false_0;
unsafe extern "C" fn flecs_from_json_ctx_init(
    mut a: *mut ecs_allocator_t,
    mut ctx: *mut ecs_from_json_ctx_t,
) {
    (*ctx).a = a;
    ecs_vec_init_w_dbg_info(
        a as *mut ecs_allocator_t,
        &raw mut (*ctx).ids,
        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_id_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_map_init(&raw mut (*ctx).anonymous_ids, a as *mut ecs_allocator_t);
    ecs_map_init(&raw mut (*ctx).missing_reflection, a as *mut ecs_allocator_t);
}
unsafe extern "C" fn flecs_from_json_ctx_fini(mut ctx: *mut ecs_from_json_ctx_t) {
    ecs_vec_fini(
        (*ctx).a as *mut ecs_allocator_t,
        &raw mut (*ctx).ids,
        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
    );
    ecs_map_fini(&raw mut (*ctx).anonymous_ids);
    ecs_map_fini(&raw mut (*ctx).missing_reflection);
}
unsafe extern "C" fn flecs_json_new_id(
    mut world: *mut ecs_world_t,
    mut ser_id: ecs_entity_t,
) -> ecs_entity_t {
    if ser_id < FLECS_HI_COMPONENT_ID as ecs_entity_t {
        return ecs_new_low_id(world)
    } else {
        return ecs_new(world)
    };
}
unsafe extern "C" fn flecs_json_missing_reflection(
    mut world: *mut ecs_world_t,
    mut id: ecs_id_t,
    mut json: *const ::core::ffi::c_char,
    mut ctx: *mut ecs_from_json_ctx_t,
    mut desc: *const ecs_from_json_desc_t,
) {
    if !(*desc).strict
        || !ecs_map_get(&raw mut (*ctx).missing_reflection, id as ecs_map_key_t)
            .is_null()
    {
        return;
    }
    ecs_map_ensure(&raw mut (*ctx).missing_reflection, id as ecs_map_key_t);
    let mut id_str: *mut ::core::ffi::c_char = ecs_id_str(world, id);
    ecs_parser_error_(
        (*desc).name,
        (*desc).expr,
        json.offset_from((*desc).expr) as int64_t,
        b"missing reflection for '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        id_str,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(id_str as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_json_lookup(
    mut world: *mut ecs_world_t,
    mut parent: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
) -> ecs_entity_t {
    let mut scope: ecs_entity_t = 0 as ecs_entity_t;
    if parent != 0 {
        scope = ecs_set_scope(world, parent);
    }
    let mut result: ecs_entity_t = (*desc)
        .lookup_action
        .expect("non-null function pointer")(world, name, (*desc).lookup_ctx);
    if parent != 0 {
        ecs_set_scope(world, scope);
    }
    if result == 0 {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            0 as int64_t,
            b"failed to resolve entity '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
        );
    } else if ecs_id_is_wildcard(result as ecs_id_t) {
        ecs_parser_error_(
            (*desc).name,
            (*desc).expr,
            0 as int64_t,
            b"cannot use wildcard '%s' as entity\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
        );
        return 0 as ecs_entity_t;
    }
    return result;
}
unsafe extern "C" fn flecs_json_lookup_id(
    mut world: *mut ecs_world_t,
    mut id: ecs_entity_t,
    mut desc: *const ecs_from_json_desc_t,
) -> ecs_entity_t {
    if ecs_is_alive(world, id) as ::core::ffi::c_int != 0
        && ecs_get_name(world, id).is_null()
    {
        return id;
    }
    let mut name: [::core::ffi::c_char; 32] = [0; 32];
    snprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        32 as ::core::ffi::c_int as size_t,
        b"#%u\0" as *const u8 as *const ::core::ffi::c_char,
        id as uint32_t,
    );
    return flecs_json_lookup(
        world,
        0 as ecs_entity_t,
        &raw mut name as *mut ::core::ffi::c_char,
        desc,
    );
}
unsafe extern "C" fn flecs_json_mark_reserved(
    mut anonymous_ids: *mut ecs_map_t,
    mut e: ecs_entity_t,
) {
    let mut reserved: *mut ecs_entity_t = ecs_map_ensure(
        anonymous_ids,
        e as ecs_map_key_t,
    ) as *mut ecs_entity_t;
    if !(*reserved.offset(0 as ::core::ffi::c_int as isize) == 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"reserved[0] == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0" as *const u8
                as *const ::core::ffi::c_char,
            117 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if *reserved.offset(0 as ::core::ffi::c_int as isize) == 0 as ecs_entity_t
        {} else {
            __assert_fail(
                b"reserved[0] == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                117 as ::core::ffi::c_uint,
                b"void flecs_json_mark_reserved(ecs_map_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *reserved.offset(0 as ::core::ffi::c_int as isize) = 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_json_ensure_entity(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut ctx: *mut ::core::ffi::c_void,
) -> ecs_entity_t {
    let mut e: ecs_entity_t = 0 as ecs_entity_t;
    let mut anonymous_ids: *mut ecs_map_t = ctx as *mut ecs_map_t;
    if flecs_name_is_id(name) {
        let mut ser_id: ecs_entity_t = flecs_ito_(
            ::core::mem::size_of::<ecs_entity_t>() as size_t,
            flecs_signed_ecs_entity_t__ != 0,
            atoll(
                name.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_char,
            ) < 0 as ::core::ffi::c_longlong,
            atoll(
                name.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_char,
            ) as uint64_t,
            b"illegal conversion from value (atoll(&name[1])) to type ecs_entity_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        if ser_id as uint32_t == 0
            || ser_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0
        {
            return 0 as ecs_entity_t;
        }
        let mut deser_id: *mut ecs_entity_t = ecs_map_get(
            anonymous_ids,
            ser_id as ecs_map_key_t,
        ) as *mut ecs_entity_t;
        if !deser_id.is_null() {
            if *deser_id.offset(0 as ::core::ffi::c_int as isize) == 0 {
                *deser_id.offset(0 as ::core::ffi::c_int as isize) = flecs_json_new_id(
                    world,
                    ser_id,
                );
                flecs_json_mark_reserved(
                    anonymous_ids,
                    *deser_id.offset(0 as ::core::ffi::c_int as isize),
                );
            }
        } else {
            deser_id = ecs_map_ensure(anonymous_ids, ser_id as ecs_map_key_t)
                as *mut ecs_entity_t;
            if !ecs_exists(world, ser_id)
                || ecs_is_alive(world, ser_id) as ::core::ffi::c_int != 0
                    && ecs_get_name(world, ser_id).is_null()
            {
                *deser_id.offset(0 as ::core::ffi::c_int as isize) = ser_id;
                ecs_make_alive(world, ser_id);
            } else {
                *deser_id.offset(0 as ::core::ffi::c_int as isize) = flecs_json_new_id(
                    world,
                    ser_id,
                );
                flecs_json_mark_reserved(
                    anonymous_ids,
                    *deser_id.offset(0 as ::core::ffi::c_int as isize),
                );
            }
        }
        e = *deser_id.offset(0 as ::core::ffi::c_int as isize);
    } else {
        e = ecs_lookup_path_w_sep(
            world,
            0 as ecs_entity_t,
            name,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            false_0 != 0,
        );
        if e == 0 {
            let mut fresh0: ecs_entity_desc_t = ecs_entity_desc_t {
                _canary: 0,
                id: 0,
                parent: 0,
                name: name,
                sep: ::core::ptr::null::<::core::ffi::c_char>(),
                root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
                symbol: ::core::ptr::null::<::core::ffi::c_char>(),
                use_low_id: false,
            };
            e = ecs_entity_init(world, &raw mut fresh0);
            flecs_json_mark_reserved(anonymous_ids, e);
        }
    }
    return e;
}
unsafe extern "C" fn flecs_json_track_id(
    mut ctx: *mut ecs_from_json_ctx_t,
    mut id: ecs_id_t,
) {
    if id
        != ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsName as uint32_t as ecs_id_t)
        && !((id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
            && ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsChildOf)
    {
        *(ecs_vec_append(
            (*ctx).a as *mut ecs_allocator_t,
            &raw mut (*ctx).ids,
            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        ) as *mut ecs_id_t)
            .offset(0 as ::core::ffi::c_int as isize) = id;
    }
}
unsafe extern "C" fn flecs_json_has_id(
    mut ctx: *const ecs_from_json_ctx_t,
    mut id: ecs_id_t,
) -> bool {
    return !bsearch(
            &raw mut id as *const ::core::ffi::c_void,
            ecs_vec_first(&raw const (*ctx).ids),
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                flecs_signed_size_t__ != 0,
                ecs_vec_count(&raw const (*ctx).ids) < 0 as int32_t,
                ecs_vec_count(&raw const (*ctx).ids) as uint64_t,
                b"illegal conversion from value ((ecs_vec_count(&ctx->ids))) to type size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as size_t,
            ::core::mem::size_of::<ecs_id_t>() as size_t,
            Some(
                flecs_id_qsort_cmp
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        )
        .is_null();
}
unsafe extern "C" fn flecs_json_is_cycle(
    mut world: *const ecs_world_t,
    mut e: ecs_entity_t,
    mut parent: ecs_entity_t,
) -> bool {
    while parent != 0 {
        if parent == e {
            return true_0 != 0;
        }
        parent = ecs_get_parent(world, parent);
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_json_deser_ids(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut rel: ecs_entity_t,
    mut json: *const ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
    mut ctx: *mut ecs_from_json_ctx_t,
) -> *const ::core::ffi::c_char {
    let mut token: [::core::ffi::c_char; 256] = [0; 256];
    let mut kind: ecs_json_token_t = JsonObjectOpen;
    let mut next: *const ::core::ffi::c_char = flecs_json_parse(
        json,
        &raw mut kind,
        &raw mut token as *mut ::core::ffi::c_char,
    );
    let mut array: bool = kind as ::core::ffi::c_uint
        == JsonArrayOpen as ::core::ffi::c_int as ::core::ffi::c_uint;
    if array {
        json = next;
        next = flecs_json_parse(
            json,
            &raw mut kind,
            &raw mut token as *mut ::core::ffi::c_char,
        );
        if kind as ::core::ffi::c_uint
            == JsonArrayClose as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return next;
        }
    } else if rel == 0 {
        return flecs_json_expect(
            json,
            JsonArrayOpen,
            &raw mut token as *mut ::core::ffi::c_char,
            desc,
        )
    }
    loop {
        let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        json = flecs_json_expect_string(
            json,
            &raw mut token as *mut ::core::ffi::c_char,
            &raw mut str,
            desc,
        );
        if json.is_null() {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        let mut target: ecs_entity_t = flecs_json_lookup(
            world,
            0 as ecs_entity_t,
            str,
            desc,
        );
        if str != &raw mut token as *mut ::core::ffi::c_char {
            ecs_os_api
                .free_
                .expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
        }
        if target == 0 {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        if rel == EcsChildOf
            && flecs_json_is_cycle(world, e, target) as ::core::ffi::c_int != 0
        {
            ecs_parser_error_(
                (*desc).name,
                (*desc).expr,
                json.offset_from((*desc).expr) as int64_t,
                b"ChildOf pair would create cycle\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        let mut id: ecs_id_t = if rel != 0 {
            ECS_PAIR
                | (rel << 32 as ::core::ffi::c_int)
                    .wrapping_add(target as uint32_t as ecs_id_t)
        } else {
            target as ecs_id_t
        };
        ecs_add_id(world, e, id);
        flecs_json_track_id(ctx, id);
        if !array {
            return json;
        }
        next = flecs_json_parse(
            json,
            &raw mut kind,
            &raw mut token as *mut ::core::ffi::c_char,
        );
        if kind as ::core::ffi::c_uint
            != JsonComma as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return flecs_json_expect(
                json,
                JsonArrayClose,
                &raw mut token as *mut ::core::ffi::c_char,
                desc,
            );
        }
        json = next;
        if json.is_null() {
            break;
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_json_deser_pairs(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut json: *const ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
    mut ctx: *mut ecs_from_json_ctx_t,
) -> *const ::core::ffi::c_char {
    let mut token: [::core::ffi::c_char; 256] = [0; 256];
    let mut kind: ecs_json_token_t = JsonObjectOpen;
    json = flecs_json_expect(
        json,
        JsonObjectOpen,
        &raw mut token as *mut ::core::ffi::c_char,
        desc,
    );
    if json.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut next: *const ::core::ffi::c_char = flecs_json_parse(
        json,
        &raw mut kind,
        &raw mut token as *mut ::core::ffi::c_char,
    );
    if kind as ::core::ffi::c_uint
        == JsonObjectClose as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return next;
    }
    json = flecs_json_expect_member(
        json,
        &raw mut token as *mut ::core::ffi::c_char,
        desc,
    );
    while !json.is_null() {
        let mut rel: ecs_entity_t = flecs_json_lookup(
            world,
            0 as ecs_entity_t,
            &raw mut token as *mut ::core::ffi::c_char,
            desc,
        );
        if rel == 0 {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        json = flecs_json_deser_ids(world, e, rel, json, desc, ctx);
        if json.is_null() {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        json = flecs_json_parse_next_member(
            json,
            &raw mut token as *mut ::core::ffi::c_char,
            &raw mut kind,
            desc,
        );
        if kind as ::core::ffi::c_uint
            == JsonObjectClose as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return json;
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_json_deser_components(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut json: *const ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
    mut ctx: *mut ecs_from_json_ctx_t,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut token_kind: ecs_json_token_t = JsonObjectOpen;
    let mut token: [::core::ffi::c_char; 256] = [0; 256];
    let mut expr: *const ::core::ffi::c_char = (*ctx).expr;
    let mut lah: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    json = flecs_json_expect(
        json,
        JsonObjectOpen,
        &raw mut token as *mut ::core::ffi::c_char,
        desc,
    );
    if !json.is_null() {
        lah = flecs_json_parse(
            json,
            &raw mut token_kind,
            &raw mut token as *mut ::core::ffi::c_char,
        );
        if token_kind as ::core::ffi::c_uint
            == JsonObjectClose as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            json = lah;
            current_block = 3184029669992845508;
        } else {
            loop {
                json = flecs_json_expect_member(
                    json,
                    &raw mut token as *mut ::core::ffi::c_char,
                    desc,
                );
                if json.is_null() {
                    current_block = 17582961235446686685;
                    break;
                }
                let mut id: ecs_id_t = 0 as ecs_id_t;
                if token[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    != '(' as i32
                {
                    id = flecs_json_lookup(
                        world,
                        0 as ecs_entity_t,
                        &raw mut token as *mut ::core::ffi::c_char,
                        desc,
                    ) as ecs_id_t;
                    if id == 0 {
                        current_block = 17582961235446686685;
                        break;
                    }
                } else {
                    let mut token_buffer: [::core::ffi::c_char; 256] = [0; 256];
                    let mut term: ecs_term_t = ecs_term_t {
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
                    };
                    if flecs_term_parse(
                            world,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            &raw mut token as *mut ::core::ffi::c_char,
                            &raw mut token_buffer as *mut ::core::ffi::c_char,
                            &raw mut term,
                        )
                        .is_null()
                    {
                        current_block = 17582961235446686685;
                        break;
                    }
                    if term.first.name.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"term.first.name != NULL\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            358 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label: {
                        if !term.first.name.is_null() {} else {
                            __assert_fail(
                                b"term.first.name != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                358 as ::core::ffi::c_uint,
                                b"const char *flecs_json_deser_components(ecs_world_t *, ecs_entity_t, const char *, const ecs_from_json_desc_t *, ecs_from_json_ctx_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    if term.second.name.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"term.second.name != NULL\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            359 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_0: {
                        if !term.second.name.is_null() {} else {
                            __assert_fail(
                                b"term.second.name != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                359 as ::core::ffi::c_uint,
                                b"const char *flecs_json_deser_components(ecs_world_t *, ecs_entity_t, const char *, const ecs_from_json_desc_t *, ecs_from_json_ctx_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let mut rel: ecs_entity_t = flecs_json_lookup(
                        world,
                        0 as ecs_entity_t,
                        term.first.name,
                        desc,
                    );
                    let mut tgt: ecs_entity_t = flecs_json_lookup(
                        world,
                        0 as ecs_entity_t,
                        term.second.name,
                        desc,
                    );
                    if rel == 0 || tgt == 0 {
                        current_block = 17582961235446686685;
                        break;
                    }
                    id = ECS_PAIR
                        | (rel << 32 as ::core::ffi::c_int)
                            .wrapping_add(tgt as uint32_t as ecs_id_t);
                }
                lah = flecs_json_parse(
                    json,
                    &raw mut token_kind,
                    &raw mut token as *mut ::core::ffi::c_char,
                );
                if token_kind as ::core::ffi::c_uint
                    == JsonNull as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    ecs_add_id(world, e, id);
                    json = lah;
                } else {
                    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, id);
                    let mut skip: bool = (id as ::core::ffi::c_ulonglong
                        & ECS_ID_FLAGS_MASK == ECS_PAIR as ::core::ffi::c_ulonglong
                        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                        && ((id as ::core::ffi::c_ulonglong
                            & !((0xff as ::core::ffi::c_ulonglong)
                                << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                            as uint32_t as ecs_entity_t == FLECS_IDEcsIdentifierID_
                        && id as uint32_t as ecs_entity_t != EcsAlias;
                    let mut next: *const ::core::ffi::c_char = ::core::ptr::null::<
                        ::core::ffi::c_char,
                    >();
                    if !ti.is_null() {
                        let mut ptr: *mut ::core::ffi::c_void = ecs_ensure_id(
                            world,
                            e,
                            id,
                            flecs_ito_(
                                ::core::mem::size_of::<size_t>() as size_t,
                                flecs_signed_size_t__ != 0,
                                (*ti).size < 0 as ecs_size_t,
                                (*ti).size as uint64_t,
                                b"illegal conversion from value (ti->size) to type size_t\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            ) as size_t,
                        );
                        if !skip {
                            next = ecs_ptr_from_json(
                                world,
                                (*ti).component,
                                ptr,
                                json,
                                desc,
                            );
                            if !next.is_null() {
                                ecs_modified_id(world, e, id);
                            }
                        }
                    }
                    if next.is_null() {
                        if !skip || ti.is_null() {
                            flecs_json_missing_reflection(world, id, json, ctx, desc);
                            if (*desc).strict {
                                current_block = 17582961235446686685;
                                break;
                            }
                        }
                        json = flecs_parse_ws_eol(json);
                        next = flecs_json_skip_object(
                            json.offset(1 as ::core::ffi::c_int as isize),
                            &raw mut token as *mut ::core::ffi::c_char,
                            desc,
                        );
                        if next.is_null() {
                            current_block = 17582961235446686685;
                            break;
                        }
                        if ti.is_null() {
                            ecs_add_id(world, e, id);
                        }
                    }
                    json = next;
                }
                flecs_json_track_id(ctx, id);
                json = flecs_json_parse(
                    json,
                    &raw mut token_kind,
                    &raw mut token as *mut ::core::ffi::c_char,
                );
                if token_kind as ::core::ffi::c_uint
                    != JsonComma as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    current_block = 7990025728955927862;
                    break;
                }
            }
            match current_block {
                17582961235446686685 => {}
                _ => {
                    if token_kind as ::core::ffi::c_uint
                        != JsonObjectClose as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        ecs_parser_error_(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            expr,
                            json.offset_from(expr) as int64_t,
                            b"expected }\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        current_block = 17582961235446686685;
                    } else {
                        current_block = 3184029669992845508;
                    }
                }
            }
        }
        match current_block {
            17582961235446686685 => {}
            _ => return json,
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_entity_from_json(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut json: *const ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
    mut ctx: *mut ecs_from_json_ctx_t,
) -> *const ::core::ffi::c_char {
    let mut id_value: int64_t = 0;
    let mut next: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut current_block: u64;
    let mut token_kind: ecs_json_token_t = JsonObjectOpen;
    let mut token: [::core::ffi::c_char; 256] = [0; 256];
    let mut expr: *const ::core::ffi::c_char = (*ctx).expr;
    static mut fields: [*const ::core::ffi::c_char; 8] = [
        b"parent\0" as *const u8 as *const ::core::ffi::c_char,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        b"id\0" as *const u8 as *const ::core::ffi::c_char,
        b"version\0" as *const u8 as *const ::core::ffi::c_char,
        b"has_alerts\0" as *const u8 as *const ::core::ffi::c_char,
        b"tags\0" as *const u8 as *const ::core::ffi::c_char,
        b"pairs\0" as *const u8 as *const ::core::ffi::c_char,
        b"components\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    let mut parent: ecs_entity_t = 0 as ecs_entity_t;
    let mut serialized_id: ecs_entity_t = 0 as ecs_entity_t;
    let mut has_id: bool = false_0 != 0;
    let mut replace_table: bool = false_0 != 0;
    let mut previous: int32_t = -(1 as int32_t);
    ecs_vec_clear(&raw mut (*ctx).ids);
    json = flecs_json_expect(
        json,
        JsonObjectOpen,
        &raw mut token as *mut ::core::ffi::c_char,
        desc,
    );
    if !json.is_null() {
        next = flecs_json_parse(
            json,
            &raw mut token_kind,
            &raw mut token as *mut ::core::ffi::c_char,
        );
        if token_kind as ::core::ffi::c_uint
            == JsonObjectClose as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            json = next;
            current_block = 226238883322744178;
        } else {
            json = flecs_json_expect_member(
                json,
                &raw mut token as *mut ::core::ffi::c_char,
                desc,
            );
            loop {
                if json.is_null() {
                    current_block = 1623252117315916725;
                    break;
                }
                let mut field: int32_t = 0;
                field = previous + 1 as int32_t;
                while field < 8 as int32_t {
                    if strcmp(
                        &raw mut token as *mut ::core::ffi::c_char,
                        fields[field as usize],
                    ) == 0
                    {
                        break;
                    }
                    field += 1;
                }
                if field == 8 as int32_t
                    || field == Version as ::core::ffi::c_int as int32_t
                        && previous != Id as ::core::ffi::c_int as int32_t
                {
                    ecs_parser_error_(
                        (*desc).name,
                        expr,
                        json.offset_from(expr) as int64_t,
                        b"unexpected entity member '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut token as *mut ::core::ffi::c_char,
                    );
                    current_block = 12621574309370350774;
                    break;
                } else {
                    if e == 0 && has_id as ::core::ffi::c_int != 0
                        && field > Version as ::core::ffi::c_int as int32_t
                    {
                        e = flecs_json_lookup_id(world, serialized_id, desc);
                    }
                    if e == 0 && field > Version as ::core::ffi::c_int as int32_t {
                        ecs_parser_error_(
                            (*desc).name,
                            expr,
                            json.offset_from(expr) as int64_t,
                            b"failed to create entity\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 12621574309370350774;
                        break;
                    } else {
                        match field {
                            0 | 1 => {
                                let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                    ::core::ffi::c_char,
                                >();
                                json = flecs_json_expect_string(
                                    json,
                                    &raw mut token as *mut ::core::ffi::c_char,
                                    &raw mut str,
                                    desc,
                                );
                                if json.is_null() {
                                    current_block = 12621574309370350774;
                                    break;
                                }
                                if field == Parent as ::core::ffi::c_int as int32_t {
                                    parent = flecs_json_lookup(
                                        world,
                                        0 as ecs_entity_t,
                                        str,
                                        desc,
                                    );
                                    if parent == 0 {
                                        if str != &raw mut token as *mut ::core::ffi::c_char {
                                            ecs_os_api
                                                .free_
                                                .expect(
                                                    "non-null function pointer",
                                                )(str as *mut ::core::ffi::c_void);
                                        }
                                        current_block = 12621574309370350774;
                                        break;
                                    } else if e != 0
                                        && flecs_json_is_cycle(world, e, parent)
                                            as ::core::ffi::c_int != 0
                                    {
                                        ecs_parser_error_(
                                            (*desc).name,
                                            expr,
                                            json.offset_from(expr) as int64_t,
                                            b"parent would create cycle\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        if str != &raw mut token as *mut ::core::ffi::c_char {
                                            ecs_os_api
                                                .free_
                                                .expect(
                                                    "non-null function pointer",
                                                )(str as *mut ::core::ffi::c_void);
                                        }
                                        current_block = 12621574309370350774;
                                        break;
                                    } else {
                                        if e != 0 {
                                            ecs_add_id(
                                                world,
                                                e,
                                                ECS_PAIR
                                                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                                                        .wrapping_add(parent as uint32_t as ecs_id_t),
                                            );
                                        }
                                        *(ecs_vec_append(
                                            (*ctx).a as *mut ecs_allocator_t,
                                            &raw mut (*ctx).ids,
                                            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
                                        ) as *mut ecs_id_t)
                                            .offset(0 as ::core::ffi::c_int as isize) = ECS_PAIR
                                            | (EcsChildOf << 32 as ::core::ffi::c_int)
                                                .wrapping_add(parent as uint32_t as ecs_id_t);
                                    }
                                } else if *str.offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int != '#' as i32
                                {
                                    if e == 0 {
                                        e = flecs_json_lookup(world, parent, str, desc);
                                    } else {
                                        ecs_set_name(world, e, str);
                                    }
                                    *(ecs_vec_append(
                                        (*ctx).a as *mut ecs_allocator_t,
                                        &raw mut (*ctx).ids,
                                        ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
                                    ) as *mut ecs_id_t)
                                        .offset(0 as ::core::ffi::c_int as isize) = ECS_PAIR
                                        | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                                            .wrapping_add(EcsName as uint32_t as ecs_id_t);
                                }
                                if str != &raw mut token as *mut ::core::ffi::c_char {
                                    ecs_os_api
                                        .free_
                                        .expect(
                                            "non-null function pointer",
                                        )(str as *mut ::core::ffi::c_void);
                                }
                            }
                            2 | 3 => {
                                json = flecs_json_parse(
                                    json,
                                    &raw mut token_kind,
                                    &raw mut token as *mut ::core::ffi::c_char,
                                );
                                if json.is_null() {
                                    current_block = 12621574309370350774;
                                    break;
                                }
                                if token_kind as ::core::ffi::c_uint
                                    != JsonNumber as ::core::ffi::c_int as ::core::ffi::c_uint
                                    && token_kind as ::core::ffi::c_uint
                                        != JsonLargeInt as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    ecs_parser_error_(
                                        (*desc).name,
                                        expr,
                                        json.offset_from(expr) as int64_t,
                                        b"expected %s\0" as *const u8 as *const ::core::ffi::c_char,
                                        fields[field as usize],
                                    );
                                    current_block = 12621574309370350774;
                                    break;
                                } else {
                                    id_value = atoll(&raw mut token as *mut ::core::ffi::c_char)
                                        as int64_t;
                                    if id_value < 0 as int64_t {
                                        ecs_parser_error_(
                                            (*desc).name,
                                            expr,
                                            json.offset_from(expr) as int64_t,
                                            b"invalid value for %s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            fields[field as usize],
                                        );
                                        current_block = 12621574309370350774;
                                        break;
                                    } else {
                                        serialized_id
                                            |= (id_value as uint64_t)
                                                << (if field == Version as ::core::ffi::c_int as int32_t {
                                                    32 as ::core::ffi::c_int
                                                } else {
                                                    0 as ::core::ffi::c_int
                                                });
                                        has_id = true_0 != 0;
                                    }
                                }
                            }
                            4 => {
                                json = flecs_json_expect(
                                    json,
                                    JsonBoolean,
                                    &raw mut token as *mut ::core::ffi::c_char,
                                    desc,
                                );
                            }
                            5 => {
                                json = flecs_json_deser_ids(
                                    world,
                                    e,
                                    0 as ecs_entity_t,
                                    json,
                                    desc,
                                    ctx,
                                );
                            }
                            6 => {
                                json = flecs_json_deser_pairs(world, e, json, desc, ctx);
                            }
                            7 => {
                                json = flecs_json_deser_components(
                                    world,
                                    e,
                                    json,
                                    desc,
                                    ctx,
                                );
                                replace_table = true_0 != 0;
                            }
                            _ => {}
                        }
                        if json.is_null() {
                            current_block = 12621574309370350774;
                            break;
                        }
                        previous = field;
                        json = flecs_json_parse_next_member(
                            json,
                            &raw mut token as *mut ::core::ffi::c_char,
                            &raw mut token_kind,
                            desc,
                        );
                        if json.is_null() {
                            current_block = 12621574309370350774;
                            break;
                        }
                        if token_kind as ::core::ffi::c_uint
                            == JsonObjectClose as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        {
                            current_block = 1623252117315916725;
                            break;
                        }
                    }
                }
            }
            match current_block {
                12621574309370350774 => {}
                _ => {
                    if e == 0 && has_id as ::core::ffi::c_int != 0 {
                        e = flecs_json_lookup_id(world, serialized_id, desc);
                    }
                    current_block = 226238883322744178;
                }
            }
        }
        match current_block {
            12621574309370350774 => {}
            _ => {
                if e != 0 {
                    let mut count: int32_t = ecs_vec_count(&raw mut (*ctx).ids);
                    if count > 1 as int32_t {
                        qsort(
                            ecs_vec_first(&raw mut (*ctx).ids),
                            flecs_ito_(
                                ::core::mem::size_of::<size_t>() as size_t,
                                flecs_signed_size_t__ != 0,
                                count < 0 as int32_t,
                                count as uint64_t,
                                b"illegal conversion from value ((count)) to type size_t\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            ) as size_t,
                            ::core::mem::size_of::<ecs_id_t>() as size_t,
                            Some(
                                flecs_id_qsort_cmp
                                    as unsafe extern "C" fn(
                                        *const ::core::ffi::c_void,
                                        *const ::core::ffi::c_void,
                                    ) -> ::core::ffi::c_int,
                            ),
                        );
                    }
                    let mut r: *mut ecs_record_t = flecs_entities_get(world, e);
                    let mut stage: *mut ecs_world_t = ecs_get_stage(world, 0 as int32_t);
                    flecs_commands_begin(
                        world,
                        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
                    );
                    if replace_table as ::core::ffi::c_int != 0 && !r.is_null()
                        && !(*r).table.is_null()
                    {
                        let mut type_0: *const ecs_type_t = &raw mut (*(*r).table)
                            .type_0;
                        let mut i: int32_t = 0 as int32_t;
                        while i < (*type_0).count {
                            let mut id: ecs_id_t = *(*type_0).array.offset(i as isize);
                            if !flecs_json_has_id(ctx, id) {
                                if !(ecs_get_target(world, e, EcsChildOf, 0 as int32_t)
                                    != EcsFlecsCore)
                                {
                                    ecs_assert_log_(
                                        1 as int32_t,
                                        b"ecs_get_target(world, e, EcsChildOf, 0) != EcsFlecsCore\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        582 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label: {
                                    if ecs_get_target(world, e, EcsChildOf, 0 as int32_t)
                                        != EcsFlecsCore
                                    {} else {
                                        __assert_fail(
                                            b"ecs_get_target(world, e, EcsChildOf, 0) != EcsFlecsCore\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            582 as ::core::ffi::c_uint,
                                            b"const char *flecs_entity_from_json(ecs_world_t *, ecs_entity_t, const char *, const ecs_from_json_desc_t *, ecs_from_json_ctx_t *)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                ecs_remove_id(stage, e, id);
                            }
                            i += 1;
                        }
                    }
                    if !r.is_null()
                        && (*r).row & EcsEntityHasDontFragment as uint32_t != 0
                    {
                        let mut cr: *mut ecs_component_record_t = (*world)
                            .cr_non_fragmenting_head;
                        while !cr.is_null() {
                            if !(*cr).sparse.is_null() && !ecs_id_is_wildcard((*cr).id)
                                && flecs_sparse_has(
                                    (*cr).sparse as *const ecs_sparse_t,
                                    e as uint64_t,
                                ) as ::core::ffi::c_int != 0
                                && !flecs_json_has_id(ctx, (*cr).id)
                            {
                                ecs_remove_id(stage, e, (*cr).id);
                            }
                            cr = (*cr).non_fragmenting.next
                                as *mut ecs_component_record_t;
                        }
                    }
                    flecs_commands_end(
                        world,
                        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
                return json;
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_entity_from_json(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut json: *const ::core::ffi::c_char,
    mut desc_arg: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    if ecs_is_stage(world) {
        ecs_assert_log_(
            1 as int32_t,
            b"!ecs_is_stage(world)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0" as *const u8
                as *const ::core::ffi::c_char,
            615 as int32_t,
            b"cannot deserialize while world is deferred\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ecs_is_stage(world) {} else {
            __assert_fail(
                b"!ecs_is_stage(world)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                615 as ::core::ffi::c_uint,
                b"const char *ecs_entity_from_json(ecs_world_t *, ecs_entity_t, const char *, const ecs_from_json_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc: ecs_from_json_desc_t = ecs_from_json_desc_t {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        expr: ::core::ptr::null::<::core::ffi::c_char>(),
        lookup_action: None,
        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        strict: false,
    };
    if !desc_arg.is_null() {
        desc = *desc_arg;
    }
    desc.expr = json;
    let mut a: *mut ecs_allocator_t = &raw mut (*world).allocator;
    let mut ctx: ecs_from_json_ctx_t = ecs_from_json_ctx_t {
        a: ::core::ptr::null_mut::<ecs_allocator_t>(),
        ids: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        anonymous_ids: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        missing_reflection: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        expr: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    flecs_from_json_ctx_init(a, &raw mut ctx);
    ctx.expr = json;
    if desc.lookup_action.is_none() {
        desc.lookup_action = Some(
            flecs_json_ensure_entity
                as unsafe extern "C" fn(
                    *mut ecs_world_t,
                    *const ::core::ffi::c_char,
                    *mut ::core::ffi::c_void,
                ) -> ecs_entity_t,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut ecs_world_t,
                    *const ::core::ffi::c_char,
                    *mut ::core::ffi::c_void,
                ) -> ecs_entity_t,
            >;
        desc.lookup_ctx = &raw mut ctx.anonymous_ids as *mut ::core::ffi::c_void;
    }
    json = flecs_entity_from_json(world, e, json, &raw mut desc, &raw mut ctx);
    flecs_from_json_ctx_fini(&raw mut ctx);
    return json;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_world_from_json(
    mut world: *mut ecs_world_t,
    mut json: *const ::core::ffi::c_char,
    mut desc_arg: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut token_kind: ecs_json_token_t = JsonObjectOpen;
    let mut token: [::core::ffi::c_char; 256] = [0; 256];
    let mut desc: ecs_from_json_desc_t = ecs_from_json_desc_t {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        expr: ::core::ptr::null::<::core::ffi::c_char>(),
        lookup_action: None,
        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        strict: false,
    };
    if !desc_arg.is_null() {
        desc = *desc_arg;
    }
    desc.expr = json;
    let mut a: *mut ecs_allocator_t = &raw mut (*world).allocator;
    let mut ctx: ecs_from_json_ctx_t = ecs_from_json_ctx_t {
        a: ::core::ptr::null_mut::<ecs_allocator_t>(),
        ids: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        anonymous_ids: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        missing_reflection: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        expr: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    flecs_from_json_ctx_init(a, &raw mut ctx);
    let mut expr: *const ::core::ffi::c_char = json;
    let mut lah: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    ctx.expr = expr;
    if desc.lookup_action.is_none() {
        desc.lookup_action = Some(
            flecs_json_ensure_entity
                as unsafe extern "C" fn(
                    *mut ecs_world_t,
                    *const ::core::ffi::c_char,
                    *mut ::core::ffi::c_void,
                ) -> ecs_entity_t,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut ecs_world_t,
                    *const ::core::ffi::c_char,
                    *mut ::core::ffi::c_void,
                ) -> ecs_entity_t,
            >;
        desc.lookup_ctx = &raw mut ctx.anonymous_ids as *mut ::core::ffi::c_void;
    }
    json = flecs_json_expect(
        json,
        JsonObjectOpen,
        &raw mut token as *mut ::core::ffi::c_char,
        &raw mut desc,
    );
    if !json.is_null() {
        json = flecs_json_expect_member_name(
            json,
            &raw mut token as *mut ::core::ffi::c_char,
            b"results\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut desc,
        );
        if !json.is_null() {
            json = flecs_json_expect(
                json,
                JsonArrayOpen,
                &raw mut token as *mut ::core::ffi::c_char,
                &raw mut desc,
            );
            if !json.is_null() {
                lah = flecs_json_parse(
                    json,
                    &raw mut token_kind,
                    &raw mut token as *mut ::core::ffi::c_char,
                );
                if token_kind as ::core::ffi::c_uint
                    == JsonArrayClose as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    json = lah;
                    current_block = 48003649283634662;
                } else {
                    loop {
                        json = flecs_entity_from_json(
                            world,
                            0 as ecs_entity_t,
                            json,
                            &raw mut desc,
                            &raw mut ctx,
                        );
                        if json.is_null() {
                            current_block = 11442093224097861820;
                            break;
                        }
                        json = flecs_json_parse(
                            json,
                            &raw mut token_kind,
                            &raw mut token as *mut ::core::ffi::c_char,
                        );
                        if !(token_kind as ::core::ffi::c_uint
                            != JsonComma as ::core::ffi::c_int as ::core::ffi::c_uint)
                        {
                            continue;
                        }
                        if !(token_kind as ::core::ffi::c_uint
                            != JsonArrayClose as ::core::ffi::c_int
                                as ::core::ffi::c_uint)
                        {
                            current_block = 48003649283634662;
                            break;
                        }
                        ecs_parser_error_(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            expr,
                            json.offset_from(expr) as int64_t,
                            b"expected ']'\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        current_block = 11442093224097861820;
                        break;
                    }
                }
                match current_block {
                    11442093224097861820 => {}
                    _ => {
                        json = flecs_json_expect(
                            json,
                            JsonObjectClose,
                            &raw mut token as *mut ::core::ffi::c_char,
                            &raw mut desc,
                        );
                        flecs_from_json_ctx_fini(&raw mut ctx);
                        return json;
                    }
                }
            }
        }
    }
    flecs_from_json_ctx_fini(&raw mut ctx);
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_world_from_json_file(
    mut world: *mut ecs_world_t,
    mut filename: *const ::core::ffi::c_char,
    mut desc: *const ecs_from_json_desc_t,
) -> *const ::core::ffi::c_char {
    let mut json: *mut ::core::ffi::c_char = flecs_load_from_file(filename);
    if json.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/json/deserialize.c\0" as *const u8
                as *const ::core::ffi::c_char,
            722 as int32_t,
            b"file not found: %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut result: *const ::core::ffi::c_char = ecs_world_from_json(world, json, desc);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(json as *mut ::core::ffi::c_void);
    return result;
}

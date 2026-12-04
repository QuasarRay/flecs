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
    fn atoll(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_longlong;
    fn abort() -> !;
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendint(buffer: *mut ecs_strbuf_t, v: int64_t);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_chresc(
        out: *mut ::core::ffi::c_char,
        in_0: ::core::ffi::c_char,
        delimiter: ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn flecs_suspend_readonly(
        world: *const ecs_world_t,
        state: *mut ecs_suspend_readonly_state_t,
    ) -> *mut ecs_world_t;
    fn flecs_resume_readonly(
        world: *mut ecs_world_t,
        state: *mut ecs_suspend_readonly_state_t,
    );
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    static ECS_PAIR: ecs_id_t;
    static FLECS_IDEcsIdentifierID_: ecs_entity_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsFlecs: ecs_entity_t;
    static EcsFlecsCore: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsAny: ecs_entity_t;
    static EcsThis: ecs_entity_t;
    static EcsVariable: ecs_entity_t;
    static EcsName: ecs_entity_t;
    static EcsSymbol: ecs_entity_t;
    static EcsAlias: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsOnSet: ecs_entity_t;
    fn ecs_is_stage(world: *const ecs_world_t) -> bool;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn flecs_poly_is_(object: *const ::core::ffi::c_void, type_0: int32_t) -> bool;
    fn ecs_new(world: *mut ecs_world_t) -> ecs_entity_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_remove_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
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
    fn ecs_modified_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    );
    fn ecs_is_valid(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_owns_id(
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
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_get_id(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
        offset: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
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
    fn flecs_name_index_find(
        map: *const ecs_hashmap_t,
        name: *const ::core::ffi::c_char,
        length: ecs_size_t,
        hash: uint64_t,
    ) -> uint64_t;
    fn flecs_name_index_ensure(
        map: *mut ecs_hashmap_t,
        id: uint64_t,
        name: *const ::core::ffi::c_char,
        length: ecs_size_t,
        hash: uint64_t,
    );
    fn flecs_name_index_remove(map: *mut ecs_hashmap_t, id: uint64_t, hash: uint64_t);
    fn flecs_name_index_update_name(
        map: *mut ecs_hashmap_t,
        e: uint64_t,
        hash: uint64_t,
        name: *const ::core::ffi::c_char,
    ) -> bool;
    fn flecs_entity_index_get_alive(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> uint64_t;
    fn flecs_component_name_index_ensure(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_hashmap_t;
    fn flecs_component_name_index_get(
        world: *const ecs_world_t,
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_hashmap_t;
    fn flecs_table_get_name_index(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
    ) -> *mut ecs_hashmap_t;
    fn flecs_defer_path(
        stage: *mut ecs_stage_t,
        parent: ecs_entity_t,
        entity: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> bool;
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_stage_from_readonly_world(world: *const ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_hash(data: *const ::core::ffi::c_void, length: ecs_size_t) -> uint64_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_suspend_readonly_state_t {
    pub is_readonly: bool,
    pub scope: ecs_entity_t,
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
pub struct EcsIdentifier {
    pub value: *mut ::core::ffi::c_char,
    pub length: ecs_size_t,
    pub hash: uint64_t,
    pub index_hash: uint64_t,
    pub index: *mut ecs_hashmap_t,
}
pub const EcsWorldMultiThreaded: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_int;
pub const EcsTableHasParent: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsTableHasName: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ecs_stage_t_magic: ::core::ffi::c_int = 0x65637373 as ::core::ffi::c_int;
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
pub const flecs_signed_int64_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint64_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_ecs_size_t__: ::core::ffi::c_int = true_0;
pub const ECS_NAME_BUFFER_LENGTH: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
unsafe extern "C" fn flecs_path_append(
    mut world: *const ecs_world_t,
    mut parent: ecs_entity_t,
    mut child: ecs_entity_t,
    mut sep: *const ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
    mut buf: *mut ecs_strbuf_t,
    mut escape: bool,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            19 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                19 as ::core::ffi::c_uint,
                b"_Bool flecs_path_append(const ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, ecs_strbuf_t *, _Bool)\0"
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
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            19 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                19 as ::core::ffi::c_uint,
                b"_Bool flecs_path_append(const ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, ecs_strbuf_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*sep.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != 0 as ::core::ffi::c_int)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"sep[0] != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            20 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if *sep.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"sep[0] != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                20 as ::core::ffi::c_uint,
                b"_Bool flecs_path_append(const ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, ecs_strbuf_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cur: ecs_entity_t = 0 as ecs_entity_t;
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: ecs_size_t = 0 as ecs_size_t;
    if child != 0 && ecs_is_alive(world, child) as ::core::ffi::c_int != 0 {
        let mut r: *mut ecs_record_t = flecs_entities_get(world, child);
        if r.is_null() {
            ecs_assert_log_(
                1 as int32_t,
                b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                34 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !r.is_null() {} else {
                __assert_fail(
                    b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    34 as ::core::ffi::c_uint,
                    b"_Bool flecs_path_append(const ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, ecs_strbuf_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if (*r).table.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"r->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                35 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if !(*r).table.is_null() {} else {
                __assert_fail(
                    b"r->table != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    35 as ::core::ffi::c_uint,
                    b"_Bool flecs_path_append(const ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, ecs_strbuf_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut hasName: bool = (*(*r).table).flags & EcsTableHasName as ecs_flags32_t
            != 0;
        if hasName {
            cur = ecs_get_target(world, child, EcsChildOf, 0 as int32_t);
            if cur != 0 {
                if !(cur != child) {
                    ecs_assert_log_(
                        13 as int32_t,
                        b"cur != child\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        41 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_4: {
                    if cur != child {} else {
                        __assert_fail(
                            b"cur != child\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity_name.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            41 as ::core::ffi::c_uint,
                            b"_Bool flecs_path_append(const ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, ecs_strbuf_t *, _Bool)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if cur != parent && (cur != EcsFlecsCore || !prefix.is_null()) {
                    flecs_path_append(world, parent, cur, sep, prefix, buf, escape);
                    if *sep.offset(1 as ::core::ffi::c_int as isize) == 0 {
                        ecs_strbuf_appendch(
                            buf,
                            *sep.offset(0 as ::core::ffi::c_int as isize),
                        );
                    } else {
                        ecs_strbuf_appendstr(buf, sep);
                    }
                }
            } else if !prefix.is_null()
                && *prefix.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != 0
            {
                if *prefix.offset(1 as ::core::ffi::c_int as isize) == 0 {
                    ecs_strbuf_appendch(
                        buf,
                        *prefix.offset(0 as ::core::ffi::c_int as isize),
                    );
                } else {
                    ecs_strbuf_appendstr(buf, prefix);
                }
            }
            let mut id: *const EcsIdentifier = ecs_get_id(
                world,
                child,
                ECS_PAIR
                    | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsName as uint32_t as ecs_id_t),
            ) as *const EcsIdentifier;
            if !id.is_null() {
                name = (*id).value;
                name_len = (*id).length;
            }
        }
    }
    if !name.is_null() {
        let mut sep_in_name: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        if *sep.offset(1 as ::core::ffi::c_int as isize) == 0 {
            sep_in_name = strchr(
                name,
                *sep.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
            );
        }
        if !sep_in_name.is_null() || escape as ::core::ffi::c_int != 0 {
            let mut name_ptr: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut ch: ::core::ffi::c_char = 0;
            name_ptr = name;
            loop {
                ch = *name_ptr.offset(0 as ::core::ffi::c_int as isize);
                if !(ch != 0) {
                    break;
                }
                let mut esc: [::core::ffi::c_char; 3] = [0; 3];
                if ch as ::core::ffi::c_int
                    != *sep.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                {
                    if escape {
                        flecs_chresc(
                            &raw mut esc as *mut ::core::ffi::c_char,
                            ch,
                            '"' as i32 as ::core::ffi::c_char,
                        );
                        ecs_strbuf_appendch(buf, esc[0 as ::core::ffi::c_int as usize]);
                        if esc[1 as ::core::ffi::c_int as usize] != 0 {
                            ecs_strbuf_appendch(
                                buf,
                                esc[1 as ::core::ffi::c_int as usize],
                            );
                        }
                    } else {
                        ecs_strbuf_appendch(buf, ch);
                    }
                } else if !escape {
                    ecs_strbuf_appendch(buf, '\\' as i32 as ::core::ffi::c_char);
                    ecs_strbuf_appendch(
                        buf,
                        *sep.offset(0 as ::core::ffi::c_int as isize),
                    );
                } else {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\\\\\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                    flecs_chresc(
                        &raw mut esc as *mut ::core::ffi::c_char,
                        ch,
                        '"' as i32 as ::core::ffi::c_char,
                    );
                    ecs_strbuf_appendch(buf, esc[0 as ::core::ffi::c_int as usize]);
                    if esc[1 as ::core::ffi::c_int as usize] != 0 {
                        ecs_strbuf_appendch(buf, esc[1 as ::core::ffi::c_int as usize]);
                    }
                }
                name_ptr = name_ptr.offset(1);
            }
        } else {
            ecs_strbuf_appendstrn(buf, name, name_len as int32_t);
        }
    } else {
        ecs_strbuf_appendch(buf, '#' as i32 as ::core::ffi::c_char);
        ecs_strbuf_appendint(
            buf,
            flecs_ito_(
                ::core::mem::size_of::<int64_t>() as size_t,
                flecs_signed_int64_t__ != 0,
                false_0 != 0,
                child as uint32_t as uint64_t,
                b"illegal conversion from value ((uint32_t)child) to type int64_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int64_t,
        );
    }
    return cur != 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_is_id(mut name: *const ::core::ffi::c_char) -> bool {
    if name.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            126 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !name.is_null() {} else {
            __assert_fail(
                b"name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                126 as ::core::ffi::c_uint,
                b"_Bool flecs_name_is_id(const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '#' as i32
    {
        let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ch: ::core::ffi::c_char = 0;
        ptr = name.offset(1 as ::core::ffi::c_int as isize);
        loop {
            ch = *ptr.offset(0 as ::core::ffi::c_int as isize);
            if !(ch != 0) {
                break;
            }
            if *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int == 0
            {
                return false_0 != 0;
            }
            ptr = ptr.offset(1);
        }
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_to_id(
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    if name.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            146 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !name.is_null() {} else {
            __assert_fail(
                b"name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                146 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_name_to_id(const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '#' as i32)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"name[0] == '#'\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            147 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '#' as i32
        {} else {
            __assert_fail(
                b"name[0] == '#'\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                147 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_name_to_id(const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut value: int64_t = atoll(name.offset(1 as ::core::ffi::c_int as isize))
        as int64_t;
    if value < 0 as int64_t {
        return 0 as ecs_entity_t;
    }
    let mut res: ecs_entity_t = flecs_ito_(
        ::core::mem::size_of::<uint64_t>() as size_t,
        flecs_signed_uint64_t__ != 0,
        value < 0 as int64_t,
        value as uint64_t,
        b"illegal conversion from value (value) to type uint64_t\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    if res >= UINT32_MAX as ecs_entity_t {
        return 0 as ecs_entity_t;
    }
    return res;
}
unsafe extern "C" fn flecs_get_builtin(
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '.' as i32
        && *name.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        return EcsThis
    } else if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '*' as i32
        && *name.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        return EcsWildcard
    } else if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '_' as i32
        && *name.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        return EcsAny
    } else if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '$' as i32
        && *name.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        return EcsVariable
    }
    return 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_path_elem(
    mut path: *const ::core::ffi::c_char,
    mut sep: *const ::core::ffi::c_char,
    mut buffer_out: *mut *mut ::core::ffi::c_char,
    mut size_out: *mut ecs_size_t,
) -> *const ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if !buffer_out.is_null() {
        buffer = *buffer_out;
    }
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ch: ::core::ffi::c_char = 0;
    let mut sep0: ::core::ffi::c_char = *sep.offset(0 as ::core::ffi::c_int as isize);
    let mut sep_len: ecs_size_t = strlen(sep) as ecs_size_t;
    let mut template_nesting: int32_t = 0 as int32_t;
    let mut pos: int32_t = 0 as int32_t;
    let mut size: ecs_size_t = if !size_out.is_null() {
        *size_out
    } else {
        0 as ecs_size_t
    };
    ptr = path;
    loop {
        ch = *ptr;
        if !(ch != 0) {
            break;
        }
        let mut escaped: bool = false_0 != 0;
        if ch as ::core::ffi::c_int == '<' as i32 {
            template_nesting += 1;
        } else if ch as ::core::ffi::c_int == '>' as i32 {
            if template_nesting > 0 as int32_t {
                template_nesting -= 1;
            }
        } else if ch as ::core::ffi::c_int == '\\' as i32 {
            ptr = ptr.offset(1);
            ch = *ptr.offset(0 as ::core::ffi::c_int as isize);
            if ch == 0 {
                break;
            }
            escaped = true_0 != 0;
        }
        if !escaped && template_nesting == 0
            && ch as ::core::ffi::c_int == sep0 as ::core::ffi::c_int
        {
            if sep_len == 1 as ecs_size_t || strncmp(ptr, sep, sep_len as size_t) == 0 {
                ptr = ptr.offset(sep_len as isize);
                break;
            }
        }
        if !buffer.is_null() {
            if !(size > 0 as ecs_size_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    222 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if size > 0 as ecs_size_t {} else {
                    __assert_fail(
                        b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        222 as ::core::ffi::c_uint,
                        b"const char *flecs_path_elem(const char *, const char *, char **, ecs_size_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if pos >= size - 1 as ecs_size_t {
                if size == ECS_NAME_BUFFER_LENGTH as ecs_size_t {
                    let mut new_buffer: *mut ::core::ffi::c_char = ecs_os_api
                        .malloc_
                        .expect(
                            "non-null function pointer",
                        )(size * 2 as ecs_size_t + 1 as ecs_size_t)
                        as *mut ::core::ffi::c_char;
                    memcpy(
                        new_buffer as *mut ::core::ffi::c_void,
                        buffer as *const ::core::ffi::c_void,
                        size as size_t,
                    );
                    buffer = new_buffer;
                } else {
                    buffer = ecs_os_api
                        .realloc_
                        .expect(
                            "non-null function pointer",
                        )(
                        buffer as *mut ::core::ffi::c_void,
                        size * 2 as ecs_size_t + 1 as ecs_size_t,
                    ) as *mut ::core::ffi::c_char;
                }
                size = (size as ::core::ffi::c_int * 2 as ::core::ffi::c_int)
                    as ecs_size_t;
            }
            *buffer.offset(pos as isize) = ch;
        }
        pos += 1;
        ptr = ptr.offset(1);
    }
    if !buffer.is_null() {
        *buffer.offset(pos as isize) = '\0' as i32 as ::core::ffi::c_char;
        *buffer_out = buffer;
        *size_out = size;
    }
    if pos != 0
        || *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
    {
        return ptr
    } else {
        return ::core::ptr::null::<::core::ffi::c_char>()
    };
}
unsafe extern "C" fn flecs_path_elem_n(
    mut path: *const ::core::ffi::c_char,
    mut sep: *const ::core::ffi::c_char,
    mut sep_len: ecs_size_t,
    mut len_out: *mut ecs_size_t,
) -> *const ::core::ffi::c_char {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ch: ::core::ffi::c_char = 0;
    let mut sep0: ::core::ffi::c_char = *sep.offset(0 as ::core::ffi::c_int as isize);
    let mut template_nesting: int32_t = 0 as int32_t;
    ptr = path;
    loop {
        ch = *ptr;
        if !(ch != 0) {
            break;
        }
        if ch as ::core::ffi::c_int == '<' as i32 {
            template_nesting += 1;
        } else if ch as ::core::ffi::c_int == '>' as i32 {
            if template_nesting > 0 as int32_t {
                template_nesting -= 1;
            }
        } else if template_nesting == 0
            && ch as ::core::ffi::c_int == sep0 as ::core::ffi::c_int
        {
            if sep_len == 1 as ecs_size_t || strncmp(ptr, sep, sep_len as size_t) == 0 {
                *len_out = flecs_ito_(
                    ::core::mem::size_of::<ecs_size_t>() as size_t,
                    flecs_signed_ecs_size_t__ != 0,
                    (ptr.offset_from(path) as ::core::ffi::c_long)
                        < 0 as ::core::ffi::c_long,
                    ptr.offset_from(path) as ::core::ffi::c_long as uint64_t,
                    b"illegal conversion from value (ptr - path) to type ecs_size_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as ecs_size_t;
                return ptr.offset(sep_len as isize);
            }
        }
        ptr = ptr.offset(1);
    }
    *len_out = flecs_ito_(
        ::core::mem::size_of::<ecs_size_t>() as size_t,
        flecs_signed_ecs_size_t__ != 0,
        (ptr.offset_from(path) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        ptr.offset_from(path) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (ptr - path) to type ecs_size_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as ecs_size_t;
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_lookup_child_n(
    mut world: *const ecs_world_t,
    mut parent: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
    mut length: ecs_size_t,
    mut hash: uint64_t,
) -> ecs_entity_t {
    if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '#' as i32
    {
        let mut value: uint64_t = 0 as uint64_t;
        let mut i: ecs_size_t = 0;
        i = 1 as ::core::ffi::c_int as ecs_size_t;
        while i < length {
            let mut ch: ::core::ffi::c_char = *name.offset(i as isize);
            if (ch as ::core::ffi::c_int) < '0' as i32
                || ch as ::core::ffi::c_int > '9' as i32
            {
                break;
            }
            if value < UINT32_MAX as uint64_t {
                value = value
                    .wrapping_mul(10 as uint64_t)
                    .wrapping_add(
                        flecs_ito_(
                            ::core::mem::size_of::<uint64_t>() as size_t,
                            flecs_signed_uint64_t__ != 0,
                            (ch as ::core::ffi::c_int - '0' as i32)
                                < 0 as ::core::ffi::c_int,
                            (ch as ::core::ffi::c_int - '0' as i32) as uint64_t,
                            b"illegal conversion from value (ch - '0') to type uint64_t\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        ),
                    );
            }
            i += 1;
        }
        if i == length && value != 0 && value < UINT32_MAX as uint64_t {
            let mut e: ecs_entity_t = flecs_entity_index_get_alive(
                &raw const (*world).store.entity_index,
                value,
            ) as ecs_entity_t;
            if e != 0 {
                if parent != 0
                    && !ecs_has_id(
                        world,
                        e,
                        ECS_PAIR
                            | (EcsChildOf << 32 as ::core::ffi::c_int)
                                .wrapping_add(parent as uint32_t as ecs_id_t),
                    )
                {
                    return 0 as ecs_entity_t;
                }
                return e;
            }
        }
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(
        world,
        ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(parent as uint32_t as ecs_id_t),
    );
    if !cr.is_null() {
        let mut index: *mut ecs_hashmap_t = (*(*cr).pair).name_index;
        if !index.is_null() {
            return flecs_name_index_find(index, name, length, hash) as ecs_entity_t;
        }
    }
    return 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_is_root_path(
    mut path: *const ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
) -> bool {
    if !prefix.is_null() {
        return strncmp(path, prefix, strlen(prefix) as ecs_size_t as size_t) == 0
    } else {
        return false_0 != 0
    };
}
unsafe extern "C" fn flecs_get_parent_from_path(
    mut world: *const ecs_world_t,
    mut parent: ecs_entity_t,
    mut path_ptr: *mut *const ::core::ffi::c_char,
    mut sep: *const ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
    mut new_entity: bool,
    mut error: *mut bool,
) -> ecs_entity_t {
    if error.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"error != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            349 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !error.is_null() {} else {
            __assert_fail(
                b"error != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                349 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_get_parent_from_path(const ecs_world_t *, ecs_entity_t, const char **, const char *, const char *, _Bool, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut start_from_root: bool = false_0 != 0;
    let mut path: *const ::core::ffi::c_char = *path_ptr;
    if flecs_is_root_path(path, prefix) {
        path = path.offset(strlen(prefix) as ecs_size_t as isize);
        parent = 0 as ecs_entity_t;
        start_from_root = true_0 != 0;
    }
    if *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '#' as i32
    {
        parent = flecs_name_to_id(path);
        if parent == 0
            && strncmp(
                path,
                b"#0\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int as size_t,
            ) != 0
        {
            *error = true_0 != 0;
            return 0 as ecs_entity_t;
        }
        path = path.offset(1);
        while *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(
                    *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        as isize,
                ) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
        {
            path = path.offset(1);
        }
        let mut sep_len: ecs_size_t = strlen(sep) as ecs_size_t;
        if strncmp(path, sep, strlen(sep) as ecs_size_t as size_t) == 0 {
            path = path.offset(sep_len as isize);
        }
        start_from_root = true_0 != 0;
    }
    if !start_from_root && parent == 0 && new_entity as ::core::ffi::c_int != 0 {
        parent = ecs_get_scope(world);
    }
    *path_ptr = path;
    return parent;
}
#[no_mangle]
pub unsafe extern "C" fn EcsIdentifier_on_set(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).world;
    let mut ptr: *mut EcsIdentifier = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsIdentifier>() as size_t,
        0 as int8_t,
    ) as *mut EcsIdentifier;
    if (*it).table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"it->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            397 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*it).table.is_null() {} else {
            __assert_fail(
                b"it->table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                397 as ::core::ffi::c_uint,
                b"void EcsIdentifier_on_set(ecs_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut evt: ecs_entity_t = (*it).event;
    let mut evt_id: ecs_id_t = (*it).event_id;
    let mut kind: ecs_entity_t = evt_id as uint32_t as ecs_entity_t;
    let mut pair: ecs_id_t = ECS_PAIR
        | (EcsChildOf << 32 as ::core::ffi::c_int)
            .wrapping_add(0 as ::core::ffi::c_int as uint32_t as ecs_id_t);
    let mut index: *mut ecs_hashmap_t = ::core::ptr::null_mut::<ecs_hashmap_t>();
    let mut has_parent: bool = false_0 != 0;
    let mut parents: *mut EcsParent = ::core::ptr::null_mut::<EcsParent>();
    if kind == EcsSymbol {
        index = &raw mut (*world).symbols;
    } else if kind == EcsAlias {
        index = &raw mut (*world).aliases;
    } else if kind == EcsName {
        if (*it).table.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"it->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                412 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !(*it).table.is_null() {} else {
                __assert_fail(
                    b"it->table != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    412 as ::core::ffi::c_uint,
                    b"void EcsIdentifier_on_set(ecs_iter_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        if (*(*it).table).flags & EcsTableHasParent as ecs_flags32_t != 0 {
            has_parent = true_0 != 0;
            parents = ecs_table_get_id(
                world,
                (*it).table,
                FLECS_IDEcsParentID_ as ecs_id_t,
                (*it).offset,
            ) as *mut EcsParent;
        } else {
            ecs_search(
                world,
                (*it).table,
                ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                &raw mut pair,
            );
            if !(pair != 0 as ecs_id_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"pair != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    419 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_1: {
                if pair != 0 as ecs_id_t {} else {
                    __assert_fail(
                        b"pair != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        419 as ::core::ffi::c_uint,
                        b"void EcsIdentifier_on_set(ecs_iter_t *)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut cr: *mut ecs_component_record_t = flecs_components_get(world, pair);
            if evt == EcsOnSet {
                index = flecs_component_name_index_ensure(world, cr);
            } else {
                index = flecs_component_name_index_get(world, cr);
            }
        }
    }
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = (*it).count as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        let mut cur: *mut EcsIdentifier = ptr.offset(i as isize) as *mut EcsIdentifier;
        let mut hash: uint64_t = 0;
        let mut len: ecs_size_t = 0;
        let mut name: *const ::core::ffi::c_char = (*cur).value;
        if kind == EcsName {
            if !((*world).flags
                & ((1 as ecs_flags32_t) << 2 as ::core::ffi::c_int
                    | (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int) != 0
                || (*cur).index.is_null()
                || (*(*it).table).flags
                    & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0)
            {
                ecs_assert_log_(
                    1 as int32_t,
                    b"(world->flags & (EcsWorldInit|EcsWorldFini)) || !(cur->index) || !(it->table->flags & EcsTableHasBuiltins)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    443 as int32_t,
                    b"cannot rename builtin entity to '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    name,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_2: {
                if (*world).flags
                    & ((1 as ecs_flags32_t) << 2 as ::core::ffi::c_int
                        | (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int) != 0
                    || (*cur).index.is_null()
                    || (*(*it).table).flags
                        & (1 as ecs_flags32_t) << 0 as ::core::ffi::c_uint == 0
                {} else {
                    __assert_fail(
                        b"(world->flags & ((1u << 2)|(1u << 4))) || !(cur->index) || !(it->table->flags & (1u << 0u))\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        443 as ::core::ffi::c_uint,
                        b"void EcsIdentifier_on_set(ecs_iter_t *)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
            if !((*world).flags
                & ((1 as ecs_flags32_t) << 2 as ::core::ffi::c_int
                    | (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int) != 0
                || *(*it).entities.offset(i as isize) != EcsFlecs)
            {
                ecs_assert_log_(
                    1 as int32_t,
                    b"(world->flags & (EcsWorldInit|EcsWorldFini)) || (it->entities[i] != EcsFlecs)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    447 as int32_t,
                    b"cannot rename flecs root module\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if (*world).flags
                    & ((1 as ecs_flags32_t) << 2 as ::core::ffi::c_int
                        | (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int) != 0
                    || *(*it).entities.offset(i as isize) != EcsFlecs
                {} else {
                    __assert_fail(
                        b"(world->flags & ((1u << 2)|(1u << 4))) || (it->entities[i] != EcsFlecs)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        447 as ::core::ffi::c_uint,
                        b"void EcsIdentifier_on_set(ecs_iter_t *)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
            if !((*world).flags
                & ((1 as ecs_flags32_t) << 2 as ::core::ffi::c_int
                    | (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int) != 0
                || *(*it).entities.offset(i as isize) != EcsFlecsCore)
            {
                ecs_assert_log_(
                    1 as int32_t,
                    b"(world->flags & (EcsWorldInit|EcsWorldFini)) || (it->entities[i] != EcsFlecsCore)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    451 as int32_t,
                    b"cannot rename flecs.core module\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if (*world).flags
                    & ((1 as ecs_flags32_t) << 2 as ::core::ffi::c_int
                        | (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int) != 0
                    || *(*it).entities.offset(i as isize) != EcsFlecsCore
                {} else {
                    __assert_fail(
                        b"(world->flags & ((1u << 2)|(1u << 4))) || (it->entities[i] != EcsFlecsCore)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        451 as ::core::ffi::c_uint,
                        b"void EcsIdentifier_on_set(ecs_iter_t *)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
            if has_parent as ::core::ffi::c_int != 0
                && (evt == EcsOnSet || !(*cur).index.is_null())
            {
                let mut cr_0: *mut ecs_component_record_t = flecs_components_get(
                    world,
                    ECS_PAIR
                        | (EcsChildOf << 32 as ::core::ffi::c_int)
                            .wrapping_add(
                                (*parents.offset(i as isize)).value as uint32_t as ecs_id_t,
                            ),
                );
                if cr_0.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        456 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_5: {
                    if !cr_0.is_null() {} else {
                        __assert_fail(
                            b"cr != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity_name.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            456 as ::core::ffi::c_uint,
                            b"void EcsIdentifier_on_set(ecs_iter_t *)\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                };
                index = flecs_component_name_index_ensure(world, cr_0);
            } else if has_parent {
                index = ::core::ptr::null_mut::<ecs_hashmap_t>();
            }
        }
        if !(*cur).index.is_null() && (*cur).index != index {
            (*cur).index = ::core::ptr::null_mut::<ecs_hashmap_t>();
            (*cur).index_hash = 0 as uint64_t;
        }
        if !(*cur).value.is_null() && evt == EcsOnSet {
            (*cur).length = strlen(name) as ecs_size_t;
            len = (*cur).length;
            (*cur).hash = flecs_hash(name as *const ::core::ffi::c_void, len);
            hash = (*cur).hash;
        } else {
            (*cur).length = 0 as ::core::ffi::c_int as ecs_size_t;
            len = (*cur).length;
            (*cur).hash = 0 as uint64_t;
            hash = (*cur).hash;
            (*cur).index = ::core::ptr::null_mut::<ecs_hashmap_t>();
        }
        if !index.is_null() {
            let mut index_hash: uint64_t = (*cur).index_hash;
            let mut e: ecs_entity_t = *(*it).entities.offset(i as isize);
            if hash != index_hash {
                if index_hash != 0 {
                    flecs_name_index_remove(index, e as uint64_t, index_hash);
                }
                if hash != 0 {
                    if kind == EcsSymbol || kind == EcsAlias {
                        let mut existing: uint64_t = flecs_name_index_find(
                            index,
                            name,
                            len,
                            hash,
                        );
                        if existing != 0 && existing != e {
                            ecs_abort_(
                                8 as int32_t,
                                b"/home/runner/work/flecs/flecs/src/entity_name.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                497 as int32_t,
                                b"conflicting %s '%s' (existing = %u, new = %u)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                if kind == EcsSymbol {
                                    b"symbol\0" as *const u8 as *const ::core::ffi::c_char
                                } else {
                                    b"alias\0" as *const u8 as *const ::core::ffi::c_char
                                },
                                name,
                                existing as uint32_t,
                                e as uint32_t,
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                            abort();
                        }
                    }
                    flecs_name_index_ensure(index, e as uint64_t, name, len, hash);
                    (*cur).index_hash = hash;
                    (*cur).index = index;
                }
            } else if !flecs_name_index_update_name(index, e as uint64_t, hash, name)
                && kind == EcsName
            {
                flecs_name_index_ensure(index, e as uint64_t, name, len, hash);
                (*cur).index_hash = hash;
                (*cur).index = index;
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_reparent_name_index_intern(
    mut entities: *const ecs_entity_t,
    mut src_index: *mut ecs_hashmap_t,
    mut dst_index: *mut ecs_hashmap_t,
    mut names: *mut EcsIdentifier,
    mut count: int32_t,
) {
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut e: ecs_entity_t = *entities.offset(i as isize);
        let mut name: *mut EcsIdentifier = names.offset(i as isize)
            as *mut EcsIdentifier;
        if !(e != EcsFlecs) {
            ecs_assert_log_(
                1 as int32_t,
                b"e != EcsFlecs\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                529 as int32_t,
                b"cannot reparent flecs root module\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if e != EcsFlecs {} else {
                __assert_fail(
                    b"e != EcsFlecs\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    529 as ::core::ffi::c_uint,
                    b"void flecs_reparent_name_index_intern(const ecs_entity_t *, ecs_hashmap_t *, ecs_hashmap_t *, EcsIdentifier *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(e != EcsFlecsCore) {
            ecs_assert_log_(
                1 as int32_t,
                b"e != EcsFlecsCore\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                531 as int32_t,
                b"cannot reparent flecs.core module\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if e != EcsFlecsCore {} else {
                __assert_fail(
                    b"e != EcsFlecsCore\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    531 as ::core::ffi::c_uint,
                    b"void flecs_reparent_name_index_intern(const ecs_entity_t *, ecs_hashmap_t *, ecs_hashmap_t *, EcsIdentifier *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut index_hash: uint64_t = (*name).index_hash;
        if index_hash != 0 {
            flecs_name_index_remove(src_index, e as uint64_t, index_hash);
        }
        if !dst_index.is_null() {
            let mut name_str: *const ::core::ffi::c_char = (*name).value;
            if !name_str.is_null() {
                if (*name).hash == 0 as uint64_t {
                    (*name).length = strlen(name_str) as ecs_size_t;
                    (*name).hash = flecs_hash(
                        name_str as *const ::core::ffi::c_void,
                        (*name).length,
                    );
                }
                if !((*name).hash != 0 as uint64_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"name->hash != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        546 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_1: {
                    if (*name).hash != 0 as uint64_t {} else {
                        __assert_fail(
                            b"name->hash != 0\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity_name.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            546 as ::core::ffi::c_uint,
                            b"void flecs_reparent_name_index_intern(const ecs_entity_t *, ecs_hashmap_t *, ecs_hashmap_t *, EcsIdentifier *, int32_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                flecs_name_index_ensure(
                    dst_index,
                    e as uint64_t,
                    name_str,
                    (*name).length,
                    (*name).hash,
                );
                (*name).index = dst_index;
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_reparent_name_index(
    mut world: *mut ecs_world_t,
    mut dst: *mut ecs_table_t,
    mut src: *mut ecs_table_t,
    mut offset: int32_t,
    mut count: int32_t,
) {
    if dst.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"dst != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            563 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !dst.is_null() {} else {
            __assert_fail(
                b"dst != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                563 as ::core::ffi::c_uint,
                b"void flecs_reparent_name_index(ecs_world_t *, ecs_table_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*dst).flags & EcsTableHasName as ecs_flags32_t == 0 {
        return;
    }
    if src.is_null() {
        src = &raw mut (*world).store.root;
    }
    let mut src_index: *mut ecs_hashmap_t = flecs_table_get_name_index(world, src);
    let mut dst_index: *mut ecs_hashmap_t = flecs_table_get_name_index(world, dst);
    if src_index == dst_index {
        return;
    }
    let mut names: *mut EcsIdentifier = ecs_table_get_id(
        world,
        dst,
        ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsName as uint32_t as ecs_id_t),
        offset,
    ) as *mut EcsIdentifier;
    if names.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"names != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            585 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !names.is_null() {} else {
            __assert_fail(
                b"names != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                585 as ::core::ffi::c_uint,
                b"void flecs_reparent_name_index(ecs_world_t *, ecs_table_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_reparent_name_index_intern(
        (ecs_table_entities
            as unsafe extern "C" fn(*const ecs_table_t) -> *const ecs_entity_t)(dst)
            .offset(offset as isize) as *const ecs_entity_t,
        src_index,
        dst_index,
        names,
        count,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_unparent_name_index(
    mut world: *mut ecs_world_t,
    mut src: *mut ecs_table_t,
    mut dst: *mut ecs_table_t,
    mut offset: int32_t,
    mut count: int32_t,
) {
    if (*src).flags & EcsTableHasName as ecs_flags32_t == 0 {
        return;
    }
    if dst.is_null() || (*dst).flags & EcsTableHasName as ecs_flags32_t == 0 {
        return;
    }
    let mut src_index: *mut ecs_hashmap_t = flecs_table_get_name_index(world, src);
    let mut dst_index: *mut ecs_hashmap_t = if !dst.is_null() {
        flecs_table_get_name_index(world, dst)
    } else {
        ::core::ptr::null_mut::<ecs_hashmap_t>()
    };
    if src_index.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"src_index != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            612 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !src_index.is_null() {} else {
            __assert_fail(
                b"src_index != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                612 as ::core::ffi::c_uint,
                b"void flecs_unparent_name_index(ecs_world_t *, ecs_table_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut names: *mut EcsIdentifier = ecs_table_get_id(
        world,
        src,
        ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsName as uint32_t as ecs_id_t),
        offset,
    ) as *mut EcsIdentifier;
    if names.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"names != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            616 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !names.is_null() {} else {
            __assert_fail(
                b"names != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                616 as ::core::ffi::c_uint,
                b"void flecs_unparent_name_index(ecs_world_t *, ecs_table_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_reparent_name_index_intern(
        (ecs_table_entities
            as unsafe extern "C" fn(*const ecs_table_t) -> *const ecs_entity_t)(src)
            .offset(offset as isize) as *const ecs_entity_t,
        src_index,
        dst_index,
        names,
        count,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_path_w_sep_buf(
    mut world: *const ecs_world_t,
    mut parent: ecs_entity_t,
    mut child: ecs_entity_t,
    mut sep: *const ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
    mut buf: *mut ecs_strbuf_t,
    mut escape: bool,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            633 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                633 as ::core::ffi::c_uint,
                b"void ecs_get_path_w_sep_buf(const ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, ecs_strbuf_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if buf.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"buf != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            634 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !buf.is_null() {} else {
            __assert_fail(
                b"buf != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                634 as ::core::ffi::c_uint,
                b"void ecs_get_path_w_sep_buf(const ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, ecs_strbuf_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    if child == EcsWildcard {
        ecs_strbuf_appendch(buf, '*' as i32 as ::core::ffi::c_char);
        return;
    }
    if child == EcsAny {
        ecs_strbuf_appendch(buf, '_' as i32 as ::core::ffi::c_char);
        return;
    }
    if sep.is_null() {
        sep = b".\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if child == 0 || parent != child {
        flecs_path_append(world, parent, child, sep, prefix, buf, escape);
    } else {
        ecs_strbuf_appendstrn(
            buf,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as int32_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_path_w_sep(
    mut world: *const ecs_world_t,
    mut parent: ecs_entity_t,
    mut child: ecs_entity_t,
    mut sep: *const ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    ecs_get_path_w_sep_buf(
        world,
        parent,
        child,
        sep,
        prefix,
        &raw mut buf,
        false_0 != 0,
    );
    return ecs_strbuf_get(&raw mut buf);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_lookup_child(
    mut world: *const ecs_world_t,
    mut parent: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            679 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                679 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_lookup_child(const ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    return flecs_lookup_child_n(
        world,
        parent,
        name,
        strlen(name) as ecs_size_t,
        0 as uint64_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_lookup(
    mut world: *const ecs_world_t,
    mut path: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    return ecs_lookup_path_w_sep(
        world,
        0 as ecs_entity_t,
        path,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_lookup_symbol(
    mut world: *const ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut lookup_as_path: bool,
    mut recursive: bool,
) -> ecs_entity_t {
    if name.is_null() {
        return 0 as ecs_entity_t;
    }
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            704 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                704 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_lookup_symbol(const ecs_world_t *, const char *, _Bool, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut e: ecs_entity_t = 0 as ecs_entity_t;
    if lookup_as_path {
        e = ecs_lookup_path_w_sep(
            world,
            0 as ecs_entity_t,
            name,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            recursive,
        );
    }
    if e == 0 {
        e = flecs_name_index_find(
            &raw const (*world).symbols,
            name,
            0 as ecs_size_t,
            0 as uint64_t,
        ) as ecs_entity_t;
    }
    return e;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_lookup_path_w_sep(
    mut world: *const ecs_world_t,
    mut parent: ecs_entity_t,
    mut path: *const ::core::ffi::c_char,
    mut sep: *const ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
    mut recursive: bool,
) -> ecs_entity_t {
    if path.is_null() {
        return 0 as ecs_entity_t;
    }
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            733 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                733 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_lookup_path_w_sep(const ecs_world_t *, ecs_entity_t, const char *, const char *, const char *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(parent == 0 || ecs_is_valid(world, parent) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"!parent || ecs_is_valid(world, parent)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            735 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if parent == 0 || ecs_is_valid(world, parent) as ::core::ffi::c_int != 0
        {} else {
            __assert_fail(
                b"!parent || ecs_is_valid(world, parent)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                735 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_lookup_path_w_sep(const ecs_world_t *, ecs_entity_t, const char *, const char *, const char *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *const ecs_world_t = world;
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut e: ecs_entity_t = flecs_get_builtin(path);
    if e != 0 {
        return e;
    }
    e = flecs_name_index_find(
        &raw const (*world).aliases,
        path,
        0 as ecs_size_t,
        0 as uint64_t,
    ) as ecs_entity_t;
    if e != 0 {
        return e;
    }
    let mut buff: [::core::ffi::c_char; 64] = [0; 64];
    let mut elem: *mut ::core::ffi::c_char = &raw mut buff as *mut ::core::ffi::c_char;
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut size: int32_t = ECS_NAME_BUFFER_LENGTH as int32_t;
    let mut cur: ecs_entity_t = 0;
    let mut lookup_path_search: bool = false_0 != 0;
    let mut lookup_path: *const ecs_entity_t = ::core::ptr::null::<ecs_entity_t>();
    let mut lookup_path_cur: *const ecs_entity_t = ::core::ptr::null::<ecs_entity_t>();
    if sep.is_null() {
        sep = b".\0" as *const u8 as *const ::core::ffi::c_char;
    }
    let mut error: bool = false_0 != 0;
    parent = flecs_get_parent_from_path(
        stage,
        parent,
        &raw mut path,
        sep,
        prefix,
        true_0 != 0,
        &raw mut error,
    );
    if error {
        return 0 as ecs_entity_t;
    }
    if parent != 0
        && {
            parent = ecs_get_alive(world, parent);
            parent == 0
        }
    {
        return 0 as ecs_entity_t;
    }
    if *path.offset(0 as ::core::ffi::c_int as isize) == 0 {
        return parent;
    }
    if *sep.offset(0 as ::core::ffi::c_int as isize) == 0 {
        return ecs_lookup_child(world, parent, path);
    }
    let mut sep_len: ecs_size_t = strlen(sep) as ecs_size_t;
    let mut sep0: ::core::ffi::c_char = *sep.offset(0 as ::core::ffi::c_int as isize);
    let mut has_escape: bool = !strchr(path, '\\' as i32).is_null();
    let mut path_len: ecs_size_t = 0 as ecs_size_t;
    let mut path_hash: uint64_t = 0 as uint64_t;
    if !has_escape && strchr(path, sep0 as ::core::ffi::c_int).is_null() {
        path_len = strlen(path) as ecs_size_t;
        path_hash = flecs_hash(path as *const ::core::ffi::c_void, path_len);
    }
    loop {
        cur = parent;
        ptr = path;
        if path_len != 0 {
            cur = flecs_lookup_child_n(world, cur, path, path_len, path_hash);
            cur == 0;
        } else if !has_escape {
            while !ptr.is_null() {
                let mut len: ecs_size_t = 0;
                let mut next: *const ::core::ffi::c_char = flecs_path_elem_n(
                    ptr,
                    sep,
                    sep_len,
                    &raw mut len,
                );
                if len == 0 && next.is_null() {
                    break;
                }
                cur = flecs_lookup_child_n(world, cur, ptr, len, 0 as uint64_t);
                if cur == 0 {
                    break;
                }
                ptr = next;
            }
        } else {
            loop {
                ptr = flecs_path_elem(ptr, sep, &raw mut elem, &raw mut size);
                if ptr.is_null() {
                    break;
                }
                cur = ecs_lookup_child(world, cur, elem);
                if cur == 0 {
                    break;
                }
            }
        }
        if !(cur == 0 && recursive as ::core::ffi::c_int != 0) {
            break;
        }
        if !lookup_path_search {
            if parent != 0 {
                parent = ecs_get_target(world, parent, EcsChildOf, 0 as int32_t);
                continue;
            } else {
                lookup_path_search = true_0 != 0;
                lookup_path = ecs_get_lookup_path(stage);
                lookup_path_cur = lookup_path;
                while !lookup_path_cur.is_null() && *lookup_path_cur != 0 {
                    lookup_path_cur = lookup_path_cur.offset(1);
                }
            }
        }
        if !lookup_path_search {
            break;
        }
        if !(lookup_path_cur != lookup_path) {
            break;
        }
        lookup_path_cur = lookup_path_cur.offset(-1);
        parent = *lookup_path_cur.offset(0 as ::core::ffi::c_int as isize);
    }
    if elem != &raw mut buff as *mut ::core::ffi::c_char {
        ecs_os_api
            .free_
            .expect("non-null function pointer")(elem as *mut ::core::ffi::c_void);
    }
    return cur;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_scope(
    mut world: *mut ecs_world_t,
    mut scope: ecs_entity_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            862 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                862 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_set_scope(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut cur: ecs_entity_t = (*stage).scope;
    (*stage).scope = scope;
    return cur;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_scope(mut world: *const ecs_world_t) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            876 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                876 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_scope(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *const ecs_stage_t = flecs_stage_from_readonly_world(world);
    return (*stage).scope;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_lookup_path(
    mut world: *mut ecs_world_t,
    mut lookup_path: *const ecs_entity_t,
) -> *mut ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            887 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                887 as ::core::ffi::c_uint,
                b"ecs_entity_t *ecs_set_lookup_path(ecs_world_t *, const ecs_entity_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut cur: *mut ecs_entity_t = (*stage).lookup_path as uintptr_t
        as *mut ecs_entity_t;
    (*stage).lookup_path = lookup_path;
    return cur;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_lookup_path(
    mut world: *const ecs_world_t,
) -> *mut ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            902 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                902 as ::core::ffi::c_uint,
                b"ecs_entity_t *ecs_get_lookup_path(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *const ecs_stage_t = flecs_stage_from_readonly_world(world);
    return (*stage).lookup_path as uintptr_t as *mut ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_name_prefix(
    mut world: *mut ecs_world_t,
    mut prefix: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            914 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                914 as ::core::ffi::c_uint,
                b"const char *ecs_set_name_prefix(ecs_world_t *, const char *)\0"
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
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            914 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                914 as ::core::ffi::c_uint,
                b"const char *ecs_set_name_prefix(ecs_world_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut old_prefix: *const ::core::ffi::c_char = (*world).info.name_prefix;
    (*world).info.name_prefix = prefix;
    return old_prefix;
}
unsafe extern "C" fn flecs_add_path(
    mut world: *mut ecs_world_t,
    mut defer_suspend: bool,
    mut parent: ecs_entity_t,
    mut entity: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) {
    let mut srs: ecs_suspend_readonly_state_t = ecs_suspend_readonly_state_t {
        is_readonly: false,
        scope: 0,
    };
    let mut real_world: *mut ecs_world_t = ::core::ptr::null_mut::<ecs_world_t>();
    if defer_suspend {
        real_world = flecs_suspend_readonly(world, &raw mut srs);
        if real_world.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"real_world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                931 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !real_world.is_null() {} else {
                __assert_fail(
                    b"real_world != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    931 as ::core::ffi::c_uint,
                    b"void flecs_add_path(ecs_world_t *, _Bool, ecs_entity_t, ecs_entity_t, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    let mut stage_world: *mut ecs_world_t = world;
    if defer_suspend {
        world = real_world;
    }
    if parent != 0 {
        ecs_add_id(
            world,
            entity,
            ECS_PAIR
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(parent as uint32_t as ecs_id_t),
        );
    }
    ecs_set_name(world, entity, name);
    if defer_suspend {
        let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut stage_world);
        flecs_resume_readonly(real_world, &raw mut srs);
        flecs_defer_path(stage, parent, entity, name);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_add_path_w_sep(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut parent: ecs_entity_t,
    mut path: *const ::core::ffi::c_char,
    mut sep: *const ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            960 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                960 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_add_path_w_sep(ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, const char *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut real_world: *const ecs_world_t = world;
    if flecs_poly_is_(
        world as *const ::core::ffi::c_void,
        ecs_stage_t_magic as int32_t,
    ) {
        real_world = ecs_get_world(world as *const ::core::ffi::c_void);
    }
    if sep.is_null() {
        sep = b".\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if path.is_null() {
        if entity == 0 {
            entity = ecs_new(world);
        }
        if parent != 0 {
            ecs_add_id(
                world,
                entity,
                ECS_PAIR
                    | (EcsChildOf << 32 as ::core::ffi::c_int)
                        .wrapping_add(parent as uint32_t as ecs_id_t),
            );
        }
        return entity;
    }
    let mut root_path: bool = flecs_is_root_path(path, prefix);
    let mut error: bool = false_0 != 0;
    parent = flecs_get_parent_from_path(
        world,
        parent,
        &raw mut path,
        sep,
        prefix,
        entity == 0,
        &raw mut error,
    );
    if error {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            988 as int32_t,
            b"invalid identifier: '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        return 0 as ecs_entity_t;
    }
    let mut buff: [::core::ffi::c_char; 64] = [0; 64];
    let mut ptr: *const ::core::ffi::c_char = path;
    let mut elem: *mut ::core::ffi::c_char = &raw mut buff as *mut ::core::ffi::c_char;
    let mut size: int32_t = ECS_NAME_BUFFER_LENGTH as int32_t;
    let mut suspend_defer: bool = ecs_is_stage(world) as ::core::ffi::c_int != 0
        && (*real_world).flags & EcsWorldMultiThreaded as ecs_flags32_t == 0;
    let mut cur: ecs_entity_t = parent;
    let mut cur_parent: ecs_entity_t = parent;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if *sep.offset(0 as ::core::ffi::c_int as isize) != 0 {
        loop {
            ptr = flecs_path_elem(ptr, sep, &raw mut elem, &raw mut size);
            if ptr.is_null() {
                break;
            }
            let mut e: ecs_entity_t = ecs_lookup_child(world, cur, elem);
            if !name.is_null() {
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(name as *mut ::core::ffi::c_void);
            }
            name = ecs_os_strdup_(elem);
            if e == 0 {
                let mut last_elem: bool = false_0 != 0;
                if flecs_path_elem(
                        ptr,
                        sep,
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                        ::core::ptr::null_mut::<ecs_size_t>(),
                    )
                    .is_null()
                {
                    e = entity;
                    last_elem = true_0 != 0;
                }
                if e == 0 {
                    if last_elem {
                        let mut prev: ecs_entity_t = ecs_set_scope(
                            world,
                            0 as ecs_entity_t,
                        );
                        let mut fresh1: ecs_entity_desc_t = ecs_entity_desc_t {
                            _canary: 0 as int32_t,
                            id: 0,
                            parent: 0,
                            name: ::core::ptr::null::<::core::ffi::c_char>(),
                            sep: ::core::ptr::null::<::core::ffi::c_char>(),
                            root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
                            symbol: ::core::ptr::null::<::core::ffi::c_char>(),
                            use_low_id: false,
                        };
                        e = ecs_entity_init(world, &raw mut fresh1);
                        ecs_set_scope(world, prev);
                    } else {
                        e = ecs_new(world);
                    }
                }
                if cur == 0 && last_elem as ::core::ffi::c_int != 0
                    && root_path as ::core::ffi::c_int != 0
                {
                    ecs_remove_id(
                        world,
                        e,
                        ECS_PAIR
                            | (EcsChildOf << 32 as ::core::ffi::c_int)
                                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                    );
                }
                flecs_add_path(world, suspend_defer, cur, e, name);
            }
            cur_parent = cur;
            cur = e;
        }
        if entity != 0 && cur != entity {
            flecs_add_path(world, suspend_defer, cur_parent, entity, name);
            cur = entity;
        }
        if !name.is_null() {
            ecs_os_api
                .free_
                .expect("non-null function pointer")(name as *mut ::core::ffi::c_void);
        }
        if elem != &raw mut buff as *mut ::core::ffi::c_char {
            ecs_os_api
                .free_
                .expect("non-null function pointer")(elem as *mut ::core::ffi::c_void);
        }
    } else {
        flecs_add_path(world, suspend_defer, parent, entity, path);
    }
    return cur;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_new_from_path_w_sep(
    mut world: *mut ecs_world_t,
    mut parent: ecs_entity_t,
    mut path: *const ::core::ffi::c_char,
    mut sep: *const ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    return ecs_add_path_w_sep(world, 0 as ecs_entity_t, parent, path, sep, prefix);
}
unsafe extern "C" fn flecs_get_identifier(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut tag: ecs_entity_t,
) -> *const ::core::ffi::c_char {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1082 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1082 as ::core::ffi::c_uint,
                b"const char *flecs_get_identifier(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_is_alive(world, entity) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1083 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_is_alive(world, entity) {} else {
            __assert_fail(
                b"ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1083 as ::core::ffi::c_uint,
                b"const char *flecs_get_identifier(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ptr: *const EcsIdentifier = ecs_get_id(
        world,
        entity,
        ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(tag as uint32_t as ecs_id_t),
    ) as *const EcsIdentifier;
    if !ptr.is_null() {
        return (*ptr).value
    } else {
        return ::core::ptr::null::<::core::ffi::c_char>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_name(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> *const ::core::ffi::c_char {
    return flecs_get_identifier(world, entity, EcsName);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_symbol(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> *const ::core::ffi::c_char {
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    if ecs_owns_id(
        world,
        entity,
        ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsSymbol as uint32_t as ecs_id_t),
    ) {
        return flecs_get_identifier(world, entity, EcsSymbol)
    } else {
        return ::core::ptr::null::<::core::ffi::c_char>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_set_identifier(
    mut world: *mut ecs_world_t,
    mut stage: *mut ecs_stage_t,
    mut entity: ecs_entity_t,
    mut tag: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1124 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1124 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_set_identifier(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t || !name.is_null()) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0 || name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1125 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 as ecs_entity_t || !name.is_null() {} else {
            __assert_fail(
                b"entity != 0 || name != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1125 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_set_identifier(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if entity == 0 {
        entity = ecs_new(world);
    }
    if name.is_null() {
        ecs_remove_id(
            world,
            entity,
            ECS_PAIR
                | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                    .wrapping_add(tag as uint32_t as ecs_id_t),
        );
        return entity;
    }
    let mut ptr: *mut EcsIdentifier = ecs_ensure_id(
        world,
        entity,
        ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(tag as uint32_t as ecs_id_t),
        ::core::mem::size_of::<EcsIdentifier>() as size_t,
    ) as *mut EcsIdentifier;
    if ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1137 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !ptr.is_null() {} else {
            __assert_fail(
                b"ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity_name.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1137 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_set_identifier(ecs_world_t *, ecs_stage_t *, ecs_entity_t, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if tag == EcsName && !stage.is_null() {
        flecs_defer_path(stage, 0 as ecs_entity_t, entity, name);
    }
    let mut old: *mut ::core::ffi::c_char = (*ptr).value;
    (*ptr).value = ecs_os_strdup_(name);
    ecs_modified_id(
        world,
        entity,
        ECS_PAIR
            | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(tag as uint32_t as ecs_id_t),
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(old as *mut ::core::ffi::c_void);
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_name(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    if entity == 0 {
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
        return ecs_entity_init(world, &raw mut fresh0);
    }
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if deferred as ::core::ffi::c_int != 0 && !name.is_null() {
        flecs_defer_path(stage, 0 as ecs_entity_t, entity, name);
    } else {
        flecs_set_identifier(
            if deferred as ::core::ffi::c_int != 0 {
                stage as *mut ecs_world_t
            } else {
                world
            },
            ::core::ptr::null_mut::<ecs_stage_t>(),
            entity,
            EcsName,
            name,
        );
    }
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_symbol(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    return flecs_set_identifier(
        world,
        ::core::ptr::null_mut::<ecs_stage_t>(),
        entity,
        EcsSymbol,
        name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_alias(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) {
    flecs_set_identifier(
        world,
        ::core::ptr::null_mut::<ecs_stage_t>(),
        entity,
        EcsAlias,
        name,
    );
}

use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_remove(vec: *mut ecs_vec_t, size: ecs_size_t, elem: int32_t);
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_get_deref_(
        map: *const ecs_map_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_insert(map: *mut ecs_map_t, key: ecs_map_key_t, value: ecs_map_val_t);
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    fn ecs_strbuf_reset(buffer: *mut ecs_strbuf_t);
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strset(
        str: *mut *mut ::core::ffi::c_char,
        value: *const ::core::ffi::c_char,
    );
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
    fn flecs_hashmap_init_(
        hm: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        value_size: ecs_size_t,
        hash: ecs_hash_value_action_t,
        compare: ecs_compare_action_t,
        allocator: *mut ecs_allocator_t,
    );
    fn flecs_hashmap_fini(map: *mut ecs_hashmap_t);
    fn flecs_hashmap_get_(
        map: *const ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_hashmap_ensure_(
        map: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> flecs_hashmap_result_t;
    fn flecs_hashmap_remove_w_hash_(
        map: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
        hash: uint64_t,
    );
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static EcsChildOf: ecs_entity_t;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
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
    fn ecs_lookup_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        path: *const ::core::ffi::c_char,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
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
    fn ecs_get_typeid(world: *const ecs_world_t, component: ecs_id_t) -> ecs_entity_t;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_each_id(world: *const ecs_world_t, component: ecs_id_t) -> ecs_iter_t;
    fn ecs_each_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_children(world: *const ecs_world_t, parent: ecs_entity_t) -> ecs_iter_t;
    fn ecs_children_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_iter_fini(it: *mut ecs_iter_t);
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
    static mut FLECS_IDEcsScriptID_: ecs_entity_t;
    static mut EcsScriptTemplate: ecs_entity_t;
    fn ecs_script_reload(
        world: *mut ecs_world_t,
        script: ecs_entity_t,
        code: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_hash(data: *const ::core::ffi::c_void, length: ecs_size_t) -> uint64_t;
    static mut FLECS_IDEcsScriptVisitorID_: ecs_entity_t;
    fn flecs_expr_visit_eval(
        script: *const ecs_script_t,
        node: *mut ecs_expr_node_t,
        desc: *const ecs_expr_eval_desc_t,
        out: *mut ecs_value_t,
    ) -> ::core::ffi::c_int;
    static mut FLECS_IDEcsScriptTemplateRootID_: ecs_entity_t;
    fn flecs_script_visit_scopes(
        node: *mut ecs_script_node_t,
        action: flecs_script_scope_action_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn flecs_script_ptr_to_expr_precise(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *const ::core::ffi::c_void,
        positional: bool,
    ) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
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
pub type int8_t = __int8_t;
pub type int16_t = __int16_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
pub struct ecs_script_runtime_t {
    pub parent: *mut ecs_script_runtime_t,
    pub allocator: *mut ecs_allocator_t,
    pub expr_stack: *mut ecs_expr_stack_t,
    pub stack: ecs_stack_t,
    pub using: ecs_vec_t,
    pub with: ecs_vec_t,
    pub annot: ecs_vec_t,
    pub pending_resolves: ecs_vec_t,
    pub ir_vms: ecs_vec_t,
    pub call_runtimes: ecs_vec_t,
    pub pending: ecs_vec_t,
    pub pending_marker: bool,
    pub pending_active: bool,
    pub async_tasks: ecs_vec_t,
    pub async_progressing: bool,
    pub current_tag: ecs_id_t,
    pub error_name: *mut ::core::ffi::c_char,
    pub include_depth: int32_t,
    pub include_nesting: int32_t,
    pub template_depth: int32_t,
    pub eval_depth: int32_t,
    pub resolving: bool,
    pub error: bool,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_stack_t {
    pub values: [ecs_expr_value_t; 256],
    pub frames: [ecs_expr_stack_frame_t; 256],
    pub stack: ecs_stack_t,
    pub frame: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_stack_frame_t {
    pub page: *mut ecs_stack_page_t,
    pub page_sp: int32_t,
    pub sp: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_value_t {
    pub value: ecs_value_t,
    pub type_info: *const ecs_type_info_t,
    pub owned: bool,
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
    pub iter: C2RustUnnamed_0,
    pub entity_iter: *mut ::core::ffi::c_void,
    pub stack_cursor: *mut ecs_stack_cursor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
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
pub struct ecs_hashmap_t {
    pub hash: ecs_hash_value_action_t,
    pub compare: ecs_compare_action_t,
    pub key_size: ecs_size_t,
    pub value_size: ecs_size_t,
    pub value_offset: ecs_size_t,
    pub bucket_size: ecs_size_t,
    pub impl_0: ecs_map_t,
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
pub struct ecs_table_cache_t {
    pub index: ecs_map_t,
    pub records: ecs_vec_t,
    pub queryable_count: int32_t,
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
pub struct ecs_value_t {
    pub type_0: ecs_entity_t,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stage_allocators_t {
    pub iter_stack: ecs_stack_t,
    pub cmd_entry_chunk: ecs_block_allocator_t,
    pub query_impl: ecs_block_allocator_t,
    pub query_cache: ecs_block_allocator_t,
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
pub struct flecs_hashmap_result_t {
    pub key: *mut ::core::ffi::c_void,
    pub value: *mut ::core::ffi::c_void,
    pub hash: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_t {
    pub script: *mut ecs_script_impl_t,
    pub props: ecs_script_template_vars_t,
    pub muts: ecs_script_template_vars_t,
    pub node: *mut ecs_script_template_node_t,
    pub using_: ecs_vec_t,
    pub vars: *mut ecs_script_vars_t,
    pub capture_sp: ecs_vec_t,
    pub capture_input: ecs_vec_t,
    pub members: ecs_vec_t,
    pub type_info: *const ecs_type_info_t,
    pub annot: ecs_vec_t,
    pub refs: ecs_vec_t,
    pub async_input: uint64_t,
    pub symbol_offset: int32_t,
    pub symbol_count: int32_t,
    pub root_symbol: int32_t,
    pub input_count: int32_t,
    pub computed_count: int32_t,
    pub scope_count: int32_t,
    pub component_count: int32_t,
    pub for_count: int32_t,
    pub inherited_count: int32_t,
    pub inherited_mut_count: int32_t,
    pub base: ecs_entity_t,
    pub parent_type: ecs_entity_t,
    pub parent_sp: int32_t,
    pub refcount: int32_t,
    pub generation: int32_t,
    pub non_fragmenting_parent: bool,
    pub has_interface_members: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_vars_t {
    pub parent: *mut ecs_script_vars_t,
    pub sp: int32_t,
    pub var_index: ecs_hashmap_t,
    pub vars: ecs_vec_t,
    pub world: *const ecs_world_t,
    pub stack: *mut ecs_stack_t,
    pub cursor: *mut ecs_stack_cursor_t,
    pub allocator: *mut ecs_allocator_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_node_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub base: *const ::core::ffi::c_char,
    pub eval_base: ecs_entity_t,
    pub parent: *const ::core::ffi::c_char,
    pub eval_parent: ecs_entity_t,
    pub scope: *mut ecs_script_scope_t,
    pub symbol: int32_t,
    pub symbol_offset: int32_t,
    pub symbol_count: int32_t,
    pub root_symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_scope_t {
    pub node: ecs_script_node_t,
    pub stmts: ecs_vec_t,
    pub parent: *mut ecs_script_scope_t,
    pub alternative: *mut ecs_script_scope_t,
    pub open: *const ::core::ffi::c_char,
    pub scope_slot: int32_t,
    pub components: ecs_vec_t,
    pub set_components: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_node_t {
    pub kind: ecs_script_node_kind_t,
    pub alloc_size: ecs_size_t,
    pub pos: *const ::core::ffi::c_char,
    pub end: *const ::core::ffi::c_char,
    pub input: uint64_t,
    pub direct_input: uint64_t,
    pub internal: uint64_t,
    pub direct_internal: uint64_t,
    pub skip: bool,
    pub region: int32_t,
}
pub type ecs_script_node_kind_t = ::core::ffi::c_uint;
pub const EcsAstAssign: ecs_script_node_kind_t = 26;
pub const EcsAstWhile: ecs_script_node_kind_t = 25;
pub const EcsAstAsync: ecs_script_node_kind_t = 24;
pub const EcsAstContinue: ecs_script_node_kind_t = 23;
pub const EcsAstTry: ecs_script_node_kind_t = 22;
pub const EcsAstAwait: ecs_script_node_kind_t = 21;
pub const EcsAstFunction: ecs_script_node_kind_t = 20;
pub const EcsAstInclude: ecs_script_node_kind_t = 19;
pub const EcsAstFor: ecs_script_node_kind_t = 18;
pub const EcsAstIf: ecs_script_node_kind_t = 17;
pub const EcsAstPairScope: ecs_script_node_kind_t = 16;
pub const EcsAstEntity: ecs_script_node_kind_t = 15;
pub const EcsAstExportMut: ecs_script_node_kind_t = 14;
pub const EcsAstExportConst: ecs_script_node_kind_t = 13;
pub const EcsAstConst: ecs_script_node_kind_t = 12;
pub const EcsAstMut: ecs_script_node_kind_t = 11;
pub const EcsAstProp: ecs_script_node_kind_t = 10;
pub const EcsAstTemplate: ecs_script_node_kind_t = 9;
pub const EcsAstAnnotation: ecs_script_node_kind_t = 8;
pub const EcsAstModule: ecs_script_node_kind_t = 7;
pub const EcsAstUsing: ecs_script_node_kind_t = 6;
pub const EcsAstWith: ecs_script_node_kind_t = 5;
pub const EcsAstWithComponent: ecs_script_node_kind_t = 4;
pub const EcsAstWithTag: ecs_script_node_kind_t = 3;
pub const EcsAstComponent: ecs_script_node_kind_t = 2;
pub const EcsAstTag: ecs_script_node_kind_t = 1;
pub const EcsAstScope: ecs_script_node_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_vars_t {
    pub type_0: ecs_entity_t,
    pub defaults: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_impl_t {
    pub pub_0: ecs_script_t,
    pub entity: ecs_entity_t,
    pub allocator: ecs_allocator_t,
    pub root: *mut ecs_script_scope_t,
    pub expr: *mut ecs_expr_node_t,
    pub token_buffer: *mut ::core::ffi::c_char,
    pub token_remaining: *mut ::core::ffi::c_char,
    pub next_token: *const ::core::ffi::c_char,
    pub token_buffer_size: int32_t,
    pub refcount: int32_t,
    pub task_refcount: int32_t,
    pub async_tasks: ecs_vec_t,
    pub refs: ecs_vec_t,
    pub run_refs: ecs_vec_t,
    pub state: ecs_script_state_t,
    pub regions: ecs_vec_t,
    pub unresolved_refs: ecs_vec_t,
    pub unresolved_component_refs: ecs_vec_t,
    pub skip_unknown_warned: ecs_vec_t,
    pub ir: *mut ecs_script_ir_t,
    pub entity_index: ecs_map_t,
    pub entity_index_visit: int32_t,
    pub entity_index_valid: bool,
    pub line_index: ecs_vec_t,
    pub line_index_code: *const ::core::ffi::c_char,
    pub line_index_len: int32_t,
    pub input_count: int32_t,
    pub evaluating: bool,
    pub compiled: bool,
    pub skip_unknown: bool,
    pub ir_enabled: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_t {
    pub ops: ecs_vec_t,
    pub ids: ecs_vec_t,
    pub catches: ecs_vec_t,
    pub entries: ecs_vec_t,
    pub entry_index: ecs_map_t,
    pub root_entry: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_state_t {
    pub symbol_slots: ecs_vec_t,
    pub component_slots: ecs_vec_t,
    pub scope_slots: ecs_vec_t,
    pub for_slots: ecs_vec_t,
    pub computed: ecs_vec_t,
    pub visit: int32_t,
    pub initialized: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_node_t {
    pub kind: ecs_expr_node_kind_t,
    pub alloc_size: ecs_size_t,
    pub type_0: ecs_entity_t,
    pub type_info: *const ecs_type_info_t,
    pub pos: *const ::core::ffi::c_char,
    pub end: *const ::core::ffi::c_char,
}
pub type ecs_expr_node_kind_t = ::core::ffi::c_uint;
pub const EcsExprScript: ecs_expr_node_kind_t = 22;
pub const EcsExprNew: ecs_expr_node_kind_t = 21;
pub const EcsExprRange: ecs_expr_node_kind_t = 20;
pub const EcsExprMatch: ecs_expr_node_kind_t = 19;
pub const EcsExprCastNumber: ecs_expr_node_kind_t = 18;
pub const EcsExprCast: ecs_expr_node_kind_t = 17;
pub const EcsExprHas: ecs_expr_node_kind_t = 16;
pub const EcsExprComponent: ecs_expr_node_kind_t = 15;
pub const EcsExprElement: ecs_expr_node_kind_t = 14;
pub const EcsExprSwizzle: ecs_expr_node_kind_t = 13;
pub const EcsExprMember: ecs_expr_node_kind_t = 12;
pub const EcsExprTemplate: ecs_expr_node_kind_t = 11;
pub const EcsExprMethod: ecs_expr_node_kind_t = 10;
pub const EcsExprFunction: ecs_expr_node_kind_t = 9;
pub const EcsExprGlobalVariable: ecs_expr_node_kind_t = 8;
pub const EcsExprVariable: ecs_expr_node_kind_t = 7;
pub const EcsExprIdentifier: ecs_expr_node_kind_t = 6;
pub const EcsExprBinary: ecs_expr_node_kind_t = 5;
pub const EcsExprUnary: ecs_expr_node_kind_t = 4;
pub const EcsExprEmptyInitializer: ecs_expr_node_kind_t = 3;
pub const EcsExprInitializer: ecs_expr_node_kind_t = 2;
pub const EcsExprInterpolatedString: ecs_expr_node_kind_t = 1;
pub const EcsExprValue: ecs_expr_node_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_t {
    pub world: *mut ecs_world_t,
    pub name: *const ::core::ffi::c_char,
    pub code: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScript {
    pub filename: *mut ::core::ffi::c_char,
    pub code: *mut ::core::ffi::c_char,
    pub error: *mut ::core::ffi::c_char,
    pub script: *mut ecs_script_t,
    pub template_: *mut ecs_script_template_t,
    pub observers: ecs_vec_t,
    pub dyn_observers: ecs_vec_t,
    pub skip_unknown: bool,
    pub ir: bool,
    pub saved_code: *mut ::core::ffi::c_char,
    pub undo: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_source_t {
    pub offset: int32_t,
    pub length: int32_t,
    pub line: int32_t,
    pub column: int32_t,
    pub has_scope: bool,
    pub template_: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_entity_t {
    pub node: ecs_script_node_t,
    pub parent: *mut ecs_script_entity_t,
    pub kind: *const ::core::ffi::c_char,
    pub name: *const ::core::ffi::c_char,
    pub kind_w_expr: bool,
    pub non_fragmenting_parent: bool,
    pub tree_annot: bool,
    pub type_index: int32_t,
    pub base_count: int32_t,
    pub scope: *mut ecs_script_scope_t,
    pub name_expr: *mut ecs_expr_node_t,
    pub eval: ecs_entity_t,
    pub eval_kind: ecs_entity_t,
    pub kind_symbol: int32_t,
    pub kind_sp: int32_t,
    pub symbol: int32_t,
    pub is_type: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_edit_walk_t {
    pub action: Option<
        unsafe extern "C" fn(
            *mut ecs_script_entity_t,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_symbol_slot_t {
    pub entity: ecs_entity_t,
    pub scope_slot: int32_t,
}
pub type flecs_script_scope_action_t = Option<
    unsafe extern "C" fn(
        *mut ecs_script_scope_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_edit_symbol_t {
    pub symbol: int32_t,
    pub node: *mut ecs_script_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptTemplateRoot {
    pub state: ecs_script_state_t,
    pub observers: ecs_vec_t,
    pub tasks: ecs_vec_t,
    pub async_blocks: ecs_vec_t,
    pub changed: uint64_t,
    pub generation: int32_t,
    pub evaluating: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_edits_t {
    pub script: *mut ecs_script_t,
    pub edits: ecs_vec_t,
    pub index: ecs_hashmap_t,
    pub scopes: ecs_vec_t,
    pub id_strs: ecs_map_t,
    pub scopes_init: bool,
    pub seq: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_edit_key_t {
    pub entity: ecs_entity_t,
    pub component: ecs_id_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_edit_t {
    pub entity: ecs_entity_t,
    pub component: ecs_id_t,
    pub kind: flecs_script_edit_kind_t,
    pub offset: int32_t,
    pub length: int32_t,
    pub seq: int32_t,
    pub open_len: int32_t,
    pub close_len: int32_t,
    pub text: *mut ::core::ffi::c_char,
}
pub type flecs_script_edit_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptEditDelete: flecs_script_edit_kind_t = 2;
pub const FlecsScriptEditRemove: flecs_script_edit_kind_t = 1;
pub const FlecsScriptEditValue: flecs_script_edit_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_id_t {
    pub first: *const ::core::ffi::c_char,
    pub second: *const ::core::ffi::c_char,
    pub flag: ecs_id_t,
    pub eval: ecs_id_t,
    pub first_eval: ecs_entity_t,
    pub second_eval: ecs_entity_t,
    pub first_sp: int32_t,
    pub second_sp: int32_t,
    pub first_symbol: int32_t,
    pub second_symbol: int32_t,
    pub interface: ecs_entity_t,
    pub first_expr: *mut ecs_expr_node_t,
    pub second_expr: *mut ecs_expr_node_t,
    pub index_expr: *mut ecs_expr_node_t,
    pub index_sp: int32_t,
    pub dynamic: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_tag_t {
    pub node: ecs_script_node_t,
    pub id: ecs_script_id_t,
    pub component_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_component_t {
    pub node: ecs_script_node_t,
    pub id: ecs_script_id_t,
    pub expr: *mut ecs_expr_node_t,
    pub value_pos: *const ::core::ffi::c_char,
    pub value_end: *const ::core::ffi::c_char,
    pub component_slot: int32_t,
    pub is_collection: bool,
    pub is_partial: bool,
}
pub type flecs_script_value_style_t = ::core::ffi::c_uint;
pub const FlecsScriptValueEmpty: flecs_script_value_style_t = 3;
pub const FlecsScriptValuePositional: flecs_script_value_style_t = 2;
pub const FlecsScriptValueNamed: flecs_script_value_style_t = 1;
pub const FlecsScriptValueOther: flecs_script_value_style_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_using_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub eval: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_module_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub eval: ecs_entity_t,
    pub symbol: int32_t,
}
pub const _ISspace: C2RustUnnamed_6 = 8192;
pub const _ISdigit: C2RustUnnamed_6 = 2048;
pub const _ISalpha: C2RustUnnamed_6 = 1024;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_eval_desc_t {
    pub name: *const ::core::ffi::c_char,
    pub expr: *const ::core::ffi::c_char,
    pub vars: *const ecs_script_vars_t,
    pub type_0: ecs_entity_t,
    pub lookup_action: Option<
        unsafe extern "C" fn(
            *const ecs_world_t,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_void,
        ) -> ecs_entity_t,
    >,
    pub lookup_ctx: *mut ::core::ffi::c_void,
    pub disable_folding: bool,
    pub disable_dynamic_variable_binding: bool,
    pub allow_unresolved_identifiers: bool,
    pub partial: bool,
    pub runtime: *mut ecs_script_runtime_t,
    pub script_visitor: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_binary_t {
    pub node: ecs_expr_node_t,
    pub left: *mut ecs_expr_node_t,
    pub right: *mut ecs_expr_node_t,
    pub operator: ecs_token_kind_t,
    pub vector_type: ecs_entity_t,
    pub vector_count: int32_t,
}
pub type ecs_token_kind_t = ::core::ffi::c_uint;
pub const EcsTokLast: ecs_token_kind_t = 166;
pub const EcsTokKeywordScript: ecs_token_kind_t = 165;
pub const EcsTokKeywordWhile: ecs_token_kind_t = 164;
pub const EcsTokKeywordAsync: ecs_token_kind_t = 163;
pub const EcsTokKeywordContinue: ecs_token_kind_t = 162;
pub const EcsTokKeywordCatch: ecs_token_kind_t = 161;
pub const EcsTokKeywordTry: ecs_token_kind_t = 160;
pub const EcsTokKeywordAwait: ecs_token_kind_t = 159;
pub const EcsTokKeywordFn: ecs_token_kind_t = 158;
pub const EcsTokKeywordInclude: ecs_token_kind_t = 157;
pub const EcsTokKeywordModule: ecs_token_kind_t = 156;
pub const EcsTokKeywordTemplate: ecs_token_kind_t = 155;
pub const EcsTokKeywordIn: ecs_token_kind_t = 154;
pub const EcsTokKeywordFor: ecs_token_kind_t = 153;
pub const EcsTokKeywordElse: ecs_token_kind_t = 152;
pub const EcsTokKeywordIf: ecs_token_kind_t = 151;
pub const EcsTokKeywordExport: ecs_token_kind_t = 150;
pub const EcsTokKeywordNew: ecs_token_kind_t = 149;
pub const EcsTokKeywordMatch: ecs_token_kind_t = 148;
pub const EcsTokKeywordConst: ecs_token_kind_t = 147;
pub const EcsTokKeywordMut: ecs_token_kind_t = 146;
pub const EcsTokKeywordProp: ecs_token_kind_t = 145;
pub const EcsTokKeywordUsing: ecs_token_kind_t = 144;
pub const EcsTokKeywordWith: ecs_token_kind_t = 143;
pub const EcsTokNumber: ecs_token_kind_t = 142;
pub const EcsTokString: ecs_token_kind_t = 141;
pub const EcsTokIdentifier: ecs_token_kind_t = 140;
pub const EcsTokArrow: ecs_token_kind_t = 139;
pub const EcsTokHasBracketOpen: ecs_token_kind_t = 138;
pub const EcsTokShiftRight: ecs_token_kind_t = 137;
pub const EcsTokShiftLeft: ecs_token_kind_t = 136;
pub const EcsTokRange: ecs_token_kind_t = 135;
pub const EcsTokMatch: ecs_token_kind_t = 134;
pub const EcsTokOr: ecs_token_kind_t = 133;
pub const EcsTokAnd: ecs_token_kind_t = 132;
pub const EcsTokLtEq: ecs_token_kind_t = 131;
pub const EcsTokGtEq: ecs_token_kind_t = 130;
pub const EcsTokNeq: ecs_token_kind_t = 129;
pub const EcsTokEq: ecs_token_kind_t = 128;
pub const EcsTokLt: ecs_token_kind_t = 60;
pub const EcsTokGt: ecs_token_kind_t = 62;
pub const EcsTokChar: ecs_token_kind_t = 39;
pub const EcsTokNewline: ecs_token_kind_t = 10;
pub const EcsTokAnnotation: ecs_token_kind_t = 64;
pub const EcsTokOptional: ecs_token_kind_t = 63;
pub const EcsTokNot: ecs_token_kind_t = 33;
pub const EcsTokBitwiseAnd: ecs_token_kind_t = 38;
pub const EcsTokBitwiseOr: ecs_token_kind_t = 124;
pub const EcsTokMod: ecs_token_kind_t = 37;
pub const EcsTokDiv: ecs_token_kind_t = 47;
pub const EcsTokMul: ecs_token_kind_t = 42;
pub const EcsTokSub: ecs_token_kind_t = 45;
pub const EcsTokAdd: ecs_token_kind_t = 43;
pub const EcsTokAssign: ecs_token_kind_t = 61;
pub const EcsTokColon: ecs_token_kind_t = 58;
pub const EcsTokSemiColon: ecs_token_kind_t = 59;
pub const EcsTokComma: ecs_token_kind_t = 44;
pub const EcsTokMember: ecs_token_kind_t = 46;
pub const EcsTokBracketClose: ecs_token_kind_t = 93;
pub const EcsTokBracketOpen: ecs_token_kind_t = 91;
pub const EcsTokParenClose: ecs_token_kind_t = 41;
pub const EcsTokParenOpen: ecs_token_kind_t = 40;
pub const EcsTokScopeClose: ecs_token_kind_t = 125;
pub const EcsTokScopeOpen: ecs_token_kind_t = 123;
pub const EcsTokUnknown: ecs_token_kind_t = 1;
pub const EcsTokEnd: ecs_token_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_unary_t {
    pub node: ecs_expr_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub operator: ecs_token_kind_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_cast_t {
    pub node: ecs_expr_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub cast: flecs_expr_cast_t,
}
pub type flecs_expr_cast_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_identifier_t {
    pub node: ecs_expr_node_t,
    pub value: *const ::core::ffi::c_char,
    pub expr: *mut ecs_expr_node_t,
    pub symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_initializer_element_t {
    pub member: *const ::core::ffi::c_char,
    pub key: *mut ecs_expr_node_t,
    pub value: *mut ecs_expr_node_t,
    pub offset: uintptr_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_initializer_t {
    pub node: ecs_expr_node_t,
    pub elements: ecs_vec_t,
    pub type_info: *const ecs_type_info_t,
    pub is_collection: bool,
    pub is_dynamic: bool,
    pub is_partial: bool,
}
pub type C2RustUnnamed_6 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_6 = 8;
pub const _ISpunct: C2RustUnnamed_6 = 4;
pub const _IScntrl: C2RustUnnamed_6 = 2;
pub const _ISblank: C2RustUnnamed_6 = 1;
pub const _ISgraph: C2RustUnnamed_6 = 32768;
pub const _ISprint: C2RustUnnamed_6 = 16384;
pub const _ISxdigit: C2RustUnnamed_6 = 4096;
pub const _ISlower: C2RustUnnamed_6 = 512;
pub const _ISupper: C2RustUnnamed_6 = 256;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
unsafe extern "C" fn flecs_script_edit_key_hash(
    mut ptr: *const ::core::ffi::c_void,
) -> uint64_t {
    return flecs_hash(
        ptr,
        ::core::mem::size_of::<flecs_script_edit_key_t>() as ecs_size_t,
    );
}
unsafe extern "C" fn flecs_script_edit_key_compare(
    mut first: *const ::core::ffi::c_void,
    mut second: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return memcmp(
        first,
        second,
        ::core::mem::size_of::<flecs_script_edit_key_t>() as ecs_size_t as size_t,
    );
}
unsafe extern "C" fn flecs_script_edit_is_ident(mut c: ::core::ffi::c_char) -> bool {
    return *(*__ctype_b_loc())
        .offset(c as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
        || *(*__ctype_b_loc())
            .offset(c as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0 || c as ::core::ffi::c_int == '_' as i32
        || c as ::core::ffi::c_int == '.' as i32;
}
unsafe extern "C" fn flecs_script_edit_skip_ws(
    mut pos: *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    while pos < end {
        if *(*__ctype_b_loc())
            .offset(
                *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
        {
            pos = pos.offset(1);
        } else if *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32 && pos.offset(1 as ::core::ffi::c_int as isize) < end
            && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32
        {
            while pos < end
                && *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != '\n' as i32
            {
                pos = pos.offset(1);
            }
        } else {
            if !(*pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32 && pos.offset(1 as ::core::ffi::c_int as isize) < end
                && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '*' as i32)
            {
                break;
            }
            pos = pos.offset(2 as ::core::ffi::c_int as isize);
            while pos < end
                && !(*pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '*' as i32 && pos.offset(1 as ::core::ffi::c_int as isize) < end
                    && *pos.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '/' as i32)
            {
                pos = pos.offset(1);
            }
            if pos < end {
                pos = pos.offset(2 as ::core::ffi::c_int as isize);
            }
        }
    }
    return pos;
}
unsafe extern "C" fn flecs_script_edit_walk(
    mut scope: *mut ecs_script_scope_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut walk: *mut flecs_script_edit_walk_t = ctx as *mut flecs_script_edit_walk_t;
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(&raw mut (*scope).stmts)
        as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0 as int32_t;
    while i < ecs_vec_count(&raw mut (*scope).stmts) {
        let mut node: *mut ecs_script_node_t = *stmts.offset(i as isize);
        if !((*node).kind as ::core::ffi::c_uint
            == EcsAstTemplate as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).kind as ::core::ffi::c_uint
                == EcsAstFor as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).kind as ::core::ffi::c_uint
                == EcsAstFunction as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).kind as ::core::ffi::c_uint
                == EcsAstAsync as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            if (*node).kind as ::core::ffi::c_uint
                == EcsAstEntity as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut result: ::core::ffi::c_int = (*walk)
                    .action
                    .expect(
                        "non-null function pointer",
                    )(node as *mut ecs_script_entity_t, (*walk).ctx);
                if result != 0 {
                    return result;
                }
            }
            let mut result_0: ::core::ffi::c_int = flecs_script_visit_scopes(
                node,
                Some(
                    flecs_script_edit_walk
                        as unsafe extern "C" fn(
                            *mut ecs_script_scope_t,
                            *mut ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
                ctx,
            );
            if result_0 != 0 {
                return result_0;
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_edit_index_entity(
    mut entity: *mut ecs_script_entity_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut impl_0: *mut ecs_script_impl_t = ctx as *mut ecs_script_impl_t;
    if (*entity).symbol >= 0 as int32_t
        && (*entity).symbol < ecs_vec_count(&raw mut (*impl_0).state.symbol_slots)
    {
        let mut slot: *mut ecs_script_symbol_slot_t = ecs_vec_get(
            &raw mut (*impl_0).state.symbol_slots,
            ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
            (*entity).symbol,
        ) as *mut ecs_script_symbol_slot_t;
        if (*slot).entity != 0
            && ecs_map_get(
                    &raw mut (*impl_0).entity_index,
                    (*slot).entity as ecs_map_key_t,
                )
                .is_null()
        {
            ecs_map_insert(
                &raw mut (*impl_0).entity_index,
                (*slot).entity as ecs_map_key_t,
                entity as uintptr_t as ecs_map_val_t,
            );
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_edit_is_template_entity(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> bool {
    if world.is_null() || !ecs_is_alive(world, entity) {
        return false_0 != 0;
    }
    return ecs_get_target(world, entity, EcsScriptTemplate, 0 as int32_t)
        != 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_script_edit_find(
    mut impl_0: *mut ecs_script_impl_t,
    mut entity: ecs_entity_t,
) -> *mut ecs_script_entity_t {
    if entity == 0 {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    if flecs_script_edit_is_template_entity((*impl_0).pub_0.world, entity) {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    if !(*impl_0).entity_index_valid
        || (*impl_0).entity_index_visit != (*impl_0).state.visit
    {
        ecs_map_fini(&raw mut (*impl_0).entity_index);
        ecs_map_init(
            &raw mut (*impl_0).entity_index,
            ::core::ptr::null_mut::<ecs_allocator_t>(),
        );
        let mut walk: flecs_script_edit_walk_t = flecs_script_edit_walk_t {
            action: Some(
                flecs_script_edit_index_entity
                    as unsafe extern "C" fn(
                        *mut ecs_script_entity_t,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            ctx: impl_0 as *mut ::core::ffi::c_void,
        };
        flecs_script_edit_walk(
            (*impl_0).root,
            &raw mut walk as *mut ::core::ffi::c_void,
        );
        (*impl_0).entity_index_valid = true_0 != 0;
        (*impl_0).entity_index_visit = (*impl_0).state.visit;
    }
    return ecs_map_get_deref_(&raw mut (*impl_0).entity_index, entity as ecs_map_key_t)
        as *mut ecs_script_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_edit_cache_fini(
    mut impl_0: *mut ecs_script_impl_t,
) {
    if (*impl_0).entity_index_valid {
        ecs_map_fini(&raw mut (*impl_0).entity_index);
        (*impl_0).entity_index_valid = false_0 != 0;
    }
    if !(*impl_0).line_index_code.is_null() {
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).line_index,
            ::core::mem::size_of::<int32_t>() as ecs_size_t,
        );
        (*impl_0).line_index_code = ::core::ptr::null::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn flecs_script_edit_line_index(mut impl_0: *mut ecs_script_impl_t) {
    let mut code: *const ::core::ffi::c_char = (*impl_0).pub_0.code;
    if (*impl_0).line_index_code == code {
        return;
    }
    if !(*impl_0).line_index_code.is_null() {
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).line_index,
            ::core::mem::size_of::<int32_t>() as ecs_size_t,
        );
    }
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*impl_0).line_index,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<int32_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*impl_0).line_index,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    ) as *mut int32_t)
        .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int as int32_t;
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    ptr = code;
    while *ptr.offset(0 as ::core::ffi::c_int as isize) != 0 {
        if *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\n' as i32
        {
            *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*impl_0).line_index,
                ::core::mem::size_of::<int32_t>() as ecs_size_t,
            ) as *mut int32_t)
                .offset(0 as ::core::ffi::c_int as isize) = flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                (ptr.offset(1 as ::core::ffi::c_int as isize).offset_from(code)
                    as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
                ptr.offset(1 as ::core::ffi::c_int as isize).offset_from(code)
                    as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value ((ptr + 1) - code) to type int32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int32_t;
        }
        ptr = ptr.offset(1);
    }
    (*impl_0).line_index_code = code;
    (*impl_0).line_index_len = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (ptr.offset_from(code) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        ptr.offset_from(code) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (ptr - code) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
}
unsafe extern "C" fn flecs_script_edit_line_col(
    mut impl_0: *mut ecs_script_impl_t,
    mut pos: *const ::core::ffi::c_char,
    mut line: *mut int32_t,
    mut column: *mut int32_t,
) {
    let mut code: *const ::core::ffi::c_char = (*impl_0).pub_0.code;
    *line.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int as int32_t;
    *column.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int
        as int32_t;
    if code.is_null() || pos.is_null() || pos < code {
        return;
    }
    flecs_script_edit_line_index(impl_0);
    let mut offset: int32_t = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (pos.offset_from(code) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        pos.offset_from(code) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (pos - code) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
    if offset > (*impl_0).line_index_len {
        return;
    }
    let mut starts: *mut int32_t = ecs_vec_first(&raw mut (*impl_0).line_index)
        as *mut int32_t;
    let mut low: int32_t = 0 as int32_t;
    let mut high: int32_t = ecs_vec_count(&raw mut (*impl_0).line_index) - 1 as int32_t;
    while low < high {
        let mut mid: int32_t = low + (high - low + 1 as int32_t) / 2 as int32_t;
        if *starts.offset(mid as isize) <= offset {
            low = mid;
        } else {
            high = mid - 1 as int32_t;
        }
    }
    *line.offset(0 as ::core::ffi::c_int as isize) = low + 1 as int32_t;
    *column.offset(0 as ::core::ffi::c_int as isize) = offset
        - *starts.offset(low as isize) + 1 as int32_t;
}
unsafe extern "C" fn flecs_script_edit_find_symbol(
    mut node: *mut ecs_script_entity_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut symbol: *mut flecs_script_edit_symbol_t = ctx
        as *mut flecs_script_edit_symbol_t;
    if (*node).symbol != (*symbol).symbol {
        return 0 as ::core::ffi::c_int;
    }
    (*symbol).node = node;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_edit_find_in_instance(
    mut impl_0: *mut ecs_script_impl_t,
    mut entity: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut template_entity: ecs_entity_t,
) -> *mut ecs_script_entity_t {
    let mut world: *mut ecs_world_t = (*impl_0).pub_0.world;
    let mut sc: *const EcsScript = ecs_get_id(
        world,
        template_entity,
        FLECS_IDEcsScriptID_ as ecs_id_t,
    ) as *const EcsScript;
    if sc.is_null() || (*sc).script.is_null() || (*sc).template_.is_null() {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    if (*sc).script != &raw mut (*impl_0).pub_0 {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    let mut root: *const EcsScriptTemplateRoot = ecs_get_id(
        world,
        instance,
        ECS_PAIR
            | (FLECS_IDEcsScriptTemplateRootID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(template_entity as uint32_t as ecs_id_t),
    ) as *const EcsScriptTemplateRoot;
    if root.is_null() {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    let mut template: *mut ecs_script_template_t = (*sc).template_;
    let mut slots: *const ecs_script_symbol_slot_t = ecs_vec_first(
        &raw const (*root).state.symbol_slots,
    ) as *const ecs_script_symbol_slot_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*root).state.symbol_slots);
    let mut slot: int32_t = -(1 as int32_t);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*slots.offset(i as isize)).entity == entity {
            slot = i;
            break;
        } else {
            i += 1;
        }
    }
    if slot == -(1 as int32_t) {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    let mut symbol: int32_t = (*template).symbol_offset + slot;
    if symbol == (*template).root_symbol {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    if (*template).node.is_null() || (*(*template).node).scope.is_null() {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    let mut find: flecs_script_edit_symbol_t = flecs_script_edit_symbol_t {
        symbol: symbol,
        node: ::core::ptr::null_mut::<ecs_script_entity_t>(),
    };
    let mut walk: flecs_script_edit_walk_t = flecs_script_edit_walk_t {
        action: Some(
            flecs_script_edit_find_symbol
                as unsafe extern "C" fn(
                    *mut ecs_script_entity_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        ctx: &raw mut find as *mut ::core::ffi::c_void,
    };
    flecs_script_edit_walk(
        (*(*template).node).scope,
        &raw mut walk as *mut ::core::ffi::c_void,
    );
    let mut node: *mut ecs_script_entity_t = find.node;
    if node.is_null() || !(*node).name_expr.is_null() || (*node).node.pos.is_null()
        || (*node).node.end.is_null()
    {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    return node;
}
unsafe extern "C" fn flecs_script_edit_find_in_template(
    mut impl_0: *mut ecs_script_impl_t,
    mut entity: ecs_entity_t,
    mut template_out: *mut ecs_entity_t,
) -> *mut ecs_script_entity_t {
    let mut world: *mut ecs_world_t = (*impl_0).pub_0.world;
    if world.is_null() || entity == 0 || !ecs_is_alive(world, entity) {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    let mut instance: ecs_entity_t = ecs_get_target(
        world,
        entity,
        EcsChildOf,
        0 as int32_t,
    );
    while instance != 0 {
        let mut i: int32_t = 0 as int32_t;
        let mut template_entity: ecs_entity_t = 0;
        loop {
            let fresh0 = i;
            i = i + 1;
            template_entity = ecs_get_target(
                world,
                instance,
                FLECS_IDEcsScriptTemplateRootID_,
                fresh0,
            );
            if !(template_entity != 0) {
                break;
            }
            let mut node: *mut ecs_script_entity_t = flecs_script_edit_find_in_instance(
                impl_0,
                entity,
                instance,
                template_entity,
            );
            if !node.is_null() {
                if !template_out.is_null() {
                    *template_out.offset(0 as ::core::ffi::c_int as isize) = template_entity;
                }
                return node;
            }
        }
        instance = ecs_get_target(world, instance, EcsChildOf, 0 as int32_t);
    }
    return ::core::ptr::null_mut::<ecs_script_entity_t>();
}
unsafe extern "C" fn flecs_script_edit_find_w_template(
    mut impl_0: *mut ecs_script_impl_t,
    mut entity: ecs_entity_t,
    mut template_out: *mut ecs_entity_t,
) -> *mut ecs_script_entity_t {
    if !template_out.is_null() {
        *template_out.offset(0 as ::core::ffi::c_int as isize) = 0 as ecs_entity_t;
    }
    let mut node: *mut ecs_script_entity_t = flecs_script_edit_find(impl_0, entity);
    if node.is_null() {
        node = flecs_script_edit_find_in_template(impl_0, entity, template_out);
    }
    if node.is_null() || (*node).node.pos.is_null() || (*node).node.end.is_null() {
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    return node;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_entity_source(
    mut script: *const ecs_script_t,
    mut entity: ecs_entity_t,
    mut source: *mut ecs_script_source_t,
) -> bool {
    if script.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"script != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            412 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !script.is_null() {} else {
            __assert_fail(
                b"script != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                412 as ::core::ffi::c_uint,
                b"_Bool ecs_script_entity_source(const ecs_script_t *, ecs_entity_t, ecs_script_source_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_script_impl_t = script as uintptr_t as *mut ecs_script_t
        as *mut ecs_script_impl_t;
    let mut template_entity: ecs_entity_t = 0 as ecs_entity_t;
    let mut node: *mut ecs_script_entity_t = flecs_script_edit_find_w_template(
        impl_0,
        entity,
        &raw mut template_entity,
    );
    if node.is_null() {
        return false_0 != 0;
    }
    if !source.is_null() {
        (*source).offset = flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            ((*node).node.pos.offset_from((*script).code) as ::core::ffi::c_long)
                < 0 as ::core::ffi::c_long,
            (*node).node.pos.offset_from((*script).code) as ::core::ffi::c_long
                as uint64_t,
            b"illegal conversion from value (node->node.pos - script->code) to type int32_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int32_t;
        (*source).length = flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            ((*node).node.end.offset_from((*node).node.pos) as ::core::ffi::c_long)
                < 0 as ::core::ffi::c_long,
            (*node).node.end.offset_from((*node).node.pos) as ::core::ffi::c_long
                as uint64_t,
            b"illegal conversion from value (node->node.end - node->node.pos) to type int32_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int32_t;
        (*source).has_scope = !(*node).scope.is_null()
            && !(*(*node).scope).open.is_null();
        (*source).template_ = template_entity;
        flecs_script_edit_line_col(
            impl_0,
            (*node).node.pos,
            &raw mut (*source).line,
            &raw mut (*source).column,
        );
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_edit_template_owner(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut src: ecs_entity_t,
    mut rel: ecs_entity_t,
    mut has_template: *mut bool,
) -> ecs_entity_t {
    let mut template_entity: ecs_entity_t = 0;
    let mut i: int32_t = 0 as int32_t;
    loop {
        let fresh1 = i;
        i = i + 1;
        template_entity = ecs_get_target(world, src, rel, fresh1);
        if !(template_entity != 0) {
            break;
        }
        *has_template = true_0 != 0;
        let mut sc: *const EcsScript = ecs_get_id(
            world,
            template_entity,
            FLECS_IDEcsScriptID_ as ecs_id_t,
        ) as *const EcsScript;
        if sc.is_null() || (*sc).script.is_null() {
            continue;
        }
        let mut owner: ecs_entity_t = (*((*sc).script as *mut ecs_script_impl_t)).entity;
        if owner != 0
            && ecs_script_entity_source(
                (*sc).script,
                entity,
                ::core::ptr::null_mut::<ecs_script_source_t>(),
            ) as ::core::ffi::c_int != 0
        {
            return owner;
        }
    }
    return 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_entity_owner(
    mut stage: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> ecs_entity_t {
    if stage.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"stage != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            467 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !stage.is_null() {} else {
            __assert_fail(
                b"stage != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                467 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_entity_owner(const ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut world: *const ecs_world_t = ecs_get_world(
        stage as *const ::core::ffi::c_void,
    );
    if entity == 0 || !ecs_is_alive(world, entity) {
        return 0 as ecs_entity_t;
    }
    let mut in_template_body: bool = false_0 != 0;
    let mut owner: ecs_entity_t = flecs_script_edit_template_owner(
        world,
        entity,
        entity,
        EcsScriptTemplate,
        &raw mut in_template_body,
    );
    if owner != 0 || in_template_body as ::core::ffi::c_int != 0 {
        return owner;
    }
    let mut script_entity: ecs_entity_t = ecs_get_target(
        world,
        entity,
        FLECS_IDEcsScriptID_,
        0 as int32_t,
    );
    if script_entity != 0 {
        let mut sc: *const EcsScript = ecs_get_id(
            world,
            script_entity,
            FLECS_IDEcsScriptID_ as ecs_id_t,
        ) as *const EcsScript;
        if !sc.is_null() && !(*sc).script.is_null() && (*sc).template_.is_null()
            && ecs_script_entity_source(
                (*sc).script,
                entity,
                ::core::ptr::null_mut::<ecs_script_source_t>(),
            ) as ::core::ffi::c_int != 0
        {
            return script_entity;
        }
    }
    let mut instance: ecs_entity_t = entity;
    loop {
        instance = ecs_get_target(world, instance, EcsChildOf, 0 as int32_t);
        if !(instance != 0) {
            break;
        }
        owner = flecs_script_edit_template_owner(
            world,
            entity,
            instance,
            FLECS_IDEcsScriptTemplateRootID_,
            &raw mut in_template_body,
        );
        if owner != 0 {
            return owner;
        }
    }
    return 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_script_edit_using_scopes(
    mut impl_0: *mut ecs_script_impl_t,
    mut scopes: *mut ecs_vec_t,
) {
    let mut world: *mut ecs_world_t = (*impl_0).pub_0.world;
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
        &raw mut (*(*impl_0).root).stmts,
    ) as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*impl_0).root).stmts);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (**stmts.offset(i as isize)).kind as ::core::ffi::c_uint
            == EcsAstModule as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut m: *mut ecs_script_module_t = *stmts.offset(i as isize)
                as *mut ecs_script_module_t;
            if (*m).eval != 0 {
                *(ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    scopes,
                    ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                ) as *mut ecs_entity_t)
                    .offset(0 as ::core::ffi::c_int as isize) = (*m).eval;
            }
        } else if (**stmts.offset(i as isize)).kind as ::core::ffi::c_uint
            == EcsAstUsing as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut u: *mut ecs_script_using_t = *stmts.offset(i as isize)
                as *mut ecs_script_using_t;
            if !((*u).eval == 0) {
                let mut len: int32_t = strlen((*u).name) as int32_t;
                let mut wildcard: bool = len > 2 as int32_t
                    && strcmp(
                        (*u).name.offset((len - 2 as int32_t) as isize)
                            as *const ::core::ffi::c_char,
                        b".*\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0;
                *(ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    scopes,
                    ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                ) as *mut ecs_entity_t)
                    .offset(0 as ::core::ffi::c_int as isize) = (*u).eval;
                if wildcard {
                    let mut it: ecs_iter_t = ecs_children(world, (*u).eval);
                    while ecs_children_next(&raw mut it) {
                        let mut e: int32_t = 0;
                        e = 0 as ::core::ffi::c_int as int32_t;
                        while e < it.count {
                            *(ecs_vec_append(
                                ::core::ptr::null_mut::<ecs_allocator_t>(),
                                scopes,
                                ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                            ) as *mut ecs_entity_t)
                                .offset(0 as ::core::ffi::c_int as isize) = *it
                                .entities
                                .offset(e as isize);
                            e += 1;
                        }
                    }
                }
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_edit_lookup(
    mut world: *mut ecs_world_t,
    mut scopes: *const ecs_vec_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    let mut result: ecs_entity_t = ecs_lookup_path_w_sep(
        world,
        0 as ecs_entity_t,
        name,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        false_0 != 0,
    );
    if result != 0 {
        return result;
    }
    let mut elems: *mut ecs_entity_t = ecs_vec_first(scopes) as *mut ecs_entity_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(scopes);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        result = ecs_lookup_path_w_sep(
            world,
            *elems.offset(i as isize),
            name,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            false_0 != 0,
        );
        if result != 0 {
            return result;
        }
        i += 1;
    }
    return 0 as ecs_entity_t;
}
unsafe extern "C" fn flecs_script_edit_entity_name(
    mut impl_0: *mut ecs_script_impl_t,
    mut scopes: *const ecs_vec_t,
    mut entity: ecs_entity_t,
) -> *mut ::core::ffi::c_char {
    let mut world: *mut ecs_world_t = (*impl_0).pub_0.world;
    let mut best: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
        world,
        0 as ecs_entity_t,
        entity,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if best.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut best_len: ecs_size_t = strlen(best) as ecs_size_t;
    let mut elems: *mut ecs_entity_t = ecs_vec_first(scopes) as *mut ecs_entity_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(scopes);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if !(*elems.offset(i as isize) == 0 || *elems.offset(i as isize) == entity) {
            let mut rel: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                world,
                *elems.offset(i as isize),
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if !rel.is_null() {
                let mut rel_len: ecs_size_t = strlen(rel) as ecs_size_t;
                if rel_len == 0 || rel_len >= best_len
                    || flecs_script_edit_lookup(world, scopes, rel) != entity
                {
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(rel as *mut ::core::ffi::c_void);
                } else {
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(best as *mut ::core::ffi::c_void);
                    best = rel;
                    best_len = rel_len;
                }
            }
        }
        i += 1;
    }
    return best;
}
unsafe extern "C" fn flecs_script_edit_id_str(
    mut impl_0: *mut ecs_script_impl_t,
    mut scopes: *const ecs_vec_t,
    mut id: ecs_id_t,
) -> *mut ::core::ffi::c_char {
    let mut world: *mut ecs_world_t = (*impl_0).pub_0.world;
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        let mut first: *mut ::core::ffi::c_char = flecs_script_edit_entity_name(
            impl_0,
            scopes,
            ecs_get_alive(
                world,
                ((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t,
            ),
        );
        let mut second: *mut ::core::ffi::c_char = flecs_script_edit_entity_name(
            impl_0,
            scopes,
            ecs_get_alive(world, id as uint32_t as ecs_entity_t),
        );
        if first.is_null() || second.is_null() {
            ecs_os_api
                .free_
                .expect("non-null function pointer")(first as *mut ::core::ffi::c_void);
            ecs_os_api
                .free_
                .expect("non-null function pointer")(second as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"(\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendstr(&raw mut buf, first);
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b", \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendstr(&raw mut buf, second);
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b")\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(first as *mut ::core::ffi::c_void);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(second as *mut ::core::ffi::c_void);
        return ecs_strbuf_get(&raw mut buf);
    }
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0 {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return flecs_script_edit_entity_name(impl_0, scopes, id as ecs_entity_t);
}
unsafe extern "C" fn flecs_script_edit_value_style(
    mut pos: *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
) -> flecs_script_value_style_t {
    if pos >= end {
        return FlecsScriptValueOther;
    }
    let mut open: ::core::ffi::c_char = *pos.offset(0 as ::core::ffi::c_int as isize);
    if open as ::core::ffi::c_int != '{' as i32
        && open as ::core::ffi::c_int != '(' as i32
    {
        return FlecsScriptValueOther;
    }
    let mut close: ::core::ffi::c_char = (if open as ::core::ffi::c_int == '{' as i32 {
        '}' as i32
    } else {
        ')' as i32
    }) as ::core::ffi::c_char;
    let mut cur: *const ::core::ffi::c_char = flecs_script_edit_skip_ws(
        pos.offset(1 as ::core::ffi::c_int as isize),
        end,
    );
    if cur >= end
        || *cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == close as ::core::ffi::c_int
    {
        return FlecsScriptValueEmpty;
    }
    if *(*__ctype_b_loc())
        .offset(
            *cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
        & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        == 0
        && *cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '_' as i32
    {
        return FlecsScriptValuePositional;
    }
    while cur < end
        && flecs_script_edit_is_ident(*cur.offset(0 as ::core::ffi::c_int as isize))
            as ::core::ffi::c_int != 0
    {
        cur = cur.offset(1);
    }
    cur = flecs_script_edit_skip_ws(cur, end);
    if cur < end
        && *cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32
        && (cur.offset(1 as ::core::ffi::c_int as isize) >= end
            || *cur.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != ':' as i32)
    {
        return FlecsScriptValueNamed;
    }
    return FlecsScriptValuePositional;
}
unsafe extern "C" fn flecs_script_edit_value_str(
    mut world: *mut ecs_world_t,
    mut component: ecs_id_t,
    mut value: *const ::core::ffi::c_void,
    mut str: *const ::core::ffi::c_char,
    mut style: flecs_script_value_style_t,
    mut parens: bool,
) -> *mut ::core::ffi::c_char {
    if !str.is_null() {
        return ecs_os_strdup_(str);
    }
    let mut type_0: ecs_entity_t = ecs_get_typeid(world, component);
    if type_0 == 0 {
        let mut idstr: *mut ::core::ffi::c_char = ecs_id_str(world, component);
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            699 as int32_t,
            b"cannot serialize value for '%s': not a component\0" as *const u8
                as *const ::core::ffi::c_char,
            idstr,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(idstr as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut positional: bool = style as ::core::ffi::c_uint
        == FlecsScriptValuePositional as ::core::ffi::c_int as ::core::ffi::c_uint
        || style as ::core::ffi::c_uint
            == FlecsScriptValueEmpty as ::core::ffi::c_int as ::core::ffi::c_uint;
    let mut expr: *mut ::core::ffi::c_char = flecs_script_ptr_to_expr_precise(
        world,
        type_0,
        value,
        positional,
    );
    if expr.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if parens {
        let mut len: ecs_size_t = strlen(expr) as ecs_size_t;
        if len >= 2 as ecs_size_t
            && *expr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '{' as i32
            && *expr.offset((len - 1 as ecs_size_t) as isize) as ::core::ffi::c_int
                == '}' as i32
        {
            *expr.offset(0 as ::core::ffi::c_int as isize) = '(' as i32
                as ::core::ffi::c_char;
            *expr.offset((len - 1 as ecs_size_t) as isize) = ')' as i32
                as ::core::ffi::c_char;
        }
    }
    return expr;
}
unsafe extern "C" fn flecs_script_edit_find_stmt(
    mut entity: *mut ecs_script_entity_t,
    mut component: ecs_id_t,
) -> *mut ecs_script_node_t {
    let mut scope: *mut ecs_script_scope_t = (*entity).scope;
    if scope.is_null() {
        return ::core::ptr::null_mut::<ecs_script_node_t>();
    }
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(&raw mut (*scope).stmts)
        as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    let mut result: *mut ecs_script_node_t = ::core::ptr::null_mut::<
        ecs_script_node_t,
    >();
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut node: *mut ecs_script_node_t = *stmts.offset(i as isize);
        if (*node).kind as ::core::ffi::c_uint
            == EcsAstComponent as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*(node as *mut ecs_script_component_t)).id.eval == component {
                result = node;
            }
        } else if (*node).kind as ::core::ffi::c_uint
            == EcsAstTag as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*(node as *mut ecs_script_tag_t)).id.eval == component {
                result = node;
            }
        }
        i += 1;
    }
    return result;
}
unsafe extern "C" fn flecs_script_edit_line_start(
    mut code: *const ::core::ffi::c_char,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    while pos > code
        && *pos.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
            != '\n' as i32
    {
        pos = pos.offset(-1);
    }
    return pos;
}
unsafe extern "C" fn flecs_script_edit_indent_str(
    mut code: *const ::core::ffi::c_char,
    mut pos: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut start: *const ::core::ffi::c_char = flecs_script_edit_line_start(code, pos);
    let mut cur: *const ::core::ffi::c_char = start;
    while cur < pos
        && (*cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ' ' as i32
            || *cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\t' as i32)
    {
        cur = cur.offset(1);
    }
    let mut len: int32_t = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (cur.offset_from(start) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        cur.offset_from(start) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (cur - start) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
    let mut result: *mut ::core::ffi::c_char = ecs_os_api
        .malloc_
        .expect(
            "non-null function pointer",
        )(
        ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t
            * (len as ecs_size_t + 1 as ecs_size_t),
    ) as *mut ::core::ffi::c_char;
    memcpy(
        result as *mut ::core::ffi::c_void,
        start as *const ::core::ffi::c_void,
        len as size_t,
    );
    *result.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
    return result;
}
unsafe extern "C" fn flecs_script_edit_child_indent(
    mut indent: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    ecs_strbuf_appendstr(&raw mut buf, indent);
    if !strchr(indent, 0x9 as ::core::ffi::c_int).is_null() {
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"\t\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else {
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"    \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    return ecs_strbuf_get(&raw mut buf);
}
unsafe extern "C" fn flecs_script_edit_line_span(
    mut code: *const ::core::ffi::c_char,
    mut start: *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
    mut offset_out: *mut int32_t,
    mut length_out: *mut int32_t,
) {
    let mut begin: *const ::core::ffi::c_char = flecs_script_edit_line_start(
        code,
        start,
    );
    let mut cur: *const ::core::ffi::c_char = begin;
    while cur < start
        && (*cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ' ' as i32
            || *cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\t' as i32)
    {
        cur = cur.offset(1);
    }
    if cur != start {
        begin = start;
    }
    let mut finish: *const ::core::ffi::c_char = end;
    while *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == ' ' as i32
        || *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\t' as i32
        || *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\r' as i32
    {
        finish = finish.offset(1);
    }
    if *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == ';' as i32
    {
        finish = finish.offset(1);
        while *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ' ' as i32
            || *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\t' as i32
            || *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\r' as i32
        {
            finish = finish.offset(1);
        }
    }
    if *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32
        && *finish.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        while *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
            && *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '\n' as i32
        {
            finish = finish.offset(1);
        }
    }
    if *finish.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '\n' as i32
    {
        finish = finish.offset(1);
    } else if *finish.offset(0 as ::core::ffi::c_int as isize) != 0 {
        finish = end;
    }
    *offset_out = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (begin.offset_from(code) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        begin.offset_from(code) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (begin - code) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
    *length_out = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (finish.offset_from(begin) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        finish.offset_from(begin) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (finish - begin) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
}
unsafe extern "C" fn flecs_script_edit_collapse_blank(
    mut code: *const ::core::ffi::c_char,
    mut offset_out: *mut int32_t,
    mut length_out: *mut int32_t,
) {
    let mut begin: *const ::core::ffi::c_char = code.offset(*offset_out as isize)
        as *const ::core::ffi::c_char;
    let mut finish: *const ::core::ffi::c_char = begin.offset(*length_out as isize);
    let mut blank_before: bool = false_0 != 0;
    let mut cur: *const ::core::ffi::c_char = begin;
    let mut newlines: int32_t = 0 as int32_t;
    while cur > code {
        let mut c: ::core::ffi::c_char = *cur
            .offset(-(1 as ::core::ffi::c_int) as isize);
        if c as ::core::ffi::c_int == '\n' as i32 {
            newlines += 1;
            if newlines >= 2 as int32_t {
                break;
            }
        } else if c as ::core::ffi::c_int != ' ' as i32
            && c as ::core::ffi::c_int != '\t' as i32
            && c as ::core::ffi::c_int != '\r' as i32
        {
            break;
        }
        cur = cur.offset(-1);
    }
    if cur == code || newlines >= 2 as int32_t
        || *cur.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
            == '{' as i32
    {
        blank_before = true_0 != 0;
    }
    if !blank_before {
        return;
    }
    let mut blank_after: bool = false_0 != 0;
    let mut newlines_after: int32_t = 0 as int32_t;
    let mut cur_0: *const ::core::ffi::c_char = finish;
    while *cur_0.offset(0 as ::core::ffi::c_int as isize) != 0 {
        let mut c_0: ::core::ffi::c_char = *cur_0
            .offset(0 as ::core::ffi::c_int as isize);
        if c_0 as ::core::ffi::c_int == '\n' as i32 {
            newlines_after += 1;
        } else if c_0 as ::core::ffi::c_int != ' ' as i32
            && c_0 as ::core::ffi::c_int != '\t' as i32
            && c_0 as ::core::ffi::c_int != '\r' as i32
        {
            break;
        }
        cur_0 = cur_0.offset(1);
    }
    if *cur_0.offset(0 as ::core::ffi::c_int as isize) == 0
        || newlines_after >= 1 as int32_t
        || *cur_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '}' as i32
    {
        blank_after = true_0 != 0;
    }
    if !blank_after {
        return;
    }
    if newlines_after >= 1 as int32_t {
        let mut cur_1: *const ::core::ffi::c_char = finish;
        while *cur_1.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ' ' as i32
            || *cur_1.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\t' as i32
            || *cur_1.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\r' as i32
        {
            cur_1 = cur_1.offset(1);
        }
        if *cur_1.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\n' as i32
        {
            *length_out
                += flecs_ito_(
                    ::core::mem::size_of::<int32_t>() as size_t,
                    flecs_signed_int32_t__ != 0,
                    (cur_1.offset(1 as ::core::ffi::c_int as isize).offset_from(finish)
                        as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
                    cur_1.offset(1 as ::core::ffi::c_int as isize).offset_from(finish)
                        as ::core::ffi::c_long as uint64_t,
                    b"illegal conversion from value ((cur + 1) - finish) to type int32_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int32_t;
        }
        return;
    }
    if begin > code
        && *begin.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
            == '\n' as i32
    {
        let mut cur_2: *const ::core::ffi::c_char = begin
            .offset(-(1 as ::core::ffi::c_int as isize));
        while cur_2 > code
            && (*cur_2.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                == ' ' as i32
                || *cur_2.offset(-(1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int == '\t' as i32
                || *cur_2.offset(-(1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int == '\r' as i32)
        {
            cur_2 = cur_2.offset(-1);
        }
        if cur_2 == code
            || *cur_2.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                == '\n' as i32
        {
            let mut delta: int32_t = flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                (begin.offset_from(cur_2) as ::core::ffi::c_long)
                    < 0 as ::core::ffi::c_long,
                begin.offset_from(cur_2) as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value (begin - cur) to type int32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int32_t;
            *offset_out -= delta;
            *length_out += delta;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_new(
    mut script: *mut ecs_script_t,
) -> *mut ecs_script_edits_t {
    if script.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"script != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            929 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !script.is_null() {} else {
            __assert_fail(
                b"script != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                929 as ::core::ffi::c_uint,
                b"ecs_script_edits_t *ecs_script_edits_new(ecs_script_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: *mut ecs_script_edits_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_script_edits_t>() as ecs_size_t)
        as *mut ecs_script_edits_t;
    (*result).script = script;
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).edits,
        ::core::mem::size_of::<flecs_script_edit_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_script_edit_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).scopes,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_entity_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_map_init(&raw mut (*result).id_strs, ::core::ptr::null_mut::<ecs_allocator_t>());
    flecs_hashmap_init_(
        &raw mut (*result).index,
        ::core::mem::size_of::<flecs_script_edit_key_t>() as ecs_size_t,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        Some(
            flecs_script_edit_key_hash
                as unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t,
        ),
        Some(
            flecs_script_edit_key_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        ::core::ptr::null_mut::<ecs_allocator_t>(),
    );
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_free(mut edits: *mut ecs_script_edits_t) {
    if edits.is_null() {
        return;
    }
    let mut elems: *mut flecs_script_edit_t = ecs_vec_first(&raw mut (*edits).edits)
        as *mut flecs_script_edit_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*edits).edits);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*elems.offset(i as isize)).text as *mut ::core::ffi::c_void);
        i += 1;
    }
    let mut mit: ecs_map_iter_t = ecs_map_iter(&raw mut (*edits).id_strs);
    while ecs_map_next(&raw mut mit) {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            *mit.res.offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void,
        );
    }
    ecs_map_fini(&raw mut (*edits).id_strs);
    flecs_hashmap_fini(&raw mut (*edits).index);
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*edits).scopes,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*edits).edits,
        ::core::mem::size_of::<flecs_script_edit_t>() as ecs_size_t,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(edits as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_script_edit_add(
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut kind: flecs_script_edit_kind_t,
    mut offset: int32_t,
    mut length: int32_t,
    mut text: *mut ::core::ffi::c_char,
) -> *mut flecs_script_edit_t {
    let mut key: flecs_script_edit_key_t = flecs_script_edit_key_t {
        entity: entity,
        component: component,
    };
    let mut slot: flecs_hashmap_result_t = flecs_hashmap_ensure_(
        &raw mut (*edits).index,
        ::core::mem::size_of::<flecs_script_edit_key_t>() as ecs_size_t,
        &raw mut key as *const ::core::ffi::c_void,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    );
    let mut index: *mut int32_t = slot.value as *mut int32_t;
    if *index.offset(0 as ::core::ffi::c_int as isize) != 0 {
        let mut elem: *mut flecs_script_edit_t = ecs_vec_get(
            &raw mut (*edits).edits,
            ::core::mem::size_of::<flecs_script_edit_t>() as ecs_size_t,
            *index.offset(0 as ::core::ffi::c_int as isize) - 1 as int32_t,
        ) as *mut flecs_script_edit_t;
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*elem).text as *mut ::core::ffi::c_void);
        (*elem).kind = kind;
        (*elem).offset = offset;
        (*elem).length = length;
        (*elem).open_len = 0 as ::core::ffi::c_int as int32_t;
        (*elem).close_len = 0 as ::core::ffi::c_int as int32_t;
        (*elem).text = text;
        return elem;
    }
    let mut elem_0: *mut flecs_script_edit_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*edits).edits,
        ::core::mem::size_of::<flecs_script_edit_t>() as ecs_size_t,
    ) as *mut flecs_script_edit_t;
    (*elem_0).entity = entity;
    (*elem_0).component = component;
    (*elem_0).kind = kind;
    (*elem_0).offset = offset;
    (*elem_0).length = length;
    let fresh2 = (*edits).seq;
    (*edits).seq = (*edits).seq + 1;
    (*elem_0).seq = fresh2;
    (*elem_0).open_len = 0 as ::core::ffi::c_int as int32_t;
    (*elem_0).close_len = 0 as ::core::ffi::c_int as int32_t;
    (*elem_0).text = text;
    *index.offset(0 as ::core::ffi::c_int as isize) = ecs_vec_count(
        &raw mut (*edits).edits,
    );
    return elem_0;
}
unsafe extern "C" fn flecs_script_edit_entity(
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
) -> *mut ecs_script_entity_t {
    let mut impl_0: *mut ecs_script_impl_t = (*edits).script as *mut ecs_script_impl_t;
    let mut node: *mut ecs_script_entity_t = flecs_script_edit_find_w_template(
        impl_0,
        entity,
        ::core::ptr::null_mut::<ecs_entity_t>(),
    );
    if node.is_null() {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            (*(*edits).script).world,
            0 as ecs_entity_t,
            entity,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1020 as int32_t,
            b"entity '%s' is not declared by an editable statement in script '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            if !path.is_null() {
                path as *const ::core::ffi::c_char
            } else {
                b"?\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*(*edits).script).name,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<ecs_script_entity_t>();
    }
    return node;
}
unsafe extern "C" fn flecs_script_edit_component_str(
    mut edits: *mut ecs_script_edits_t,
    mut component: ecs_id_t,
) -> *const ::core::ffi::c_char {
    let mut cached: *mut ecs_map_val_t = ecs_map_get(
        &raw mut (*edits).id_strs,
        component as ecs_map_key_t,
    );
    if !cached.is_null() {
        return *cached.offset(0 as ::core::ffi::c_int as isize) as uintptr_t
            as *const ::core::ffi::c_char;
    }
    let mut impl_0: *mut ecs_script_impl_t = (*edits).script as *mut ecs_script_impl_t;
    if !(*edits).scopes_init {
        flecs_script_edit_using_scopes(impl_0, &raw mut (*edits).scopes);
        (*edits).scopes_init = true_0 != 0;
    }
    let mut result: *mut ::core::ffi::c_char = flecs_script_edit_id_str(
        impl_0,
        &raw mut (*edits).scopes,
        component,
    );
    ecs_map_insert(
        &raw mut (*edits).id_strs,
        component as ecs_map_key_t,
        result as uintptr_t as ecs_map_val_t,
    );
    return result;
}
unsafe extern "C" fn flecs_script_edit_set_text(
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut value: *const ::core::ffi::c_void,
    mut expr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if edits.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"edits != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1058 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !edits.is_null() {} else {
            __assert_fail(
                b"edits != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1058 as ::core::ffi::c_uint,
                b"int flecs_script_edit_set_text(ecs_script_edits_t *, ecs_entity_t, ecs_id_t, const void *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(component != 0 as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1059 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if component != 0 as ecs_id_t {} else {
            __assert_fail(
                b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1059 as ::core::ffi::c_uint,
                b"int flecs_script_edit_set_text(ecs_script_edits_t *, ecs_entity_t, ecs_id_t, const void *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut script: *mut ecs_script_t = (*edits).script;
    let mut code: *const ::core::ffi::c_char = (*script).code;
    let mut node: *mut ecs_script_entity_t = flecs_script_edit_entity(edits, entity);
    if node.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut stmt: *mut ecs_script_node_t = flecs_script_edit_find_stmt(node, component);
    if !stmt.is_null()
        && (*stmt).kind as ::core::ffi::c_uint
            == EcsAstComponent as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut comp: *mut ecs_script_component_t = stmt as *mut ecs_script_component_t;
        if !(*comp).value_pos.is_null() && !(*comp).value_end.is_null()
            && (*comp).value_pos >= code && (*comp).value_end > (*comp).value_pos
        {
            let mut value_pos: *const ::core::ffi::c_char = (*comp).value_pos;
            let mut value_end: *const ::core::ffi::c_char = (*comp).value_end;
            while value_pos < value_end
                && *(*__ctype_b_loc())
                    .offset(
                        *value_pos.offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int != 0
            {
                value_pos = value_pos.offset(1);
            }
            let mut style: flecs_script_value_style_t = flecs_script_edit_value_style(
                value_pos,
                value_end,
            );
            let mut text: *mut ::core::ffi::c_char = flecs_script_edit_value_str(
                (*script).world,
                component,
                value,
                expr,
                style,
                *value_pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '(' as i32,
            );
            if text.is_null() {
                return -(1 as ::core::ffi::c_int);
            }
            flecs_script_edit_add(
                edits,
                entity,
                component,
                FlecsScriptEditValue,
                flecs_ito_(
                    ::core::mem::size_of::<int32_t>() as size_t,
                    flecs_signed_int32_t__ != 0,
                    (value_pos.offset_from(code) as ::core::ffi::c_long)
                        < 0 as ::core::ffi::c_long,
                    value_pos.offset_from(code) as ::core::ffi::c_long as uint64_t,
                    b"illegal conversion from value (value_pos - code) to type int32_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int32_t,
                flecs_ito_(
                    ::core::mem::size_of::<int32_t>() as size_t,
                    flecs_signed_int32_t__ != 0,
                    (value_end.offset_from(value_pos) as ::core::ffi::c_long)
                        < 0 as ::core::ffi::c_long,
                    value_end.offset_from(value_pos) as ::core::ffi::c_long as uint64_t,
                    b"illegal conversion from value (value_end - value_pos) to type int32_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int32_t,
                text,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    let mut id_str: *const ::core::ffi::c_char = flecs_script_edit_component_str(
        edits,
        component,
    );
    if id_str.is_null() {
        let mut idstr: *mut ::core::ffi::c_char = ecs_id_str((*script).world, component);
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1108 as int32_t,
            b"cannot write component '%s' to script '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            if !idstr.is_null() {
                idstr as *const ::core::ffi::c_char
            } else {
                b"?\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*script).name,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(idstr as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    let mut value_str: *mut ::core::ffi::c_char = flecs_script_edit_value_str(
        (*script).world,
        component,
        value,
        expr,
        FlecsScriptValueNamed,
        false_0 != 0,
    );
    if value_str.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut stmt_buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    ecs_strbuf_appendstr(&raw mut stmt_buf, id_str);
    ecs_strbuf_appendstrn(
        &raw mut stmt_buf,
        b": \0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendstr(&raw mut stmt_buf, value_str);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(value_str as *mut ::core::ffi::c_void);
    let mut stmt_str: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut stmt_buf);
    if !stmt.is_null()
        && (*stmt).kind as ::core::ffi::c_uint
            == EcsAstTag as ::core::ffi::c_int as ::core::ffi::c_uint
        && !(*stmt).pos.is_null() && !(*stmt).end.is_null()
    {
        flecs_script_edit_add(
            edits,
            entity,
            component,
            FlecsScriptEditValue,
            flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                ((*stmt).pos.offset_from(code) as ::core::ffi::c_long)
                    < 0 as ::core::ffi::c_long,
                (*stmt).pos.offset_from(code) as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value (stmt->pos - code) to type int32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int32_t,
            flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                ((*stmt).end.offset_from((*stmt).pos) as ::core::ffi::c_long)
                    < 0 as ::core::ffi::c_long,
                (*stmt).end.offset_from((*stmt).pos) as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value (stmt->end - stmt->pos) to type int32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int32_t,
            stmt_str,
        );
        return 0 as ::core::ffi::c_int;
    }
    let mut indent: *mut ::core::ffi::c_char = flecs_script_edit_indent_str(
        code,
        (*node).node.pos,
    );
    let mut child_indent: *mut ::core::ffi::c_char = flecs_script_edit_child_indent(
        indent,
    );
    let mut scope: *mut ecs_script_scope_t = (*node).scope;
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut offset: int32_t = 0;
    let mut open_len: int32_t = 0 as int32_t;
    let mut close_len: int32_t = 0 as int32_t;
    if !scope.is_null() && !(*scope).open.is_null() && !(*scope).node.end.is_null() {
        let mut close: *const ::core::ffi::c_char = (*scope)
            .node
            .end
            .offset(-(1 as ::core::ffi::c_int as isize));
        let mut anchor: *const ::core::ffi::c_char = (*scope)
            .open
            .offset(1 as ::core::ffi::c_int as isize);
        let mut last_indent: *const ::core::ffi::c_char = child_indent;
        let mut stmt_indent: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
            &raw mut (*scope).stmts,
        ) as *mut *mut ecs_script_node_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            if !(**stmts.offset(i as isize)).end.is_null()
                && (**stmts.offset(i as isize)).end > anchor
                && (**stmts.offset(i as isize)).end <= close
            {
                anchor = (**stmts.offset(i as isize)).end;
                stmt_indent = flecs_script_edit_indent_str(
                    code,
                    (**stmts.offset(i as isize)).pos,
                );
            }
            i += 1;
        }
        if !stmt_indent.is_null() {
            last_indent = stmt_indent;
        }
        let mut newline: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut cur: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        cur = anchor;
        while cur < close {
            if *cur.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\n' as i32
            {
                newline = cur;
            }
            cur = cur.offset(1);
        }
        if newline.is_null() {
            ecs_strbuf_appendstrn(
                &raw mut buf,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        ecs_strbuf_appendstr(&raw mut buf, last_indent);
        ecs_strbuf_appendstr(&raw mut buf, stmt_str);
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        if !newline.is_null() {
            offset = flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                (newline.offset(1 as ::core::ffi::c_int as isize).offset_from(code)
                    as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
                newline.offset(1 as ::core::ffi::c_int as isize).offset_from(code)
                    as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value ((newline + 1) - code) to type int32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int32_t;
        } else {
            ecs_strbuf_appendstr(&raw mut buf, indent);
            offset = flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                (close.offset_from(code) as ::core::ffi::c_long)
                    < 0 as ::core::ffi::c_long,
                close.offset_from(code) as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value (close - code) to type int32_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int32_t;
            open_len = 1 as ::core::ffi::c_int as int32_t;
            close_len = strlen(indent) as ecs_size_t as int32_t;
        }
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(stmt_indent as *mut ::core::ffi::c_void);
    } else {
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b" {\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendstr(&raw mut buf, child_indent);
        ecs_strbuf_appendstr(&raw mut buf, stmt_str);
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendstr(&raw mut buf, indent);
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b"}\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        offset = flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            ((*node).node.end.offset_from(code) as ::core::ffi::c_long)
                < 0 as ::core::ffi::c_long,
            (*node).node.end.offset_from(code) as ::core::ffi::c_long as uint64_t,
            b"illegal conversion from value (node->node.end - code) to type int32_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int32_t;
        open_len = 3 as ::core::ffi::c_int as int32_t;
        close_len = (strlen(indent) as ecs_size_t + 1 as ecs_size_t) as int32_t;
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(stmt_str as *mut ::core::ffi::c_void);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(indent as *mut ::core::ffi::c_void);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(child_indent as *mut ::core::ffi::c_void);
    let mut edit: *mut flecs_script_edit_t = flecs_script_edit_add(
        edits,
        entity,
        component,
        FlecsScriptEditValue,
        offset,
        0 as int32_t,
        ecs_strbuf_get(&raw mut buf),
    );
    (*edit).open_len = open_len;
    (*edit).close_len = close_len;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_set(
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut value: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if value.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1222 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !value.is_null() {} else {
            __assert_fail(
                b"value != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1222 as ::core::ffi::c_uint,
                b"int ecs_script_edits_set(ecs_script_edits_t *, ecs_entity_t, ecs_id_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_script_edit_set_text(
        edits,
        entity,
        component,
        value,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_set_expr(
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut expr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if expr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"expr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1234 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !expr.is_null() {} else {
            __assert_fail(
                b"expr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1234 as ::core::ffi::c_uint,
                b"int ecs_script_edits_set_expr(ecs_script_edits_t *, ecs_entity_t, ecs_id_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_script_edit_set_text(
        edits,
        entity,
        component,
        ::core::ptr::null::<::core::ffi::c_void>(),
        expr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_remove(
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) -> ::core::ffi::c_int {
    if edits.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"edits != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1245 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !edits.is_null() {} else {
            __assert_fail(
                b"edits != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1245 as ::core::ffi::c_uint,
                b"int ecs_script_edits_remove(ecs_script_edits_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(component != 0 as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1246 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if component != 0 as ecs_id_t {} else {
            __assert_fail(
                b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1246 as ::core::ffi::c_uint,
                b"int ecs_script_edits_remove(ecs_script_edits_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut node: *mut ecs_script_entity_t = flecs_script_edit_entity(edits, entity);
    if node.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut stmt: *mut ecs_script_node_t = flecs_script_edit_find_stmt(node, component);
    if stmt.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if (*stmt).pos.is_null() || (*stmt).end.is_null() {
        let mut idstr: *mut ::core::ffi::c_char = ecs_id_str(
            (*(*edits).script).world,
            component,
        );
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1261 as int32_t,
            b"cannot remove '%s': component is part of the entity statement\0"
                as *const u8 as *const ::core::ffi::c_char,
            if !idstr.is_null() {
                idstr as *const ::core::ffi::c_char
            } else {
                b"?\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(idstr as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    let mut offset: int32_t = 0;
    let mut length: int32_t = 0;
    flecs_script_edit_line_span(
        (*(*edits).script).code,
        (*stmt).pos,
        (*stmt).end,
        &raw mut offset,
        &raw mut length,
    );
    flecs_script_edit_add(
        edits,
        entity,
        component,
        FlecsScriptEditRemove,
        offset,
        length,
        ecs_os_strdup_(b"\0" as *const u8 as *const ::core::ffi::c_char),
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_delete(
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
) -> ::core::ffi::c_int {
    if edits.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"edits != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1282 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !edits.is_null() {} else {
            __assert_fail(
                b"edits != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1282 as ::core::ffi::c_uint,
                b"int ecs_script_edits_delete(ecs_script_edits_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut node: *mut ecs_script_entity_t = flecs_script_edit_entity(edits, entity);
    if node.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut offset: int32_t = 0;
    let mut length: int32_t = 0;
    flecs_script_edit_line_span(
        (*(*edits).script).code,
        (*node).node.pos,
        (*node).node.end,
        &raw mut offset,
        &raw mut length,
    );
    flecs_script_edit_collapse_blank(
        (*(*edits).script).code,
        &raw mut offset,
        &raw mut length,
    );
    flecs_script_edit_add(
        edits,
        entity,
        0 as ecs_id_t,
        FlecsScriptEditDelete,
        offset,
        length,
        ecs_os_strdup_(b"\0" as *const u8 as *const ::core::ffi::c_char),
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_clear(
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) -> ::core::ffi::c_int {
    if edits.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"edits != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1307 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !edits.is_null() {} else {
            __assert_fail(
                b"edits != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1307 as ::core::ffi::c_uint,
                b"int ecs_script_edits_clear(ecs_script_edits_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut key: flecs_script_edit_key_t = flecs_script_edit_key_t {
        entity: entity,
        component: component,
    };
    let mut index: *mut int32_t = flecs_hashmap_get_(
        &raw mut (*edits).index,
        ::core::mem::size_of::<flecs_script_edit_key_t>() as ecs_size_t,
        &raw mut key as *const ::core::ffi::c_void,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    ) as *mut int32_t;
    if index.is_null() || *index.offset(0 as ::core::ffi::c_int as isize) == 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut i: int32_t = *index.offset(0 as ::core::ffi::c_int as isize) - 1 as int32_t;
    let mut elems: *mut flecs_script_edit_t = ecs_vec_first(&raw mut (*edits).edits)
        as *mut flecs_script_edit_t;
    ecs_os_api
        .free_
        .expect(
            "non-null function pointer",
        )((*elems.offset(i as isize)).text as *mut ::core::ffi::c_void);
    flecs_hashmap_remove_w_hash_(
        &raw mut (*edits).index,
        ::core::mem::size_of::<flecs_script_edit_key_t>() as ecs_size_t,
        &raw mut key as *const ::core::ffi::c_void,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        flecs_script_edit_key_hash(&raw mut key as *const ::core::ffi::c_void),
    );
    ecs_vec_remove(
        &raw mut (*edits).edits,
        ::core::mem::size_of::<flecs_script_edit_t>() as ecs_size_t,
        i,
    );
    if i < ecs_vec_count(&raw mut (*edits).edits) {
        let mut moved: flecs_script_edit_key_t = flecs_script_edit_key_t {
            entity: (*elems.offset(i as isize)).entity,
            component: (*elems.offset(i as isize)).component,
        };
        let mut moved_index: *mut int32_t = flecs_hashmap_get_(
            &raw mut (*edits).index,
            ::core::mem::size_of::<flecs_script_edit_key_t>() as ecs_size_t,
            &raw mut moved as *const ::core::ffi::c_void,
            ::core::mem::size_of::<int32_t>() as ecs_size_t,
        ) as *mut int32_t;
        if moved_index.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"moved_index != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1326 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !moved_index.is_null() {} else {
                __assert_fail(
                    b"moved_index != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1326 as ::core::ffi::c_uint,
                    b"int ecs_script_edits_clear(ecs_script_edits_t *, ecs_entity_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        *moved_index.offset(0 as ::core::ffi::c_int as isize) = i + 1 as int32_t;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_count(
    mut edits: *const ecs_script_edits_t,
) -> int32_t {
    if edits.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"edits != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1338 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !edits.is_null() {} else {
            __assert_fail(
                b"edits != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1338 as ::core::ffi::c_uint,
                b"int32_t ecs_script_edits_count(const ecs_script_edits_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_vec_count(&raw const (*edits).edits);
}
unsafe extern "C" fn flecs_script_edit_compare(
    mut a_ptr: *const ::core::ffi::c_void,
    mut b_ptr: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut a: *const flecs_script_edit_t = a_ptr as *const flecs_script_edit_t;
    let mut b: *const flecs_script_edit_t = b_ptr as *const flecs_script_edit_t;
    if (*a).offset != (*b).offset {
        return if (*a).offset < (*b).offset {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        };
    }
    if (*a).kind as ::core::ffi::c_uint != (*b).kind as ::core::ffi::c_uint {
        if (*a).kind as ::core::ffi::c_uint
            == FlecsScriptEditDelete as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return -(1 as ::core::ffi::c_int);
        }
        if (*b).kind as ::core::ffi::c_uint
            == FlecsScriptEditDelete as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    if (*a).length != (*b).length {
        return if (*a).length > (*b).length {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        };
    }
    return if (*a).seq < (*b).seq {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*a).seq > (*b).seq) as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_edits_apply(
    mut edits: *const ecs_script_edits_t,
) -> *mut ::core::ffi::c_char {
    if edits.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"edits != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1376 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !edits.is_null() {} else {
            __assert_fail(
                b"edits != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1376 as ::core::ffi::c_uint,
                b"char *ecs_script_edits_apply(const ecs_script_edits_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut code: *const ::core::ffi::c_char = (*(*edits).script).code;
    if code.is_null() {
        code = b"\0" as *const u8 as *const ::core::ffi::c_char;
    }
    let mut count: int32_t = ecs_vec_count(&raw const (*edits).edits);
    if count == 0 {
        return ecs_os_strdup_(code);
    }
    let mut sorted: *mut flecs_script_edit_t = ecs_os_api
        .malloc_
        .expect(
            "non-null function pointer",
        )(
        ::core::mem::size_of::<flecs_script_edit_t>() as ecs_size_t * count as ecs_size_t,
    ) as *mut flecs_script_edit_t;
    memcpy(
        sorted as *mut ::core::ffi::c_void,
        ecs_vec_first(&raw const (*edits).edits),
        (::core::mem::size_of::<flecs_script_edit_t>() as ecs_size_t as size_t)
            .wrapping_mul(count as size_t),
    );
    qsort(
        sorted as *mut ::core::ffi::c_void,
        flecs_ito_(
            ::core::mem::size_of::<size_t>() as size_t,
            flecs_signed_size_t__ != 0,
            count < 0 as int32_t,
            count as uint64_t,
            b"illegal conversion from value ((count)) to type size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as size_t,
        ::core::mem::size_of::<flecs_script_edit_t>() as size_t,
        Some(
            flecs_script_edit_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut i: int32_t = 0;
    let mut cursor: int32_t = 0 as int32_t;
    let mut delete_start: int32_t = 0 as int32_t;
    let mut delete_end: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut edit: *mut flecs_script_edit_t = sorted.offset(i as isize)
            as *mut flecs_script_edit_t;
        if (*edit).kind as ::core::ffi::c_uint
            == FlecsScriptEditDelete as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*edit).offset >= cursor
        {
            delete_start = (*edit).offset;
            delete_end = (*edit).offset + (*edit).length;
        }
        if (*edit).offset < cursor {
            if !((*edit).offset >= delete_start
                && (*edit).offset + (*edit).length <= delete_end)
            {
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1412 as int32_t,
                    b"conflicting edits for script '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*edits).script).name,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(sorted as *mut ::core::ffi::c_void);
                ecs_strbuf_reset(&raw mut buf);
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        } else {
            ecs_strbuf_appendstrn(
                &raw mut buf,
                code.offset(cursor as isize) as *const ::core::ffi::c_char,
                (*edit).offset - cursor,
            );
            let mut last: int32_t = i;
            if (*edit).length == 0 && ((*edit).open_len != 0 || (*edit).close_len != 0) {
                while (last + 1 as int32_t) < count {
                    let mut next: *mut flecs_script_edit_t = sorted
                        .offset((last + 1 as int32_t) as isize)
                        as *mut flecs_script_edit_t;
                    if (*next).offset != (*edit).offset || (*next).length != 0
                        || (*next).entity != (*edit).entity
                        || (*next).open_len == 0 && (*next).close_len == 0
                    {
                        break;
                    }
                    last += 1;
                }
            }
            if last != i {
                ecs_strbuf_appendstrn(&raw mut buf, (*edit).text, (*edit).open_len);
                let mut j: int32_t = 0;
                j = i;
                while j <= last {
                    let mut e: *mut flecs_script_edit_t = sorted.offset(j as isize)
                        as *mut flecs_script_edit_t;
                    ecs_strbuf_appendstrn(
                        &raw mut buf,
                        (*e).text.offset((*e).open_len as isize)
                            as *mut ::core::ffi::c_char,
                        strlen((*e).text) as int32_t - (*e).open_len - (*e).close_len,
                    );
                    j += 1;
                }
                ecs_strbuf_appendstr(
                    &raw mut buf,
                    (*edit)
                        .text
                        .offset(
                            ((strlen
                                as unsafe extern "C" fn(
                                    *const ::core::ffi::c_char,
                                ) -> size_t)((*edit).text) as ecs_size_t
                                - (*edit).close_len as ecs_size_t) as isize,
                        ) as *mut ::core::ffi::c_char,
                );
                i = last;
            } else if !(*edit).text.is_null()
                && *(*edit).text.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int != 0
            {
                ecs_strbuf_appendstr(&raw mut buf, (*edit).text);
            }
            cursor = (*edit).offset + (*edit).length;
        }
        i += 1;
    }
    ecs_strbuf_appendstr(
        &raw mut buf,
        code.offset(cursor as isize) as *const ::core::ffi::c_char,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(sorted as *mut ::core::ffi::c_void);
    let mut result: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut buf);
    if result.is_null() {
        result = ecs_os_strdup_(b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    return result;
}
unsafe extern "C" fn flecs_script_edit_expr_is_const(
    mut node: *mut ecs_expr_node_t,
) -> bool {
    if node.is_null() {
        return false_0 != 0;
    }
    match (*node).kind as ::core::ffi::c_uint {
        0 | 3 => return true_0 != 0,
        2 => {
            let mut init: *mut ecs_expr_initializer_t = node
                as *mut ecs_expr_initializer_t;
            let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
                &raw mut (*init).elements,
            ) as *mut ecs_expr_initializer_element_t;
            let mut i: int32_t = 0;
            let mut count: int32_t = ecs_vec_count(&raw mut (*init).elements);
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                if !(*elems.offset(i as isize)).key.is_null()
                    && !flecs_script_edit_expr_is_const((*elems.offset(i as isize)).key)
                {
                    return false_0 != 0;
                }
                if !flecs_script_edit_expr_is_const((*elems.offset(i as isize)).value) {
                    return false_0 != 0;
                }
                i += 1;
            }
            return true_0 != 0;
        }
        6 => {
            return flecs_script_edit_expr_is_const(
                (*(node as *mut ecs_expr_identifier_t)).expr,
            );
        }
        17 | 18 => {
            return flecs_script_edit_expr_is_const(
                (*(node as *mut ecs_expr_cast_t)).expr,
            );
        }
        4 => {
            return flecs_script_edit_expr_is_const(
                (*(node as *mut ecs_expr_unary_t)).expr,
            );
        }
        5 => {
            return flecs_script_edit_expr_is_const(
                (*(node as *mut ecs_expr_binary_t)).left,
            ) as ::core::ffi::c_int != 0
                && flecs_script_edit_expr_is_const(
                    (*(node as *mut ecs_expr_binary_t)).right,
                ) as ::core::ffi::c_int != 0;
        }
        1 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 19 | 20 | 21 | 22 | _ => {
            return false_0 != 0;
        }
    };
}
unsafe extern "C" fn flecs_script_edit_text_has_var(
    mut pos: *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
) -> bool {
    while pos < end {
        let mut c: ::core::ffi::c_char = *pos.offset(0 as ::core::ffi::c_int as isize);
        if c as ::core::ffi::c_int == '"' as i32 || c as ::core::ffi::c_int == '`' as i32
        {
            pos = pos.offset(1);
            while pos < end
                && *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != c as ::core::ffi::c_int
            {
                if *pos.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\\' as i32 && pos.offset(1 as ::core::ffi::c_int as isize) < end
                {
                    pos = pos.offset(1);
                }
                pos = pos.offset(1);
            }
        } else if c as ::core::ffi::c_int == '$' as i32 {
            return true_0 != 0
        }
        pos = pos.offset(1);
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_edit_stmt_changed(
    mut world: *mut ecs_world_t,
    mut script: *mut ecs_script_t,
    mut entity: ecs_entity_t,
    mut stmt: *mut ecs_script_component_t,
    mut current_out: *mut *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut id: ecs_id_t = (*stmt).id.eval;
    *current_out = ::core::ptr::null::<::core::ffi::c_void>();
    if id == 0 || (*stmt).expr.is_null() || (*stmt).id.interface != 0 {
        return 0 as ::core::ffi::c_int;
    }
    if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        && ecs_has_id(world, id as ecs_entity_t, FLECS_IDEcsScriptVisitorID_ as ecs_id_t)
            as ::core::ffi::c_int != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    if !ecs_owns_id(world, entity, id) {
        return 0 as ::core::ffi::c_int;
    }
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, id);
    if ti.is_null() || (*(*stmt).expr).type_info.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if !flecs_script_edit_expr_is_const((*stmt).expr) {
        return 0 as ::core::ffi::c_int;
    }
    if (*stmt).value_pos.is_null() || (*stmt).value_end.is_null()
        || flecs_script_edit_text_has_var((*stmt).value_pos, (*stmt).value_end)
            as ::core::ffi::c_int != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut current: *const ::core::ffi::c_void = ecs_get_id(world, entity, id);
    if current.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut current_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut script_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: ecs_value_t = ecs_value_t {
        type_0: (*ti).component,
        ptr: ecs_os_api.malloc_.expect("non-null function pointer")((*ti).size),
    };
    if (*ti).hooks.ctor.is_none() {
        memset(value.ptr, 0 as ::core::ffi::c_int, (*ti).size as size_t);
    } else {
        flecs_type_info_ctor(value.ptr, 1 as int32_t, ti);
    }
    let mut desc: ecs_expr_eval_desc_t = ecs_expr_eval_desc_t {
        name: (*script).name,
        expr: ::core::ptr::null::<::core::ffi::c_char>(),
        vars: ::core::ptr::null::<ecs_script_vars_t>(),
        type_0: (*ti).component,
        lookup_action: None,
        lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        disable_folding: false,
        disable_dynamic_variable_binding: false,
        allow_unresolved_identifiers: false,
        partial: false,
        runtime: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
        script_visitor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if flecs_expr_visit_eval(script, (*stmt).expr, &raw mut desc, &raw mut value) != 0 {
        result = -(1 as ::core::ffi::c_int);
    } else {
        current_str = flecs_script_ptr_to_expr_precise(
            world,
            (*ti).component,
            current,
            true_0 != 0,
        );
        script_str = flecs_script_ptr_to_expr_precise(
            world,
            (*ti).component,
            value.ptr,
            true_0 != 0,
        );
        if current_str.is_null() || script_str.is_null() {
            result = -(1 as ::core::ffi::c_int);
        } else if strcmp(current_str, script_str) != 0 {
            *current_out = current;
            result = 1 as ::core::ffi::c_int;
        }
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(current_str as *mut ::core::ffi::c_void);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(script_str as *mut ::core::ffi::c_void);
    flecs_type_info_dtor(value.ptr, 1 as int32_t, ti);
    ecs_os_api.free_.expect("non-null function pointer")(value.ptr);
    return result;
}
unsafe extern "C" fn flecs_script_edit_entity_from_scene(
    mut world: *mut ecs_world_t,
    mut edits: *mut ecs_script_edits_t,
    mut entity: ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut impl_0: *mut ecs_script_impl_t = (*edits).script as *mut ecs_script_impl_t;
    let mut node: *mut ecs_script_entity_t = flecs_script_edit_find(impl_0, entity);
    if node.is_null() || (*node).node.pos.is_null() || (*node).node.end.is_null()
        || (*node).scope.is_null()
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut stmts: *mut *mut ecs_script_node_t = ecs_vec_first(
        &raw mut (*(*node).scope).stmts,
    ) as *mut *mut ecs_script_node_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*node).scope).stmts);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if !((**stmts.offset(i as isize)).kind as ::core::ffi::c_uint
            != EcsAstComponent as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            let mut stmt: *mut ecs_script_component_t = *stmts.offset(i as isize)
                as *mut ecs_script_component_t;
            if !(flecs_script_edit_find_stmt(node, (*stmt).id.eval)
                != *stmts.offset(i as isize))
            {
                let mut current: *const ::core::ffi::c_void = ::core::ptr::null::<
                    ::core::ffi::c_void,
                >();
                let mut changed: ::core::ffi::c_int = flecs_script_edit_stmt_changed(
                    world,
                    (*edits).script,
                    entity,
                    stmt,
                    &raw mut current,
                );
                if changed == -(1 as ::core::ffi::c_int) {
                    return -(1 as ::core::ffi::c_int);
                }
                if !(changed == 0) {
                    if ecs_script_edits_set(edits, entity, (*stmt).id.eval, current) != 0
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_from_scene(
    mut world: *mut ecs_world_t,
    mut script: ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1687 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1687 as ::core::ffi::c_uint,
                b"int ecs_script_from_scene(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(script != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"script != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1688 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if script != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"script != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1688 as ::core::ffi::c_uint,
                b"int ecs_script_from_scene(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut s: *const EcsScript = ecs_get_id(
        world,
        script,
        FLECS_IDEcsScriptID_ as ecs_id_t,
    ) as *const EcsScript;
    if s.is_null() || (*s).script.is_null() || !(*s).template_.is_null() {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            script,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1693 as int32_t,
            b"entity '%s' is not a managed script\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut code: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut edits: *mut ecs_script_edits_t = ecs_script_edits_new((*s).script);
    if edits.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut it: ecs_iter_t = ecs_each_id(
        world,
        ECS_PAIR
            | (FLECS_IDEcsScriptID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(script as uint32_t as ecs_id_t),
    );
    's_95: loop {
        if !ecs_each_next(&raw mut it) {
            current_block = 18386322304582297246;
            break;
        }
        let mut i: int32_t = 0;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < it.count {
            if flecs_script_edit_entity_from_scene(
                world,
                edits,
                *it.entities.offset(i as isize),
            ) != 0
            {
                ecs_iter_fini(&raw mut it);
                result = -(1 as ::core::ffi::c_int);
                current_block = 7451215314934178237;
                break 's_95;
            } else {
                i += 1;
            }
        }
    }
    match current_block {
        18386322304582297246 => {
            if !(ecs_script_edits_count(edits) == 0) {
                code = ecs_script_edits_apply(edits);
                if code.is_null() {
                    result = -(1 as ::core::ffi::c_int);
                } else if !(!(*s).code.is_null() && strcmp(code, (*s).code) == 0) {
                    ecs_script_edits_free(edits);
                    edits = ::core::ptr::null_mut::<ecs_script_edits_t>();
                    if ecs_script_reload(world, script, code) != 0 {
                        result = -(1 as ::core::ffi::c_int);
                    } else {
                        result = 1 as ::core::ffi::c_int;
                    }
                }
            }
        }
        _ => {}
    }
    ecs_script_edits_free(edits);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(code as *mut ::core::ffi::c_void);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_save(
    mut world: *mut ecs_world_t,
    mut script: ecs_entity_t,
) -> ::core::ffi::c_int {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1755 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1755 as ::core::ffi::c_uint,
                b"int ecs_script_save(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(script != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"script != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1756 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if script != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"script != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1756 as ::core::ffi::c_uint,
                b"int ecs_script_save(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut s: *const EcsScript = ecs_get_id(
        world,
        script,
        FLECS_IDEcsScriptID_ as ecs_id_t,
    ) as *const EcsScript;
    if s.is_null() {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            script,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1761 as int32_t,
            b"entity '%s' is not a script\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    if (*s).filename.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    let mut file: *mut FILE = ecs_os_api
        .fopen_
        .expect(
            "non-null function pointer",
        )((*s).filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    if file.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1772 as int32_t,
            b"cannot open file '%s' for writing\0" as *const u8
                as *const ::core::ffi::c_char,
            (*s).filename,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut code: *const ::core::ffi::c_char = if !(*s).code.is_null() {
        (*s).code as *const ::core::ffi::c_char
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    let mut len: size_t = strlen(code) as ecs_size_t as size_t;
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if len != 0
        && ecs_os_api
            .fwrite_
            .expect(
                "non-null function pointer",
            )(code as *const ::core::ffi::c_void, len, 1 as size_t, file) != 1 as size_t
    {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/edit.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1780 as int32_t,
            b"failed to write file '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            (*s).filename,
        );
        result = -(1 as ::core::ffi::c_int);
    }
    ecs_os_api.fclose_.expect("non-null function pointer")(file);
    if result == 0 {
        let mut ms: *mut EcsScript = ecs_get_mut_id(
            world,
            script,
            FLECS_IDEcsScriptID_ as ecs_id_t,
        ) as *mut EcsScript;
        ecs_os_strset(&raw mut (*ms).saved_code, code);
    }
    return result;
}

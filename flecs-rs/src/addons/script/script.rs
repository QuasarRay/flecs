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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn ecs_vec_clear(vec: *mut ecs_vec_t);
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_remove_ordered(v: *mut ecs_vec_t, size: ecs_size_t, index: int32_t);
    fn ecs_vec_remove_last(vec: *mut ecs_vec_t);
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_vec_last(vec: *const ecs_vec_t, size: ecs_size_t) -> *mut ::core::ffi::c_void;
    fn flecs_bfree(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
    );
    fn flecs_allocator_init(a: *mut ecs_allocator_t);
    fn flecs_allocator_fini(a: *mut ecs_allocator_t);
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strset(
        str: *mut *mut ::core::ffi::c_char,
        value: *const ::core::ffi::c_char,
    );
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_default_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_asprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn flecs_suspend_readonly(
        world: *const ecs_world_t,
        state: *mut ecs_suspend_readonly_state_t,
    ) -> *mut ecs_world_t;
    fn flecs_resume_readonly(
        world: *mut ecs_world_t,
        state: *mut ecs_suspend_readonly_state_t,
    );
    static ECS_PAIR: ecs_id_t;
    static EcsOnInstantiate: ecs_entity_t;
    static EcsDontInherit: ecs_entity_t;
    static EcsPairIsTag: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    fn ecs_is_stage(world: *const ecs_world_t) -> bool;
    fn ecs_stage_is_readonly(world: *const ecs_world_t) -> bool;
    fn ecs_new(world: *mut ecs_world_t) -> ecs_entity_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_delete_with(world: *mut ecs_world_t, component: ecs_id_t);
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
    fn ecs_set_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
        ptr: *const ::core::ffi::c_void,
    );
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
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
    fn ecs_new_from_path_w_sep(
        world: *mut ecs_world_t,
        parent: ecs_entity_t,
        path: *const ::core::ffi::c_char,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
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
    fn ecs_each_id(world: *const ecs_world_t, component: ecs_id_t) -> ecs_iter_t;
    fn ecs_children(world: *const ecs_world_t, parent: ecs_entity_t) -> ecs_iter_t;
    fn ecs_children_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_iter_is_true(it: *mut ecs_iter_t) -> bool;
    fn ecs_table_has_id(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
    ) -> bool;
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
    static mut EcsScriptTemplate: ecs_entity_t;
    fn ecs_script_parse(
        world: *mut ecs_world_t,
        name: *const ::core::ffi::c_char,
        code: *const ::core::ffi::c_char,
        desc: *const ecs_script_eval_desc_t,
        result: *mut ecs_script_eval_result_t,
    ) -> *mut ecs_script_t;
    fn ecs_script_eval(
        script: *const ecs_script_t,
        desc: *const ecs_script_eval_desc_t,
        result: *mut ecs_script_eval_result_t,
    ) -> ::core::ffi::c_int;
    fn ecs_script_ast_to_str(
        script: *mut ecs_script_t,
        colors: bool,
    ) -> *mut ::core::ffi::c_char;
    static FLECS_IDEcsPrimitiveID_: ecs_entity_t;
    static FLECS_IDEcsEnumID_: ecs_entity_t;
    static FLECS_IDEcsBitmaskID_: ecs_entity_t;
    static FLECS_IDEcsStructID_: ecs_entity_t;
    static FLECS_IDEcsArrayID_: ecs_entity_t;
    static FLECS_IDEcsVectorID_: ecs_entity_t;
    static FLECS_IDEcsMapID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    fn ecs_struct_init(
        world: *mut ecs_world_t,
        desc: *const ecs_struct_desc_t,
    ) -> ecs_entity_t;
    fn ecs_opaque_init(
        world: *mut ecs_world_t,
        desc: *const ecs_opaque_desc_t,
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
    fn flecs_delete_with(world: *mut ecs_world_t, id: ecs_id_t, force_delete: bool);
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_load_from_file(
        filename: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn flecs_log_uncaptured(level: int32_t, fmt: *const ::core::ffi::c_char, ...);
    fn flecs_script_state_init(state: *mut ecs_script_state_t);
    fn flecs_script_state_fini(state: *mut ecs_script_state_t);
    fn flecs_expr_visit_free(script: *mut ecs_script_t, node: *mut ecs_expr_node_t);
    fn flecs_script_runtime_get(world: *mut ecs_world_t) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_error_reset(r: *mut ecs_script_runtime_t);
    fn flecs_script_eval(
        script: *const ecs_script_t,
        desc: *const ecs_script_eval_desc_t,
        tag: ecs_id_t,
        input: uint64_t,
        result: *mut ecs_script_eval_result_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_async_import(world: *mut ecs_world_t);
    fn flecs_script_async_tasks_free(tasks: *mut ecs_vec_t);
    fn flecs_script_struct_visit(
        ctx: *const ecs_script_visitor_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_enum_visit(
        ctx: *const ecs_script_visitor_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_bitmask_visit(
        ctx: *const ecs_script_visitor_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_vector_visit(
        ctx: *const ecs_script_visitor_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_array_visit(
        ctx: *const ecs_script_visitor_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_map_visit(
        ctx: *const ecs_script_visitor_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_primitive_visit(
        ctx: *const ecs_script_visitor_ctx_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_observe_refs(
        world: *mut ecs_world_t,
        script: ecs_entity_t,
        refs: *mut ecs_vec_t,
        observers: *mut ecs_vec_t,
    );
    fn flecs_script_update_dyn_observers(
        world: *mut ecs_world_t,
        script: ecs_entity_t,
        instance: ecs_entity_t,
        run_refs: *mut ecs_vec_t,
        observers: *mut ecs_vec_t,
        input: uint64_t,
    );
    fn flecs_script_update_resolve_observers(
        world: *mut ecs_world_t,
        script: ecs_entity_t,
        impl_0: *mut ecs_script_impl_t,
        observers: *mut ecs_vec_t,
    );
    fn flecs_script_ref_observers_fini(observers: *mut ecs_vec_t);
    fn flecs_script_ref_observers_clear(
        world: *mut ecs_world_t,
        observers: *mut ecs_vec_t,
    );
    fn flecs_script_pending_resolve_remove(
        world: *mut ecs_world_t,
        script: ecs_entity_t,
    );
    fn flecs_script_refs_import(world: *mut ecs_world_t);
    fn flecs_script_template_fini(
        script: *mut ecs_script_impl_t,
        template: *mut ecs_script_template_t,
    );
    fn flecs_script_template_import(world: *mut ecs_world_t);
    fn flecs_script_ir_free(ir: *mut ecs_script_ir_t);
    fn flecs_script_ir_ensure(script: *mut ecs_script_impl_t) -> *mut ecs_script_ir_t;
    fn flecs_script_ir_to_buf(
        script: *const ecs_script_impl_t,
        ir: *const ecs_script_ir_t,
        buf: *mut ecs_strbuf_t,
    );
    fn flecs_script_scope_new(parser: *mut ecs_parser_t) -> *mut ecs_script_scope_t;
    fn flecs_script_visit_free(script: *mut ecs_script_t) -> ::core::ffi::c_int;
    fn flecs_function_import(world: *mut ecs_world_t);
    fn flecs_script_edit_cache_fini(impl_0: *mut ecs_script_impl_t);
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
pub type ecs_module_action_t = Option<unsafe extern "C" fn(*mut ecs_world_t) -> ()>;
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
pub struct ecs_component_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub type_0: ecs_type_info_t,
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
pub struct ecs_script_template_ref_t {
    pub type_0: ecs_entity_t,
    pub value: *mut ::core::ffi::c_void,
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
pub struct ecs_script_eval_desc_t {
    pub runtime: *mut ecs_script_runtime_t,
    pub skip_unknown: bool,
    pub ir: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_eval_result_t {
    pub error: *mut ::core::ffi::c_char,
    pub line: int32_t,
    pub column: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_unresolved_component_ref_t {
    pub entity: ecs_entity_t,
    pub component: ecs_id_t,
    pub is_has: bool,
    pub line: int32_t,
    pub column: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_unresolved_ref_t {
    pub name: *const ::core::ffi::c_char,
    pub kind: flecs_script_unresolved_kind_t,
    pub line: int32_t,
    pub column: int32_t,
    pub offset: int32_t,
}
pub type flecs_script_unresolved_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptUnresolvedVariable: flecs_script_unresolved_kind_t = 2;
pub const FlecsScriptUnresolvedComponent: flecs_script_unresolved_kind_t = 1;
pub const FlecsScriptUnresolvedEntity: flecs_script_unresolved_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_region_t {
    pub scope_first: int32_t,
    pub scope_count: int32_t,
    pub for_first: int32_t,
    pub for_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ref_t {
    pub entity: ecs_entity_t,
    pub name: *const ::core::ffi::c_char,
    pub component: ecs_id_t,
    pub observer: ecs_entity_t,
    pub input: uint64_t,
    pub is_has: bool,
    pub is_resolve: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_desc_t {
    pub entity: ecs_entity_t,
    pub filename: *const ::core::ffi::c_char,
    pub code: *const ::core::ffi::c_char,
    pub skip_unknown: bool,
    pub ir: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_opaque_desc_t {
    pub entity: ecs_entity_t,
    pub type_0: EcsOpaque,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptVisitor {
    pub visit: ecs_script_visitor_action_t,
    pub ctx: *mut ::core::ffi::c_void,
}
pub type ecs_script_visitor_action_t = Option<
    unsafe extern "C" fn(*const ecs_script_visitor_ctx_t) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_visitor_ctx_t {
    pub world: *mut ecs_world_t,
    pub entity: ecs_entity_t,
    pub kind: ecs_entity_t,
    pub initializer: *mut ecs_expr_initializer_t,
    pub eval: *mut ecs_script_eval_visitor_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_eval_visitor_t {
    pub base: ecs_script_visit_t,
    pub world: *mut ecs_world_t,
    pub r: *mut ecs_script_runtime_t,
    pub template: *mut ecs_script_template_t,
    pub instance_template: *mut ecs_script_template_t,
    pub template_entity: ecs_entity_t,
    pub template_instance: ecs_entity_t,
    pub body_template: ecs_entity_t,
    pub script_entity: ecs_entity_t,
    pub script_tag: ecs_id_t,
    pub module: ecs_entity_t,
    pub parent: ecs_entity_t,
    pub entity: *mut flecs_script_entity_state_t,
    pub with_relationship: ecs_entity_t,
    pub with_relationship_sp: int32_t,
    pub is_with_scope: bool,
    pub vars: *mut ecs_script_vars_t,
    pub type_visitor: *mut ::core::ffi::c_void,
    pub input: uint64_t,
    pub internal: uint64_t,
    pub state: *mut ecs_script_state_t,
    pub run_refs: *mut ecs_vec_t,
    pub symbol_offset: int32_t,
    pub visit: int32_t,
    pub scope_slot: int32_t,
    pub for_slot: int32_t,
    pub force: bool,
    pub id_ref: *const ecs_script_template_ref_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_entity_state_t {
    pub node: *mut ecs_script_entity_t,
    pub eval: ecs_entity_t,
    pub eval_kind: ecs_entity_t,
    pub prev_entity: *mut flecs_script_entity_state_t,
    pub prev_template_entity: ecs_entity_t,
    pub prev_force: bool,
    pub prev_is_with_scope: bool,
    pub symbol: int32_t,
    pub for_slot: int32_t,
    pub created: bool,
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
pub struct ecs_script_visit_t {
    pub script: *mut ecs_script_impl_t,
    pub nodes: [*mut ecs_script_node_t; 132],
    pub prev: *mut ecs_script_node_t,
    pub next: *mut ecs_script_node_t,
    pub depth: int32_t,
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
pub const EcsPrimitiveKindLast: ecs_primitive_kind_t = 18;
pub type ecs_primitive_kind_t = ::core::ffi::c_uint;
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
pub struct ecs_parser_t {
    pub name: *const ::core::ffi::c_char,
    pub code: *const ::core::ffi::c_char,
    pub pos: *const ::core::ffi::c_char,
    pub fixed_pos: *const ::core::ffi::c_char,
    pub stmt_pos: *const ::core::ffi::c_char,
    pub token_ends: [*const ::core::ffi::c_char; 8],
    pub token_ends_i: int32_t,
    pub expr_pos: *const ::core::ffi::c_char,
    pub expr_end: *const ::core::ffi::c_char,
    pub token_cur: *mut ::core::ffi::c_char,
    pub token_end: *mut ::core::ffi::c_char,
    pub token_keep: *mut ::core::ffi::c_char,
    pub significant_newline: bool,
    pub merge_variable_members: bool,
    pub async_scope: bool,
    pub scope_depth: int16_t,
    pub expr_depth: int16_t,
    pub elem_depth: int16_t,
    pub world: *mut ecs_world_t,
    pub script: *mut ecs_script_impl_t,
    pub scope: *mut ecs_script_scope_t,
    pub term: *mut ecs_term_t,
    pub extra_oper: ecs_oper_kind_t,
    pub extra_args: *mut ecs_term_ref_t,
}
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const FLECS_SCRIPT_UNDO_MAX: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptVisitorID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptConstVarID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptMutVarID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptFunctionID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptMethodID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsScriptVectorType: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptVectorTypeID_: ecs_entity_t = 0;
unsafe extern "C" fn flecs_script_undo_fini(mut undo: *mut ecs_vec_t) {
    let mut versions: *mut *mut ::core::ffi::c_char = ecs_vec_first(undo)
        as *mut *mut ::core::ffi::c_char;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(undo);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(*versions.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        undo,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
    );
}
unsafe extern "C" fn flecs_script_undo_push(
    mut s: *mut EcsScript,
    mut code: *const ::core::ffi::c_char,
) {
    if (*s).code.is_null() || strcmp((*s).code, code) == 0 {
        return;
    }
    ecs_vec_init_if(
        &raw mut (*s).undo,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
    );
    if ecs_vec_count(&raw mut (*s).undo) >= FLECS_SCRIPT_UNDO_MAX as int32_t {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            *(ecs_vec_first(&raw mut (*s).undo) as *mut *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        );
        ecs_vec_remove_ordered(
            &raw mut (*s).undo,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
            0 as int32_t,
        );
    }
    let ref mut fresh0 = *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*s).undo,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
    ) as *mut *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh0 = (*s).code;
    (*s).code = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_component_fini(mut ptr: *mut EcsScript) {
    if !(*ptr).template_.is_null() {
        flecs_script_template_fini(
            (*ptr).script as *mut ecs_script_impl_t,
            (*ptr).template_,
        );
    }
    if !(*ptr).script.is_null() {
        if (*ptr).template_.is_null() {
            flecs_script_async_tasks_free(
                &raw mut (*((*ptr).script as *mut ecs_script_impl_t)).async_tasks,
            );
        }
        ecs_script_free((*ptr).script);
    }
    ecs_os_api
        .free_
        .expect(
            "non-null function pointer",
        )((*ptr).filename as *mut ::core::ffi::c_void);
    ecs_os_api
        .free_
        .expect("non-null function pointer")((*ptr).code as *mut ::core::ffi::c_void);
    ecs_os_api
        .free_
        .expect("non-null function pointer")((*ptr).error as *mut ::core::ffi::c_void);
    ecs_os_api
        .free_
        .expect(
            "non-null function pointer",
        )((*ptr).saved_code as *mut ::core::ffi::c_void);
    flecs_script_undo_fini(&raw mut (*ptr).undo);
    flecs_script_ref_observers_fini(&raw mut (*ptr).observers);
    flecs_script_ref_observers_fini(&raw mut (*ptr).dyn_observers);
}
unsafe extern "C" fn EcsScript_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsScript = (_dst_ptr as *mut EcsScript).offset(i as isize)
            as *mut EcsScript;
        let mut src: *mut EcsScript = (_src_ptr as *mut EcsScript).offset(i as isize)
            as *mut EcsScript;
        flecs_script_component_fini(dst);
        *dst = *src;
        memset(
            src as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<EcsScript>() as ecs_size_t as size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn EcsScript_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsScript = (_ptr as *mut EcsScript).offset(i as isize)
            as *mut EcsScript;
        flecs_script_component_fini(ptr);
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_tag(
    mut script: ecs_entity_t,
    mut instance: ecs_entity_t,
) -> ecs_id_t {
    if instance == 0 {
        return ECS_PAIR
            | (FLECS_IDEcsScriptID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(script as uint32_t as ecs_id_t)
    } else {
        return ECS_PAIR
            | (EcsChildOf << 32 as ::core::ffi::c_int)
                .wrapping_add(instance as uint32_t as ecs_id_t)
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_new(
    mut world: *mut ecs_world_t,
) -> *mut ecs_script_t {
    let mut result: *mut ecs_script_impl_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_script_impl_t>() as ecs_size_t)
        as *mut ecs_script_impl_t;
    flecs_allocator_init(&raw mut (*result).allocator);
    let mut parser: ecs_parser_t = ecs_parser_t {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        code: ::core::ptr::null::<::core::ffi::c_char>(),
        pos: ::core::ptr::null::<::core::ffi::c_char>(),
        fixed_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        stmt_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        token_ends: [::core::ptr::null::<::core::ffi::c_char>(); 8],
        token_ends_i: 0,
        expr_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        expr_end: ::core::ptr::null::<::core::ffi::c_char>(),
        token_cur: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_keep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        significant_newline: false,
        merge_variable_members: false,
        async_scope: false,
        scope_depth: 0,
        expr_depth: 0,
        elem_depth: 0,
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        script: result,
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        extra_oper: EcsAnd,
        extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
    };
    (*result).root = flecs_script_scope_new(&raw mut parser);
    (*result).pub_0.world = world;
    (*result).refcount = 1 as ::core::ffi::c_int as int32_t;
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).async_tasks,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ecs_size_t,
        0 as int32_t,
        b"vec<void*>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ref_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).run_refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ref_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_script_state_init(&raw mut (*result).state);
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).regions,
        ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_region_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).unresolved_refs,
        ::core::mem::size_of::<ecs_script_unresolved_ref_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_unresolved_ref_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).unresolved_component_refs,
        ::core::mem::size_of::<ecs_script_unresolved_component_ref_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_unresolved_component_ref_t>\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).skip_unknown_warned,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
        0 as int32_t,
        b"vec<char*>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return &raw mut (*result).pub_0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_ir_to_str(
    mut script: *const ecs_script_t,
) -> *mut ::core::ffi::c_char {
    let mut buf: ecs_strbuf_t = ecs_strbuf_t {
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
    if script.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"script != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            123 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !script.is_null() {} else {
            __assert_fail(
                b"script != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                123 as ::core::ffi::c_uint,
                b"char *ecs_script_ir_to_str(const ecs_script_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_script_impl_t = script as uintptr_t as *mut ecs_script_t
        as *mut ecs_script_impl_t;
    let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if !(*impl_0).compiled {
        let mut prev_scope: ecs_entity_t = ecs_set_scope(
            (*script).world,
            0 as ecs_entity_t,
        );
        r = flecs_script_eval(
            script,
            ::core::ptr::null::<ecs_script_eval_desc_t>(),
            0 as ecs_id_t,
            0 as uint64_t,
            ::core::ptr::null_mut::<ecs_script_eval_result_t>(),
        );
        ecs_set_scope((*script).world, prev_scope);
    }
    let mut ir: *mut ecs_script_ir_t = if r != 0 {
        ::core::ptr::null_mut::<ecs_script_ir_t>()
    } else {
        flecs_script_ir_ensure(impl_0)
    };
    if ir.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>()
    } else {
        buf = ECS_STRBUF_INIT;
        flecs_script_ir_to_buf(impl_0, ir, &raw mut buf);
        return ecs_strbuf_get(&raw mut buf);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_skip_unknown_warn(
    mut script: *mut ecs_script_t,
    mut name: *const ::core::ffi::c_char,
    mut msg: *const ::core::ffi::c_char,
) {
    let mut impl_0: *mut ecs_script_impl_t = script as *mut ecs_script_impl_t;
    let mut names: *mut *mut ::core::ffi::c_char = ecs_vec_first(
        &raw mut (*impl_0).skip_unknown_warned,
    ) as *mut *mut ::core::ffi::c_char;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*impl_0).skip_unknown_warned);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if strcmp(*names.offset(i as isize), name) == 0 {
            return;
        }
        i += 1;
    }
    let ref mut fresh13 = *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*impl_0).skip_unknown_warned,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
    ) as *mut *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh13 = ecs_os_strdup_(name);
    ecs_log_(
        -(2 as int32_t),
        b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
            as *const ::core::ffi::c_char,
        163 as int32_t,
        b"%s: %s '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        if !(*impl_0).pub_0.name.is_null() {
            (*impl_0).pub_0.name
        } else {
            b"script\0" as *const u8 as *const ::core::ffi::c_char
        },
        msg,
        name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_pos_to_line_col(
    mut code: *const ::core::ffi::c_char,
    mut pos: *const ::core::ffi::c_char,
    mut line: *mut int32_t,
    mut column: *mut int32_t,
) {
    *line.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int as int32_t;
    *column.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int
        as int32_t;
    if code.is_null() || pos.is_null() || pos < code
        || pos
            > code
                .offset(
                    (strlen
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                        ) -> size_t)(code) as ecs_size_t as isize,
                ) as *const ::core::ffi::c_char
    {
        return;
    }
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut line_start: *const ::core::ffi::c_char = code;
    *line.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int as int32_t;
    ptr = code;
    while ptr < pos {
        if *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\n' as i32
        {
            let ref mut fresh14 = *line.offset(0 as ::core::ffi::c_int as isize);
            *fresh14 += 1;
            line_start = ptr.offset(1 as ::core::ffi::c_int as isize);
        }
        ptr = ptr.offset(1);
    }
    *column.offset(0 as ::core::ffi::c_int as isize) = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (pos.offset_from(line_start) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        pos.offset_from(line_start) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (pos - line_start) to type int32_t\0"
            as *const u8 as *const ::core::ffi::c_char,
    ) as int32_t + 1 as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_unresolved_ref_add(
    mut impl_0: *mut ecs_script_impl_t,
    mut pos: *const ::core::ffi::c_char,
    mut name: *const ::core::ffi::c_char,
    mut kind: flecs_script_unresolved_kind_t,
) {
    let mut ref_0: *mut ecs_script_unresolved_ref_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*impl_0).unresolved_refs,
        ::core::mem::size_of::<ecs_script_unresolved_ref_t>() as ecs_size_t,
    ) as *mut ecs_script_unresolved_ref_t;
    (*ref_0).name = name;
    (*ref_0).kind = kind;
    flecs_script_pos_to_line_col(
        (*impl_0).pub_0.code,
        pos,
        &raw mut (*ref_0).line,
        &raw mut (*ref_0).column,
    );
    (*ref_0).offset = if (*ref_0).line != 0 {
        pos.offset_from((*impl_0).pub_0.code) as ::core::ffi::c_long as int32_t
    } else {
        -(1 as int32_t)
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_clear(
    mut world: *mut ecs_world_t,
    mut script: ecs_entity_t,
    mut instance: ecs_entity_t,
) {
    if instance == 0 {
        flecs_delete_with(
            world,
            ECS_PAIR
                | (FLECS_IDEcsScriptID_ << 32 as ::core::ffi::c_int)
                    .wrapping_add(script as uint32_t as ecs_id_t),
            true_0 != 0,
        );
    } else {
        if !ecs_is_alive(world, instance) {
            ecs_assert_log_(
                7 as int32_t,
                b"ecs_is_alive(world, instance)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                212 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if ecs_is_alive(world, instance) {} else {
                __assert_fail(
                    b"ecs_is_alive(world, instance)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    212 as ::core::ffi::c_uint,
                    b"void ecs_script_clear(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut to_delete: ecs_vec_t = ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        };
        ecs_vec_init_w_dbg_info(
            &raw mut (*world).allocator,
            &raw mut to_delete,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
            0 as int32_t,
            b"vec<ecs_entity_t>\0" as *const u8 as *const ::core::ffi::c_char,
        );
        let mut it: ecs_iter_t = ecs_children(world, instance);
        while ecs_children_next(&raw mut it) {
            if !it.table.is_null() {
                if ecs_table_has_id(
                    world,
                    it.table,
                    ECS_PAIR
                        | (EcsScriptTemplate << 32 as ::core::ffi::c_int)
                            .wrapping_add(script as uint32_t as ecs_id_t),
                ) {
                    let mut i: int32_t = 0;
                    let mut count: int32_t = it.count;
                    i = 0 as ::core::ffi::c_int as int32_t;
                    while i < count {
                        *(ecs_vec_append(
                            &raw mut (*world).allocator,
                            &raw mut to_delete,
                            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                        ) as *mut ecs_entity_t)
                            .offset(0 as ::core::ffi::c_int as isize) = *it
                            .entities
                            .offset(i as isize);
                        i += 1;
                    }
                }
            } else {
                let mut i_0: int32_t = 0;
                let mut count_0: int32_t = it.count;
                i_0 = 0 as ::core::ffi::c_int as int32_t;
                while i_0 < count_0 {
                    let mut e: ecs_entity_t = *it.entities.offset(i_0 as isize);
                    if ecs_has_id(
                        world,
                        e,
                        ECS_PAIR
                            | (EcsScriptTemplate << 32 as ::core::ffi::c_int)
                                .wrapping_add(script as uint32_t as ecs_id_t),
                    ) {
                        *(ecs_vec_append(
                            &raw mut (*world).allocator,
                            &raw mut to_delete,
                            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                        ) as *mut ecs_entity_t)
                            .offset(0 as ::core::ffi::c_int as isize) = e;
                    }
                    i_0 += 1;
                }
            }
        }
        let mut to_delete_ids: *mut ecs_entity_t = ecs_vec_first(&raw mut to_delete)
            as *mut ecs_entity_t;
        let mut i_1: int32_t = 0;
        let mut count_1: int32_t = ecs_vec_count(&raw mut to_delete);
        i_1 = 0 as ::core::ffi::c_int as int32_t;
        while i_1 < count_1 {
            ecs_delete(world, *to_delete_ids.offset(i_1 as isize));
            i_1 += 1;
        }
        ecs_vec_fini(
            &raw mut (*world).allocator,
            &raw mut to_delete,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_run_w_desc(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut code: *const ::core::ffi::c_char,
    mut desc: *const ecs_script_eval_desc_t,
    mut result: *mut ecs_script_eval_result_t,
) -> ::core::ffi::c_int {
    let mut script: *mut ecs_script_t = ecs_script_parse(
        world,
        name,
        code,
        desc,
        result,
    );
    if script.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut r: ::core::ffi::c_int = ecs_script_eval(script, desc, result);
    ecs_script_free(script);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_run(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut code: *const ::core::ffi::c_char,
    mut result: *mut ecs_script_eval_result_t,
) -> ::core::ffi::c_int {
    return ecs_script_run_w_desc(
        world,
        name,
        code,
        ::core::ptr::null::<ecs_script_eval_desc_t>(),
        result,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_run_file_w_desc(
    mut world: *mut ecs_world_t,
    mut filename: *const ::core::ffi::c_char,
    mut desc: *const ecs_script_eval_desc_t,
) -> ::core::ffi::c_int {
    let mut script: *mut ::core::ffi::c_char = flecs_load_from_file(filename);
    if script.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut result: ::core::ffi::c_int = ecs_script_run_w_desc(
        world,
        filename,
        script,
        desc,
        ::core::ptr::null_mut::<ecs_script_eval_result_t>(),
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(script as *mut ::core::ffi::c_void);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_run_file(
    mut world: *mut ecs_world_t,
    mut filename: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return ecs_script_run_file_w_desc(
        world,
        filename,
        ::core::ptr::null::<ecs_script_eval_desc_t>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_free(mut script: *mut ecs_script_t) {
    if script.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"script != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            300 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !script.is_null() {} else {
            __assert_fail(
                b"script != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                300 as ::core::ffi::c_uint,
                b"void ecs_script_free(ecs_script_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_script_impl_t = script as *mut ecs_script_impl_t;
    if !((*impl_0).refcount > 0 as int32_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"impl->refcount > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            302 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*impl_0).refcount > 0 as int32_t {} else {
            __assert_fail(
                b"impl->refcount > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                302 as ::core::ffi::c_uint,
                b"void ecs_script_free(ecs_script_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*impl_0).refcount -= 1;
    if (*impl_0).refcount == 0 {
        flecs_script_async_tasks_free(&raw mut (*impl_0).async_tasks);
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).async_tasks,
            ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ecs_size_t,
        );
        if !((*impl_0).task_refcount == 0 as int32_t) {
            ecs_assert_log_(
                1 as int32_t,
                b"impl->task_refcount == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                309 as int32_t,
                b"script freed while tasks are still alive\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*impl_0).task_refcount == 0 as int32_t {} else {
                __assert_fail(
                    b"impl->task_refcount == 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    309 as ::core::ffi::c_uint,
                    b"void ecs_script_free(ecs_script_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_script_ir_free((*impl_0).ir);
        (*impl_0).ir = ::core::ptr::null_mut::<ecs_script_ir_t>();
        flecs_script_edit_cache_fini(impl_0);
        flecs_script_visit_free(script);
        flecs_expr_visit_free(script, (*impl_0).expr);
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).refs,
            ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        );
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).run_refs,
            ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        );
        flecs_script_state_fini(&raw mut (*impl_0).state);
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).regions,
            ::core::mem::size_of::<ecs_script_region_t>() as ecs_size_t,
        );
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).unresolved_refs,
            ::core::mem::size_of::<ecs_script_unresolved_ref_t>() as ecs_size_t,
        );
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).unresolved_component_refs,
            ::core::mem::size_of::<ecs_script_unresolved_component_ref_t>() as ecs_size_t,
        );
        let mut warned: *mut *mut ::core::ffi::c_char = ecs_vec_first(
            &raw mut (*impl_0).skip_unknown_warned,
        ) as *mut *mut ::core::ffi::c_char;
        let mut wi: int32_t = 0;
        let mut wcount: int32_t = ecs_vec_count(&raw mut (*impl_0).skip_unknown_warned);
        wi = 0 as ::core::ffi::c_int as int32_t;
        while wi < wcount {
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(*warned.offset(wi as isize) as *mut ::core::ffi::c_void);
            wi += 1;
        }
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).skip_unknown_warned,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
        );
        flecs_bfree(
            if !(*impl_0).token_buffer.is_null() {
                flecs_allocator_get(
                    &raw mut (*impl_0).allocator,
                    (*impl_0).token_buffer_size as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            (*impl_0).token_buffer as *mut ::core::ffi::c_void,
        );
        flecs_allocator_fini(&raw mut (*impl_0).allocator);
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            (*impl_0).pub_0.name as uintptr_t as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            (*impl_0).pub_0.code as uintptr_t as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(impl_0 as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn flecs_script_set_error(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut error: *mut ::core::ffi::c_char,
    mut fallback: *const ::core::ffi::c_char,
) -> *mut EcsScript {
    let mut s: *mut EcsScript = ecs_ensure_id(
        world,
        e,
        FLECS_IDEcsScriptID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScript>() as size_t,
    ) as *mut EcsScript;
    ecs_os_api
        .free_
        .expect("non-null function pointer")((*s).error as *mut ::core::ffi::c_void);
    (*s).error = if !error.is_null() { error } else { ecs_os_strdup_(fallback) };
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_report_error(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
    mut failed: bool,
    mut error: *mut ::core::ffi::c_char,
) {
    if !ecs_is_alive(world, e) {
        ecs_os_api
            .free_
            .expect("non-null function pointer")(error as *mut ::core::ffi::c_void);
        return;
    }
    let mut s: *mut EcsScript = flecs_script_set_error(
        world,
        e,
        if failed as ::core::ffi::c_int != 0 {
            error
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        },
        if failed as ::core::ffi::c_int != 0 {
            b"failed to evaluate script\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            ::core::ptr::null::<::core::ffi::c_char>()
        },
    );
    if failed {
        flecs_log_uncaptured(
            -(3 as int32_t),
            b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
            if !name.is_null() {
                name
            } else {
                b"script\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*s).error,
        );
    } else {
        ecs_os_api
            .free_
            .expect("non-null function pointer")(error as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn flecs_script_update_parse_code(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut code: *const ::core::ffi::c_char,
) -> *mut ecs_script_t {
    let mut name: *const ::core::ffi::c_char = ecs_get_name(world, e);
    let mut s: *const EcsScript = ecs_get_id(world, e, FLECS_IDEcsScriptID_ as ecs_id_t)
        as *const EcsScript;
    if s.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"s != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            384 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !s.is_null() {} else {
            __assert_fail(
                b"s != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                384 as ::core::ffi::c_uint,
                b"ecs_script_t *flecs_script_update_parse_code(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut parse_result: ecs_script_eval_result_t = ecs_script_eval_result_t {
        error: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        line: 0,
        column: 0,
    };
    let mut parse_desc: ecs_script_eval_desc_t = ecs_script_eval_desc_t {
        runtime: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
        skip_unknown: (*s).skip_unknown,
        ir: (*s).ir,
    };
    let mut parsed: *mut ecs_script_t = ecs_script_parse(
        world,
        name,
        code,
        &raw mut parse_desc,
        &raw mut parse_result,
    );
    if parsed.is_null() {
        s = flecs_script_set_error(
            world,
            e,
            parse_result.error,
            b"failed to parse script\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_log_(
            -(3 as int32_t),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as int32_t,
            b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
            if !name.is_null() {
                name
            } else {
                b"script\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*s).error,
        );
    }
    return parsed;
}
unsafe extern "C" fn flecs_script_update_parse(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut code: *const ::core::ffi::c_char,
    mut parsed: *mut ecs_script_t,
    mut push_undo: bool,
) -> ::core::ffi::c_int {
    let mut s: *mut EcsScript = ecs_ensure_id(
        world,
        e,
        FLECS_IDEcsScriptID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScript>() as size_t,
    ) as *mut EcsScript;
    if !(*s).template_.is_null() {
        let mut template_name: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            (*(*s).template_).props.type_0,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        flecs_script_set_error(
            world,
            e,
            flecs_asprintf(
                b"cannot update scripts for individual templates, update parent script instead (tried to update '%s')\0"
                    as *const u8 as *const ::core::ffi::c_char,
                template_name,
            ),
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            418 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*s).error,
        );
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(template_name as *mut ::core::ffi::c_void);
        if !parsed.is_null() {
            ecs_script_free(parsed);
        }
        return -(1 as ::core::ffi::c_int);
    }
    if push_undo as ::core::ffi::c_int != 0 && instance == 0 {
        flecs_script_undo_push(s, code);
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")((*s).code as *mut ::core::ffi::c_void);
    (*s).code = ecs_os_strdup_(code);
    ecs_os_api
        .free_
        .expect("non-null function pointer")((*s).error as *mut ::core::ffi::c_void);
    (*s).error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !(*s).script.is_null() {
        flecs_script_async_tasks_free(
            &raw mut (*((*s).script as *mut ecs_script_impl_t)).async_tasks,
        );
        ecs_script_free((*s).script);
    }
    flecs_script_runtime_error_reset(flecs_script_runtime_get(world));
    if parsed.is_null() {
        parsed = flecs_script_update_parse_code(world, e, code);
    }
    (*s).script = parsed;
    if parsed.is_null() {
        if instance == 0 {
            flecs_script_ref_observers_clear(world, &raw mut (*s).observers);
            flecs_script_ref_observers_clear(world, &raw mut (*s).dyn_observers);
        }
        return -(1 as ::core::ffi::c_int);
    }
    (*(parsed as *mut ecs_script_impl_t)).entity = e;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_update_error(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut parsed: *mut ecs_script_t,
    mut name: *const ::core::ffi::c_char,
    mut error: *mut ::core::ffi::c_char,
) {
    let mut runtime: *mut ecs_script_runtime_t = flecs_script_runtime_get(world);
    let mut s: *mut EcsScript = flecs_script_set_error(
        world,
        e,
        error,
        b"failed to evaluate script\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !(*runtime).error_name.is_null() && (*runtime).include_depth != 0 {
        ecs_log_(
            -(3 as int32_t),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as int32_t,
            b"%s: %s: %s\0" as *const u8 as *const ::core::ffi::c_char,
            if !name.is_null() {
                name
            } else {
                b"script\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*runtime).error_name,
            (*s).error,
        );
    } else {
        ecs_log_(
            -(3 as int32_t),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as int32_t,
            b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
            if !(*runtime).error_name.is_null() {
                (*runtime).error_name as *const ::core::ffi::c_char
            } else if !name.is_null() {
                name
            } else {
                b"script\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*s).error,
        );
    }
    flecs_script_runtime_error_reset(runtime);
    if instance == 0 {
        flecs_script_update_resolve_observers(
            world,
            e,
            parsed as *mut ecs_script_impl_t,
            &raw mut (*s).observers,
        );
        s = ecs_ensure_id(
            world,
            e,
            FLECS_IDEcsScriptID_ as ecs_id_t,
            ::core::mem::size_of::<EcsScript>() as size_t,
        ) as *mut EcsScript;
        flecs_script_ref_observers_clear(world, &raw mut (*s).dyn_observers);
        s = ecs_ensure_id(
            world,
            e,
            FLECS_IDEcsScriptID_ as ecs_id_t,
            ::core::mem::size_of::<EcsScript>() as size_t,
        ) as *mut EcsScript;
    }
    ecs_script_free(parsed);
    (*s).script = ::core::ptr::null_mut::<ecs_script_t>();
    ecs_delete_with(
        world,
        ECS_PAIR
            | (FLECS_IDEcsScriptID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(e as uint32_t as ecs_id_t),
    );
}
unsafe extern "C" fn flecs_script_update_observers(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut parsed: *mut ecs_script_t,
) {
    let mut s: *mut EcsScript = ecs_ensure_id(
        world,
        e,
        FLECS_IDEcsScriptID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScript>() as size_t,
    ) as *mut EcsScript;
    let mut script_refs: *mut ecs_vec_t = &raw mut (*((*s).script
        as *mut ecs_script_impl_t))
        .refs;
    flecs_script_observe_refs(world, e, script_refs, &raw mut (*s).observers);
    ecs_vec_clear(script_refs);
    s = ecs_ensure_id(
        world,
        e,
        FLECS_IDEcsScriptID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScript>() as size_t,
    ) as *mut EcsScript;
    flecs_script_update_dyn_observers(
        world,
        e,
        0 as ecs_entity_t,
        &raw mut (*(parsed as *mut ecs_script_impl_t)).run_refs,
        &raw mut (*s).dyn_observers,
        UINT64_MAX as uint64_t,
    );
    ecs_vec_clear(&raw mut (*(parsed as *mut ecs_script_impl_t)).run_refs);
}
unsafe extern "C" fn flecs_script_update_impl(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut code: *const ::core::ffi::c_char,
    mut eval_runtime: *mut ecs_script_runtime_t,
    mut preparse: bool,
    mut push_undo: bool,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut s: *mut EcsScript = ::core::ptr::null_mut::<EcsScript>();
    let mut parsed: *mut ecs_script_t = ::core::ptr::null_mut::<ecs_script_t>();
    let mut parsed_impl: *mut ecs_script_impl_t = ::core::ptr::null_mut::<
        ecs_script_impl_t,
    >();
    let mut eval_result: ecs_script_eval_result_t = ecs_script_eval_result_t {
        error: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        line: 0,
        column: 0,
    };
    let mut eval_desc: ecs_script_eval_desc_t = ecs_script_eval_desc_t {
        runtime: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
        skip_unknown: false,
        ir: false,
    };
    let mut eval_result_code: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            522 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                522 as ::core::ffi::c_uint,
                b"int flecs_script_update_impl(ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, ecs_script_runtime_t *, _Bool, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if code.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"code != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            523 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !code.is_null() {} else {
            __assert_fail(
                b"code != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                523 as ::core::ffi::c_uint,
                b"int flecs_script_update_impl(ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, ecs_script_runtime_t *, _Bool, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut is_defer: bool = ecs_is_stage(world) as ::core::ffi::c_int != 0
        || ecs_stage_is_readonly(world) as ::core::ffi::c_int != 0;
    let mut srs: ecs_suspend_readonly_state_t = ecs_suspend_readonly_state_t {
        is_readonly: false,
        scope: 0,
    };
    let mut real_world: *mut ecs_world_t = ::core::ptr::null_mut::<ecs_world_t>();
    if is_defer {
        real_world = flecs_suspend_readonly(world, &raw mut srs);
        if real_world.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"real_world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                531 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !real_world.is_null() {} else {
                __assert_fail(
                    b"real_world != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    531 as ::core::ffi::c_uint,
                    b"int flecs_script_update_impl(ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, ecs_script_runtime_t *, _Bool, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        world = real_world;
    }
    let mut preparsed: *mut ecs_script_t = ::core::ptr::null_mut::<ecs_script_t>();
    if preparse {
        preparsed = flecs_script_update_parse_code(world, e, code);
        if preparsed.is_null() {
            result = -(1 as ::core::ffi::c_int);
            current_block = 6890880611122631700;
        } else {
            current_block = 12124785117276362961;
        }
    } else {
        current_block = 12124785117276362961;
    }
    match current_block {
        12124785117276362961 => {
            name = ecs_get_name(world, e);
            if flecs_script_update_parse(world, e, instance, code, preparsed, push_undo)
                != 0
            {
                result = -(1 as ::core::ffi::c_int);
            } else {
                ecs_script_clear(world, e, instance);
                let mut it: ecs_iter_t = ecs_each_id(
                    world,
                    ECS_PAIR
                        | (FLECS_IDEcsScriptID_ << 32 as ::core::ffi::c_int)
                            .wrapping_add(e as uint32_t as ecs_id_t),
                );
                if ecs_iter_is_true(&raw mut it) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"!ecs_iter_is_true(&it)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        559 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_2: {
                    if !ecs_iter_is_true(&raw mut it) {} else {
                        __assert_fail(
                            b"!ecs_iter_is_true(&it)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            559 as ::core::ffi::c_uint,
                            b"int flecs_script_update_impl(ecs_world_t *, ecs_entity_t, ecs_entity_t, const char *, ecs_script_runtime_t *, _Bool, _Bool)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                s = ecs_ensure_id(
                    world,
                    e,
                    FLECS_IDEcsScriptID_ as ecs_id_t,
                    ::core::mem::size_of::<EcsScript>() as size_t,
                ) as *mut EcsScript;
                parsed = (*s).script;
                parsed_impl = parsed as *mut ecs_script_impl_t;
                (*parsed_impl).evaluating = true_0 != 0;
                (*parsed_impl).refcount += 1;
                eval_result = ecs_script_eval_result_t {
                    error: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    line: 0,
                    column: 0,
                };
                eval_desc = ecs_script_eval_desc_t {
                    runtime: eval_runtime,
                    skip_unknown: false,
                    ir: (*s).ir,
                };
                eval_result_code = flecs_script_eval(
                    parsed,
                    &raw mut eval_desc,
                    flecs_script_tag(e, instance),
                    UINT64_MAX as uint64_t,
                    &raw mut eval_result,
                );
                if !ecs_is_alive(world, e) {
                    (*parsed_impl).evaluating = false_0 != 0;
                    flecs_script_runtime_error_reset(flecs_script_runtime_get(world));
                    ecs_os_api
                        .free_
                        .expect(
                            "non-null function pointer",
                        )(eval_result.error as *mut ::core::ffi::c_void);
                    result = -(1 as ::core::ffi::c_int);
                } else if eval_result_code != 0 {
                    flecs_script_update_error(
                        world,
                        e,
                        instance,
                        parsed,
                        name,
                        eval_result.error,
                    );
                    result = -(1 as ::core::ffi::c_int);
                } else {
                    (*parsed_impl).evaluating = false_0 != 0;
                    if instance == 0 {
                        flecs_script_pending_resolve_remove(world, e);
                        flecs_script_update_observers(world, e, parsed);
                    }
                }
                ecs_script_free(parsed);
            }
        }
        _ => {}
    }
    if is_defer {
        flecs_resume_readonly(real_world, &raw mut srs);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_update(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut code: *const ::core::ffi::c_char,
    mut eval_runtime: *mut ecs_script_runtime_t,
) -> ::core::ffi::c_int {
    return flecs_script_update_impl(
        world,
        e,
        instance,
        code,
        eval_runtime,
        false_0 != 0,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_update(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut code: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return flecs_script_update(
        world,
        e,
        instance,
        code,
        ::core::ptr::null_mut::<ecs_script_runtime_t>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_reload(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
    mut code: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            631 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                631 as ::core::ffi::c_uint,
                b"int ecs_script_reload(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(e != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"e != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            632 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if e != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"e != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                632 as ::core::ffi::c_uint,
                b"int ecs_script_reload(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut file_code: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut s: *const EcsScript = ecs_get_id(world, e, FLECS_IDEcsScriptID_ as ecs_id_t)
        as *const EcsScript;
    if s.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            637 as int32_t,
            b"entity is not a script, cannot reload\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        if code.is_null() {
            if (*s).filename.is_null() {
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    643 as int32_t,
                    b"script was not loaded from a file, cannot reload\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                current_block = 14600691511018395641;
            } else {
                file_code = flecs_load_from_file((*s).filename);
                if file_code.is_null() {
                    current_block = 14600691511018395641;
                } else {
                    ecs_os_strset(
                        &raw mut (*((ecs_ensure_id
                            as unsafe extern "C" fn(
                                *mut ecs_world_t,
                                ecs_entity_t,
                                ecs_id_t,
                                size_t,
                            ) -> *mut ::core::ffi::c_void)(
                            world,
                            e,
                            FLECS_IDEcsScriptID_ as ecs_id_t,
                            ::core::mem::size_of::<EcsScript>() as size_t,
                        ) as *mut EcsScript))
                            .saved_code,
                        file_code,
                    );
                    code = file_code;
                    current_block = 26972500619410423;
                }
            }
        } else {
            current_block = 26972500619410423;
        }
        match current_block {
            14600691511018395641 => {}
            _ => {
                result = flecs_script_update_impl(
                    world,
                    e,
                    0 as ecs_entity_t,
                    code,
                    ::core::ptr::null_mut::<ecs_script_runtime_t>(),
                    true_0 != 0,
                    true_0 != 0,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(file_code as *mut ::core::ffi::c_void);
                return result;
            }
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_undo(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
) -> ::core::ffi::c_int {
    let mut code: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut result: ::core::ffi::c_int = 0;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            667 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                667 as ::core::ffi::c_uint,
                b"int ecs_script_undo(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(e != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"e != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            668 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if e != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"e != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                668 as ::core::ffi::c_uint,
                b"int ecs_script_undo(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut s: *mut EcsScript = ecs_get_mut_id(
        world,
        e,
        FLECS_IDEcsScriptID_ as ecs_id_t,
    ) as *mut EcsScript;
    if s.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            672 as int32_t,
            b"entity is not a script, cannot undo\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else if ecs_vec_count(&raw mut (*s).undo) == 0 {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            677 as int32_t,
            b"undo history of script is empty\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        code = *(ecs_vec_last(
            &raw mut (*s).undo,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
        ) as *mut *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize);
        ecs_vec_remove_last(&raw mut (*s).undo);
        result = flecs_script_update_impl(
            world,
            e,
            0 as ecs_entity_t,
            code,
            ::core::ptr::null_mut::<ecs_script_runtime_t>(),
            false_0 != 0,
            false_0 != 0,
        );
        s = ecs_get_mut_id(world, e, FLECS_IDEcsScriptID_ as ecs_id_t) as *mut EcsScript;
        if !s.is_null() && !(*s).code.is_null() && strcmp((*s).code, code) != 0 {
            let ref mut fresh1 = *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*s).undo,
                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
            ) as *mut *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize);
            *fresh1 = code;
        } else {
            ecs_os_api
                .free_
                .expect("non-null function pointer")(code as *mut ::core::ffi::c_void);
        }
        return result;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_script_desc_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            702 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                702 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_init(ecs_world_t *, const ecs_script_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            703 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !desc.is_null() {} else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                703 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_script_init(ecs_world_t *, const ecs_script_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut e: ecs_entity_t = (*desc).entity;
    if e == 0 {
        if !(*desc).filename.is_null() {
            e = ecs_new_from_path_w_sep(
                world,
                0 as ecs_entity_t,
                (*desc).filename,
                b"/\0" as *const u8 as *const ::core::ffi::c_char,
                b"/\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            e = ecs_new(world);
        }
    }
    if (*desc).skip_unknown as ::core::ffi::c_int != 0
        || (*desc).ir as ::core::ffi::c_int != 0
    {
        let mut comp: *mut EcsScript = ecs_ensure_id(
            world,
            e,
            FLECS_IDEcsScriptID_ as ecs_id_t,
            ::core::mem::size_of::<EcsScript>() as size_t,
        ) as *mut EcsScript;
        (*comp).skip_unknown = (*desc).skip_unknown;
        (*comp).ir = (*desc).ir;
    }
    let mut script: *const ::core::ffi::c_char = (*desc).code;
    if script.is_null() && !(*desc).filename.is_null() {
        script = flecs_load_from_file((*desc).filename);
        if script.is_null() {
            if (*desc).entity == 0 {
                ecs_delete(world, e);
            }
            return 0 as ecs_entity_t;
        }
        let mut comp_0: *mut EcsScript = ecs_ensure_id(
            world,
            e,
            FLECS_IDEcsScriptID_ as ecs_id_t,
            ::core::mem::size_of::<EcsScript>() as size_t,
        ) as *mut EcsScript;
        ecs_os_strset(&raw mut (*comp_0).filename, (*desc).filename);
        ecs_os_strset(&raw mut (*comp_0).saved_code, script);
    } else if !script.is_null() {
        let mut comp_1: *mut EcsScript = ecs_ensure_id(
            world,
            e,
            FLECS_IDEcsScriptID_ as ecs_id_t,
            ::core::mem::size_of::<EcsScript>() as size_t,
        ) as *mut EcsScript;
        if (*comp_1).saved_code.is_null() {
            (*comp_1).saved_code = ecs_os_strdup_(script);
        }
    }
    ecs_script_update(world, e, 0 as ecs_entity_t, script);
    if script != (*desc).code {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(
            script as uintptr_t as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
    }
    return e;
}
unsafe extern "C" fn EcsScript_serialize(
    mut ser: *const ecs_serializer_t,
    mut ptr: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut data: *const EcsScript = ptr as *const EcsScript;
    (*ser)
        .member
        .expect(
            "non-null function pointer",
        )(
        ser as *const ecs_serializer_t,
        b"filename\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*ser)
        .value
        .expect(
            "non-null function pointer",
        )(
        ser as *const ecs_serializer_t,
        FLECS_IDecs_string_tID_,
        &raw const (*data).filename as *const ::core::ffi::c_void,
    );
    (*ser)
        .member
        .expect(
            "non-null function pointer",
        )(
        ser as *const ecs_serializer_t,
        b"code\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*ser)
        .value
        .expect(
            "non-null function pointer",
        )(
        ser as *const ecs_serializer_t,
        FLECS_IDecs_string_tID_,
        &raw const (*data).code as *const ::core::ffi::c_void,
    );
    (*ser)
        .member
        .expect(
            "non-null function pointer",
        )(
        ser as *const ecs_serializer_t,
        b"error\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*ser)
        .value
        .expect(
            "non-null function pointer",
        )(
        ser as *const ecs_serializer_t,
        FLECS_IDecs_string_tID_,
        &raw const (*data).error as *const ::core::ffi::c_void,
    );
    if !(*data).script.is_null() {
        let mut ast: *mut ::core::ffi::c_char = ecs_script_ast_to_str(
            (*data).script,
            true_0 != 0,
        );
        (*ser)
            .member
            .expect(
                "non-null function pointer",
            )(
            ser as *const ecs_serializer_t,
            b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*ser)
            .value
            .expect(
                "non-null function pointer",
            )(
            ser as *const ecs_serializer_t,
            FLECS_IDecs_string_tID_,
            &raw mut ast as *const ::core::ffi::c_void,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(ast as *mut ::core::ffi::c_void);
    } else {
        let mut nullString: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        (*ser)
            .member
            .expect(
                "non-null function pointer",
            )(
            ser as *const ecs_serializer_t,
            b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*ser)
            .value
            .expect(
                "non-null function pointer",
            )(
            ser as *const ecs_serializer_t,
            FLECS_IDecs_string_tID_,
            &raw mut nullString as *const ::core::ffi::c_void,
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn FlecsScriptImport(mut world: *mut ecs_world_t) {
    if !(18 as ::core::ffi::c_int == EcsPrimitiveKindLast as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"FLECS_SCRIPT_VECTOR_FUNCTION_COUNT == EcsPrimitiveKindLast\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            783 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if 18 as ::core::ffi::c_int == EcsPrimitiveKindLast as ::core::ffi::c_int
        {} else {
            __assert_fail(
                b"(18) == EcsPrimitiveKindLast\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                783 as ::core::ffi::c_uint,
                b"void FlecsScriptImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut FLECS_IDFlecsScriptID_: ecs_entity_t = 0 as ecs_entity_t;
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
    desc.entity = FLECS_IDFlecsScriptID_;
    FLECS_IDFlecsScriptID_ = ecs_module_init(
        world,
        b"FlecsScript\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut desc,
    );
    ecs_set_scope(world, FLECS_IDFlecsScriptID_);
    ecs_import_c(
        world,
        Some(FlecsMetaImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsMeta\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_set_name_prefix(world, b"Ecs\0" as *const u8 as *const ::core::ffi::c_char);
    let mut desc_0: ecs_component_desc_t = ecs_component_desc_t {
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
    edesc.id = FLECS_IDEcsScriptID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsScript\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsScript\0" as *const u8 as *const ::core::ffi::c_char;
    desc_0.entity = ecs_entity_init(world, &raw mut edesc);
    desc_0.type_0.size = ::core::mem::size_of::<EcsScript>() as ecs_size_t;
    desc_0.type_0.alignment = ::core::mem::align_of::<EcsScript>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptID_ = ecs_component_init(world, &raw mut desc_0);
    if !(FLECS_IDEcsScriptID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScript) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            789 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScript\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if FLECS_IDEcsScriptID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                789 as ::core::ffi::c_uint,
                b"void FlecsScriptImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_1: ecs_component_desc_t = ecs_component_desc_t {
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
    edesc_0.id = FLECS_IDEcsScriptVisitorID_;
    edesc_0.use_low_id = true_0 != 0;
    edesc_0.name = b"EcsScriptVisitor\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_0.symbol = b"EcsScriptVisitor\0" as *const u8 as *const ::core::ffi::c_char;
    desc_1.entity = ecs_entity_init(world, &raw mut edesc_0);
    desc_1.type_0.size = ::core::mem::size_of::<EcsScriptVisitor>() as ecs_size_t;
    desc_1.type_0.alignment = ::core::mem::align_of::<EcsScriptVisitor>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptVisitorID_ = ecs_component_init(world, &raw mut desc_1);
    if !(FLECS_IDEcsScriptVisitorID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptVisitor) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            790 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptVisitor\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if FLECS_IDEcsScriptVisitorID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptVisitorID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                790 as ::core::ffi::c_uint,
                b"void FlecsScriptImport(ecs_world_t *)\0" as *const u8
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
    desc_2.id = EcsScriptVectorType;
    desc_2.name = b"EcsScriptVectorType\0" as *const u8 as *const ::core::ffi::c_char;
    EcsScriptVectorType = ecs_entity_init(world, &raw mut desc_2);
    FLECS_IDEcsScriptVectorTypeID_ = EcsScriptVectorType;
    if !(EcsScriptVectorType != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsScriptVectorType != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            791 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsScriptVectorType\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if EcsScriptVectorType != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"EcsScriptVectorType != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                791 as ::core::ffi::c_uint,
                b"void FlecsScriptImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_add_id(
        world,
        FLECS_IDEcsScriptVisitorID_,
        ECS_PAIR
            | (EcsOnInstantiate << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    let mut fresh2: EcsScriptVisitor = EcsScriptVisitor {
        visit: Some(
            flecs_script_struct_visit
                as unsafe extern "C" fn(
                    *const ecs_script_visitor_ctx_t,
                ) -> ::core::ffi::c_int,
        ),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ecs_set_id(
        world,
        FLECS_IDEcsStructID_,
        FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptVisitor>() as size_t,
        &raw mut fresh2 as *const ::core::ffi::c_void,
    );
    let mut fresh3: EcsScriptVisitor = EcsScriptVisitor {
        visit: Some(
            flecs_script_enum_visit
                as unsafe extern "C" fn(
                    *const ecs_script_visitor_ctx_t,
                ) -> ::core::ffi::c_int,
        ),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ecs_set_id(
        world,
        FLECS_IDEcsEnumID_,
        FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptVisitor>() as size_t,
        &raw mut fresh3 as *const ::core::ffi::c_void,
    );
    let mut fresh4: EcsScriptVisitor = EcsScriptVisitor {
        visit: Some(
            flecs_script_bitmask_visit
                as unsafe extern "C" fn(
                    *const ecs_script_visitor_ctx_t,
                ) -> ::core::ffi::c_int,
        ),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ecs_set_id(
        world,
        FLECS_IDEcsBitmaskID_,
        FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptVisitor>() as size_t,
        &raw mut fresh4 as *const ::core::ffi::c_void,
    );
    let mut fresh5: EcsScriptVisitor = EcsScriptVisitor {
        visit: Some(
            flecs_script_vector_visit
                as unsafe extern "C" fn(
                    *const ecs_script_visitor_ctx_t,
                ) -> ::core::ffi::c_int,
        ),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ecs_set_id(
        world,
        FLECS_IDEcsVectorID_,
        FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptVisitor>() as size_t,
        &raw mut fresh5 as *const ::core::ffi::c_void,
    );
    let mut fresh6: EcsScriptVisitor = EcsScriptVisitor {
        visit: Some(
            flecs_script_array_visit
                as unsafe extern "C" fn(
                    *const ecs_script_visitor_ctx_t,
                ) -> ::core::ffi::c_int,
        ),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ecs_set_id(
        world,
        FLECS_IDEcsArrayID_,
        FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptVisitor>() as size_t,
        &raw mut fresh6 as *const ::core::ffi::c_void,
    );
    let mut fresh7: EcsScriptVisitor = EcsScriptVisitor {
        visit: Some(
            flecs_script_map_visit
                as unsafe extern "C" fn(
                    *const ecs_script_visitor_ctx_t,
                ) -> ::core::ffi::c_int,
        ),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ecs_set_id(
        world,
        FLECS_IDEcsMapID_,
        FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptVisitor>() as size_t,
        &raw mut fresh7 as *const ::core::ffi::c_void,
    );
    let mut fresh8: EcsScriptVisitor = EcsScriptVisitor {
        visit: Some(
            flecs_script_primitive_visit
                as unsafe extern "C" fn(
                    *const ecs_script_visitor_ctx_t,
                ) -> ::core::ffi::c_int,
        ),
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ecs_set_id(
        world,
        FLECS_IDEcsPrimitiveID_,
        FLECS_IDEcsScriptVisitorID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptVisitor>() as size_t,
        &raw mut fresh8 as *const ::core::ffi::c_void,
    );
    let mut fresh9: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScript_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsScript_move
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
    ecs_set_hooks_id(world, FLECS_IDEcsScriptID_, &raw mut fresh9);
    let mut FLECS_IDecs_script_tID_: ecs_entity_t = 0 as ecs_entity_t;
    let mut desc_3: ecs_component_desc_t = ecs_component_desc_t {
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
    edesc_1.id = FLECS_IDecs_script_tID_;
    edesc_1.use_low_id = true_0 != 0;
    edesc_1.name = b"ecs_script_t\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_1.symbol = b"ecs_script_t\0" as *const u8 as *const ::core::ffi::c_char;
    desc_3.entity = ecs_entity_init(world, &raw mut edesc_1);
    desc_3.type_0.size = ::core::mem::size_of::<ecs_script_t>() as ecs_size_t;
    desc_3.type_0.alignment = ::core::mem::align_of::<ecs_script_t>() as int64_t
        as ecs_size_t;
    FLECS_IDecs_script_tID_ = ecs_component_init(world, &raw mut desc_3);
    if !(FLECS_IDecs_script_tID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(ecs_script_t) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0" as *const u8
                as *const ::core::ffi::c_char,
            830 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"ecs_script_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if FLECS_IDecs_script_tID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDecs_script_tID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/script.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                830 as ::core::ffi::c_uint,
                b"void FlecsScriptImport(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh10: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"ecs_script_view_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh11: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh10),
        members: [
            ecs_member_t {
                name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_string_tID_,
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
                name: b"code\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_string_tID_,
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
                name: b"error\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_string_tID_,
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
                name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_string_tID_,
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
    let mut opaque_view: ecs_entity_t = ecs_struct_init(world, &raw mut fresh11);
    let mut fresh12: ecs_opaque_desc_t = ecs_opaque_desc_t {
        entity: FLECS_IDEcsScriptID_,
        type_0: EcsOpaque {
            as_type: opaque_view,
            serialize: Some(
                EcsScript_serialize
                    as unsafe extern "C" fn(
                        *const ecs_serializer_t,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            serialize_member: None,
            serialize_element: None,
            assign_bool: None,
            assign_char: None,
            assign_int: None,
            assign_uint: None,
            assign_float: None,
            assign_string: None,
            assign_entity: None,
            assign_id: None,
            assign_null: None,
            clear: None,
            ensure_element: None,
            ensure_member: None,
            count: None,
            resize: None,
        },
    };
    ecs_opaque_init(world, &raw mut fresh12);
    ecs_add_id(world, FLECS_IDEcsScriptID_, EcsPairIsTag as ecs_id_t);
    ecs_add_id(
        world,
        FLECS_IDEcsScriptID_,
        ECS_PAIR
            | (EcsOnInstantiate << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    flecs_script_refs_import(world);
    flecs_script_template_import(world);
    flecs_function_import(world);
    flecs_script_async_import(world);
}
